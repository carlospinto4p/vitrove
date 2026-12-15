//! Reads the machine once a second, on a thread of its own, and keeps the
//! history and the current lists of programs for the window and the tray.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sysinfo::{Disks, Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::diskstats::{self, Totals};
use crate::gpu::Gpu;
use crate::history::{Point, Ring, LEN};
use crate::log;
use crate::programs::{self, program_name, GpuUsage, GpuUse, Usage, TOP};

const EVERY: Duration = Duration::from_secs(1);

/// A mounted filesystem's space.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Space {
    pub mount: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub used: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub total: u64,
}

/// Everything the window shows.
#[derive(Debug, Clone, Default, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Snapshot {
    /// Oldest first, one a second.
    pub history: Vec<Point>,
    pub cores: u32,
    #[cfg_attr(test, ts(type = "number"))]
    pub mem_total: u64,
    /// `None`: no NVIDIA GPU or driver.
    pub gpu_name: Option<String>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub gpu_mem_total: Option<u64>,
    /// Share of all cores, 0 to 100.
    pub cpu_top: Vec<Usage>,
    /// Resident memory, in bytes.
    pub mem_top: Vec<Usage>,
    /// Bytes read and written per second. Only this user's programs: the
    /// kernel keeps other users' counts private.
    pub disk_top: Vec<Usage>,
    pub gpu_top: Vec<GpuUsage>,
    pub spaces: Vec<Space>,
}

pub type Shared = Arc<Mutex<Snapshot>>;

struct Sampler {
    sys: System,
    disks: Disks,
    gpu: Option<Gpu>,
    block: HashSet<String>,
    io: Option<(Instant, Totals)>,
    history: Ring<Point>,
}

/// Start the thread. `on_sample` runs after each reading, such as to update
/// the tray's tooltip.
pub fn start(shared: Shared, on_sample: impl Fn(&Snapshot) + Send + 'static) {
    thread::Builder::new()
        .name("sampler".into())
        .spawn(move || {
            let Some(mut s) = Sampler::new() else {
                log::warn("could not read the system; nothing will be shown");
                return;
            };
            loop {
                let start = Instant::now();
                let snap = s.sample();
                on_sample(&snap);
                *shared.lock().unwrap_or_else(|e| e.into_inner()) = snap;
                thread::sleep(EVERY.saturating_sub(start.elapsed()));
            }
        })
        .expect("could not start the sampler thread");
}

/// The whole disks in `/sys/block`, which `/proc/diskstats` is read for.
fn block_devices() -> HashSet<String> {
    std::fs::read_dir("/sys/block")
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| diskstats::is_counted(n))
                .collect()
        })
        .unwrap_or_default()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// One entry per device: btrfs mounts one device at several places (`/`
/// and `/home` on Fedora), which would count its space twice. The shortest
/// mount point stands for the device. A filesystem with no size, such as
/// one of Docker's overlay layers, holds nothing to show and is left out.
pub fn spaces(mounts: impl IntoIterator<Item = (String, String, u64, u64)>) -> Vec<Space> {
    let mut by_dev: Vec<(String, Space)> = Vec::new();
    for (dev, mount, total, avail) in mounts.into_iter().filter(|m| m.2 > 0) {
        let space = Space {
            mount,
            used: total.saturating_sub(avail),
            total,
        };
        match by_dev.iter_mut().find(|(d, _)| *d == dev) {
            Some((_, s)) if space.mount.len() < s.mount.len() => *s = space,
            Some(_) => {}
            None => by_dev.push((dev, space)),
        }
    }
    let mut out: Vec<Space> = by_dev.into_iter().map(|(_, s)| s).collect();
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}

impl Sampler {
    fn new() -> Option<Self> {
        let mut sys = System::new().ok()?;
        sys.refresh_cpu_usage();
        Some(Self {
            sys,
            disks: Disks::new_with_refreshed_list().ok()?,
            gpu: Gpu::open(),
            block: block_devices(),
            io: None,
            history: Ring::new(LEN),
        })
    }

    fn sample(&mut self) -> Snapshot {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage()
                .with_exe(UpdateKind::OnlyIfNotSet),
        );
        self.disks.refresh(true);

