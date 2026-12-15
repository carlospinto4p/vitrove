//! Processes grouped into programs: a browser runs dozens of processes,
//! and the window shows it once, with their use added up.

use std::collections::HashMap;
use std::ops::AddAssign;
use std::path::Path;

use serde::Serialize;

/// How many programs each list shows.
pub const TOP: usize = 6;

/// A program and how much of one thing it uses.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Usage {
    pub name: String,
    /// In the list's unit: a share of all cores (0 to 100), bytes, or
    /// bytes per second.
    pub value: f64,
    /// How many of its processes were added up.
    pub procs: u32,
}

/// A program's use of the GPU.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct GpuUsage {
    pub name: String,
    /// GPU memory, in bytes.
    #[cfg_attr(test, ts(type = "number"))]
    pub mem: u64,
    /// Share of the GPU's time, 0 to 100, over the last reading.
    pub busy: u32,
    pub procs: u32,
}

/// What one GPU process uses; added up per program.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GpuUse {
    pub mem: u64,
    pub busy: u32,
}

impl AddAssign for GpuUse {
    fn add_assign(&mut self, o: Self) {
        self.mem += o.mem;
        self.busy += o.busy;
    }
}

/// The name a process is listed under: its program file's name, since the
/// kernel's own process name is cut at 15 characters and differs between
/// one program's processes (Firefox's are `firefox` and `Isolated Web Co`).
/// A process with no program file, such as a kernel thread, keeps its
/// process name, and so does one whose file is named only by a version
/// (Claude Code's are `versions/2.1.348`), which says nothing.
pub fn program_name(exe: Option<&Path>, name: &str) -> String {
    let is_version = |f: &str| f.chars().all(|c| c.is_ascii_digit() || c == '.');
    exe.and_then(Path::file_name)
        .map(|f| f.to_string_lossy())
        .map(|f| f.strip_suffix(" (deleted)").unwrap_or(&f).to_string())
        .filter(|f| !is_version(f))
        .unwrap_or_else(|| name.to_string())
}

/// `items` added up by name, largest first by `key`, at most `n` of them,
/// leaving out programs whose `key` is zero. Ties go by name, so the list
/// does not shuffle between readings.
pub fn group<V, K>(
    items: impl IntoIterator<Item = (String, V)>,
    key: impl Fn(&V) -> K,
    n: usize,
) -> Vec<(String, V, u32)>
where
    V: Copy + Default + AddAssign,
    K: PartialOrd + Default,
{
    let mut sums: HashMap<String, (V, u32)> = HashMap::new();
    for (name, v) in items {
        let e = sums.entry(name).or_default();
        e.0 += v;
        e.1 += 1;
    }
    let mut out: Vec<(String, V, u32)> = sums
        .into_iter()
        .filter(|(_, (v, _))| key(v) > K::default())
        .map(|(name, (v, c))| (name, v, c))
        .collect();
    out.sort_by(|a, b| {
        key(&b.1)
            .partial_cmp(&key(&a.1))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    out.truncate(n);
    out
}

/// `group` for one number per process.
pub fn top(items: impl IntoIterator<Item = (String, f64)>, n: usize) -> Vec<Usage> {
    group(items, |v| *v, n)
        .into_iter()
        .map(|(name, value, procs)| Usage { name, value, procs })
        .collect()
}

/// `group` for the GPU, largest share of its time first, then most memory.
pub fn top_gpu(items: impl IntoIterator<Item = (String, GpuUse)>, n: usize) -> Vec<GpuUsage> {
    group(items, |u| (u.busy, u.mem), n)
        .into_iter()
        .map(|(name, u, procs)| GpuUsage {
            name,
            mem: u.mem,
            busy: u.busy.min(100),
            procs,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(v: &[(&str, f64)]) -> Vec<(String, f64)> {
        v.iter().map(|(n, x)| (n.to_string(), *x)).collect()
    }

    #[test]
    fn names_come_from_the_program_file() {
        let exe = Path::new("/usr/lib64/firefox/firefox");
        assert_eq!(program_name(Some(exe), "Isolated Web Co"), "firefox");
    }

    #[test]
    fn a_replaced_program_file_keeps_its_name() {
        // After an update the kernel shows the old file as deleted.
        let exe = Path::new("/usr/bin/kwin_wayland (deleted)");
        assert_eq!(program_name(Some(exe), "kwin_wayland"), "kwin_wayland");
    }

    #[test]
    fn a_program_file_named_by_its_version_falls_back_to_the_process_name() {
        // Claude Code installs each version as a file named after it.
        let exe = Path::new("/home/u/.local/share/claude/versions/2.1.348");
        assert_eq!(program_name(Some(exe), "claude"), "claude");
    }

    #[test]
    fn no_program_file_falls_back_to_the_process_name() {
        assert_eq!(program_name(None, "kworker/0:1"), "kworker/0:1");
        assert_eq!(program_name(Some(Path::new("")), "init"), "init");
    }

    #[test]
    fn processes_of_one_program_are_added_up() {
        let got = top(
            items(&[("firefox", 2.5), ("code", 4.0), ("firefox", 3.0)]),
            TOP,
        );
        assert_eq!(
            got,
            vec![
                Usage {
                    name: "firefox".into(),
                    value: 5.5,
                    procs: 2
                },
                Usage {
                    name: "code".into(),
                    value: 4.0,
                    procs: 1
                },
            ]
        );
    }

    #[test]
    fn idle_programs_are_left_out_and_the_list_is_cut() {
        let got = top(items(&[("a", 0.0), ("b", 3.0), ("c", 2.0), ("d", 1.0)]), 2);
        let names: Vec<_> = got.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, vec!["b", "c"]);
    }

    #[test]
    fn ties_go_by_name() {
        let got = top(items(&[("zed", 1.0), ("abc", 1.0)]), TOP);
        let names: Vec<_> = got.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, vec!["abc", "zed"]);
    }

    #[test]
    fn gpu_orders_by_busy_then_memory_and_caps_busy() {
        let u = |mem, busy| GpuUse { mem, busy };
        let got = top_gpu(
            vec![
                ("kwin".to_string(), u(48, 0)),
                ("discord".to_string(), u(104, 0)),
                ("game".to_string(), u(900, 70)),
                ("game".to_string(), u(100, 40)),
            ],
            TOP,
        );
        let names: Vec<_> = got.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, vec!["game", "discord", "kwin"]);
        assert_eq!((got[0].mem, got[0].busy, got[0].procs), (1000, 100, 2));
    }
}
