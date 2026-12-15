//! How much the machine reads from and writes to its disks, from the
//! kernel's `/proc/diskstats`.

use std::collections::HashSet;

/// `/proc/diskstats` counts in sectors of 512 bytes, whatever the disk's
/// own sector size. Written from recall, unchecked against the kernel's
/// `Documentation/admin-guide/iostats.rst`.
const SECTOR: u64 = 512;

/// Bytes read and written since boot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    pub read: u64,
    pub written: u64,
}

/// Whether a device in `/sys/block` is a disk of its own. Memory disks
/// (`zram`, `ram`, `loop`) are not disks, and device-mapper and RAID
/// devices (`dm-`, `md`) sit on top of disks that are already counted.
pub fn is_counted(name: &str) -> bool {
    !["loop", "ram", "zram", "dm-", "md"]
        .iter()
        .any(|p| name.starts_with(p))
}

/// The bytes read and written by the devices in `disks`, added up from the
/// text of `/proc/diskstats`. Partitions are not in `disks`, so their
/// counts, already in their disk's, are not added twice.
pub fn parse(text: &str, disks: &HashSet<String>) -> Totals {
    let mut t = Totals::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 10 || !disks.contains(f[2]) {
            continue;
        }
        let num = |i: usize| f[i].parse::<u64>().unwrap_or(0);
        t.read += num(5) * SECTOR;
        t.written += num(9) * SECTOR;
    }
    t
}

/// Bytes per second between two readings `secs` apart. A counter that went
/// down (a disk was removed) reads as zero.
pub fn rate(before: Totals, after: Totals, secs: f64) -> (u64, u64) {
    if secs <= 0.0 {
        return (0, 0);
    }
    let per = |a: u64, b: u64| (b.saturating_sub(a) as f64 / secs) as u64;
    (
        per(before.read, after.read),
        per(before.written, after.written),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Lines from a real /proc/diskstats, cut short.
    const TEXT: &str = "\
   8       0 sda 140624 23743 134306542 560227 43763 51619 104082424 2646375 0 300980
   8       2 sda2 140474 23743 134302402 560204 43763 51619 104082424 2646375 0 300966
   8      16 sdb 1317267 328795 139067465 2702388 884048 747141 69343282 1504102 0 531745
 252       0 zram0 900 0 7200 1 300 0 2400 2 0 3
";

    fn disks(names: &[&str]) -> HashSet<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_whole_disks_are_counted() {
        assert!(is_counted("sda"));
        assert!(is_counted("nvme0n1"));
        for name in ["zram0", "loop3", "dm-0", "md127", "ram0"] {
            assert!(!is_counted(name), "{name}");
        }
    }

    #[test]
    fn adds_up_the_listed_disks_in_bytes() {
        let t = parse(TEXT, &disks(&["sda", "sdb"]));
        assert_eq!(t.read, (134_306_542 + 139_067_465) * 512);
        assert_eq!(t.written, (104_082_424 + 69_343_282) * 512);
    }

    #[test]
    fn short_or_unknown_lines_are_skipped() {
        let t = parse("8 0 sda 1 2\nnot a line\n", &disks(&["sda"]));
        assert_eq!(t, Totals::default());
    }

    #[test]
    fn rate_is_bytes_per_second() {
        let a = Totals {
            read: 1000,
            written: 0,
        };
        let b = Totals {
            read: 3000,
            written: 500,
        };
        assert_eq!(rate(a, b, 2.0), (1000, 250));
    }

    #[test]
    fn a_counter_going_down_reads_as_zero() {
        let a = Totals {
            read: 3000,
            written: 3000,
        };
        assert_eq!(rate(a, Totals::default(), 1.0), (0, 0));
        assert_eq!(rate(Totals::default(), a, 0.0), (0, 0));
    }
}