        let (read, write, disk_busy) = self.disk_rate();
        let gpu = self.gpu.as_mut().and_then(Gpu::read);
        self.history.push(Point {
            t: now_secs(),
            cpu: self.sys.global_cpu_usage(),
            mem: self.sys.used_memory(),
            read,
            write,
            disk_busy,
            gpu: gpu.as_ref().map(|g| g.busy),
            gpu_mem: gpu.as_ref().map(|g| g.mem_used),
        });

        let cores = self.sys.cpus().len().max(1) as u32;
        let secs = EVERY.as_secs_f64();
        let named: Vec<(String, &sysinfo::Process)> = self
            .sys
            .processes()
            .values()
            .filter(|p| p.thread_kind().is_none())
            .map(|p| (program_name(p.exe(), &p.name().to_string_lossy()), p))
            .collect();
        let name_of = |pid: u32| {
            self.sys
                .process(Pid::from_u32(pid))
                .map(|p| program_name(p.exe(), &p.name().to_string_lossy()))
                .unwrap_or_else(|| format!("process {pid}"))
        };

        Snapshot {
            history: self.history.to_vec(),
            cores,
            mem_total: self.sys.total_memory(),
            gpu_name: self.gpu.as_ref().map(|g| g.name.clone()),
            gpu_mem_total: gpu.as_ref().map(|g| g.mem_total),
            cpu_top: programs::top(
                named
                    .iter()
                    .map(|(n, p)| (n.clone(), f64::from(p.cpu_usage()) / f64::from(cores))),
                TOP,
            ),
            mem_top: programs::top(
                named.iter().map(|(n, p)| (n.clone(), p.memory() as f64)),
                TOP,
            ),
            disk_top: programs::top(
                named.iter().map(|(n, p)| {
                    let d = p.disk_usage();
                    (n.clone(), (d.read_bytes + d.written_bytes) as f64 / secs)
                }),
                TOP,
            ),
            gpu_top: gpu
                .map(|g| {
                    programs::top_gpu(
                        g.procs
                            .into_iter()
                            .map(|(pid, u): (u32, GpuUse)| (name_of(pid), u)),
                        TOP,
                    )
                })
                .unwrap_or_default(),
            spaces: spaces(self.disks.iter().map(|d| {
                (
                    d.name().to_string_lossy().into_owned(),
                    d.mount_point().to_string_lossy().into_owned(),
                    d.total_space(),
                    d.available_space(),
                )
            })),
        }
    }

    /// Bytes per second read and written since the last reading, and the
    /// busiest disk's share of that time.
    fn disk_rate(&mut self) -> (u64, u64, f32) {
        let Ok(text) = std::fs::read_to_string("/proc/diskstats") else {
            return (0, 0, 0.0);
        };
        let now = (Instant::now(), diskstats::parse(&text, &self.block));
        let out = match &self.io {
            Some((at, before)) => {
                let secs = (now.0 - *at).as_secs_f64();
                let (r, w) = diskstats::rate(before, &now.1, secs);
                (r, w, diskstats::busy(before, &now.1, secs))
            }
            None => (0, 0, 0.0),
        };
        self.io = Some(now);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(dev: &str, mount: &str, total: u64, avail: u64) -> (String, String, u64, u64) {
        (dev.into(), mount.into(), total, avail)
    }

    #[test]
    fn one_device_mounted_twice_is_listed_once_at_its_shortest_mount() {
        let got = spaces(vec![
            m("/dev/sda2", "/home", 100, 40),
            m("/dev/sda2", "/", 100, 40),
            m("/dev/sdb1", "/mnt/data", 500, 500),
        ]);
        assert_eq!(
            got,
            vec![
                Space {
                    mount: "/".into(),
                    used: 60,
                    total: 100
                },
                Space {
                    mount: "/mnt/data".into(),
                    used: 0,
                    total: 500
                },
            ]
        );
    }

    #[test]
    fn filesystems_with_no_size_are_left_out() {
        // Docker's overlay layers and some temporary mounts report 0 bytes.
        let got = spaces(vec![
            m("overlay", "/var/lib/docker/rootfs/overlayfs/abc", 0, 0),
            m("/dev/sda2", "/", 100, 40),
        ]);
        let mounts: Vec<_> = got.iter().map(|s| s.mount.as_str()).collect();
        assert_eq!(mounts, vec!["/"]);
    }
}
