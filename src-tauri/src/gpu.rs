//! The NVIDIA GPU, read through the driver's own library (NVML).

use std::collections::HashMap;

use nvml_wrapper::enums::device::UsedGpuMemory;
use nvml_wrapper::Nvml;

use crate::log;
use crate::programs::GpuUse;

/// One reading of the GPU.
#[derive(Debug, Default)]
pub struct Reading {
    /// Share of time it was busy, 0 to 100.
    pub busy: u32,
    pub mem_used: u64,
    pub mem_total: u64,
    /// What each process uses, by process id.
    pub procs: HashMap<u32, GpuUse>,
}

pub struct Gpu {
    nvml: Nvml,
    pub name: String,
    /// The driver's timestamp of the last per-process sample read, so the
    /// next read only returns newer ones.
    last_seen: u64,
}

impl Gpu {
    /// The first NVIDIA GPU, or `None` without the driver or a GPU: the
    /// window then says there is no GPU reading.
    pub fn open() -> Option<Self> {
        let nvml = match Nvml::init() {
            Ok(n) => n,
            Err(e) => {
                log::info(&format!("no NVIDIA GPU reading: {e}"));
                return None;
            }
        };
        let name = nvml.device_by_index(0).ok()?.name().unwrap_or_default();
        Some(Self {
            nvml,
            name,
            last_seen: 0,
        })
    }

    pub fn read(&mut self) -> Option<Reading> {
        let dev = self.nvml.device_by_index(0).ok()?;
        let util = dev.utilization_rates().ok()?;
        let mem = dev.memory_info().ok()?;
        let mut r = Reading {
            busy: util.gpu,
            mem_used: mem.used,
            mem_total: mem.total,
            procs: HashMap::new(),
        };
        // A process can be in both lists; its memory is the same in each.
        let graphics = dev.running_graphics_processes().unwrap_or_default();
        let compute = dev.running_compute_processes().unwrap_or_default();
        for p in graphics.into_iter().chain(compute) {
            let used = match p.used_gpu_memory {
                UsedGpuMemory::Used(b) => b,
                UsedGpuMemory::Unavailable => 0,
            };
            let e = r.procs.entry(p.pid).or_default();
            e.mem = e.mem.max(used);
        }
        // The driver keeps samples for a few seconds; take each process's
        // newest one since the last read.
        if let Ok(samples) = dev.process_utilization_stats(self.last_seen) {
            let mut newest: HashMap<u32, (u64, u32)> = HashMap::new();
            for s in samples {
                self.last_seen = self.last_seen.max(s.timestamp);
                let e = newest.entry(s.pid).or_insert((0, 0));
                if s.timestamp >= e.0 {
                    *e = (s.timestamp, s.sm_util);
                }
            }
            for (pid, (_, busy)) in newest {
                r.procs.entry(pid).or_default().busy = busy;
            }
        }
        Some(r)
    }
}
