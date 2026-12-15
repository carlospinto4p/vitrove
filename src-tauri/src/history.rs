//! The last few minutes of readings, oldest first, in a buffer of fixed
//! size: the app runs for days, so the history must not grow.

use std::collections::VecDeque;

use serde::Serialize;

/// How many readings the history keeps: one a second, so 5 minutes.
pub const LEN: usize = 300;

/// One reading of the whole machine.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Point {
    /// Seconds since the Unix epoch.
    #[cfg_attr(test, ts(type = "number"))]
    pub t: u64,
    /// Share of all cores in use, 0 to 100.
    pub cpu: f32,
    /// Memory in use, in bytes.
    #[cfg_attr(test, ts(type = "number"))]
    pub mem: u64,
    /// Bytes read from the disks per second.
    #[cfg_attr(test, ts(type = "number"))]
    pub read: u64,
    /// Bytes written to the disks per second.
    #[cfg_attr(test, ts(type = "number"))]
    pub write: u64,
    /// Share of the time the busiest disk was busy, 0 to 100.
    pub disk_busy: f32,
    /// Share of time the GPU was busy, 0 to 100. `None`: no GPU reading.
    pub gpu: Option<u32>,
    /// GPU memory in use, in bytes.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub gpu_mem: Option<u64>,
}

/// A buffer that keeps the last `cap` items and drops the oldest.
#[derive(Debug)]
pub struct Ring<T> {
    items: VecDeque<T>,
    cap: usize,
}

impl<T: Clone> Ring<T> {
    pub fn new(cap: usize) -> Self {
        Self {
            items: VecDeque::with_capacity(cap),
            cap,
        }
    }

    pub fn push(&mut self, item: T) {
        if self.items.len() == self.cap {
            self.items.pop_front();
        }
        self.items.push_back(item);
    }

    /// The items, oldest first.
    pub fn to_vec(&self) -> Vec<T> {
        self.items.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_items_oldest_first() {
        let mut r = Ring::new(3);
        for i in 1..=5 {
            r.push(i);
        }
        assert_eq!(r.to_vec(), vec![3, 4, 5]);
    }

    #[test]
    fn under_capacity_keeps_everything() {
        let mut r = Ring::new(3);
        r.push('a');
        r.push('b');
        assert_eq!(r.to_vec(), vec!['a', 'b']);
    }

    #[test]
    fn empty_is_empty() {
        let r: Ring<u8> = Ring::new(2);
        assert!(r.to_vec().is_empty());
    }
}
