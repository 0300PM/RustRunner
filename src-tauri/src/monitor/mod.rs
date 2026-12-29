pub mod dashboard;
pub mod procmon;

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct MemorySample {
    pub memory_mb: f64,
    pub cpu_percent: Option<f64>,
    pub limit_mb: f64,
    pub over_limit: bool,
}

pub struct MemoryTracker {
    pid: Option<Pid>,
    limit_mb: u64,
    system: Mutex<System>,
}

impl MemoryTracker {
    pub fn new(pid: Option<u32>, limit_mb: u64) -> Self {
        Self {
            pid: pid.map(Pid::from_u32),
            limit_mb,
            system: Mutex::new(System::new()),
        }
    }

    pub fn sample(&self) -> MemorySample {
        let mut system = match self.system.lock() {
            Ok(guard) => guard,
            Err(_) => return MemorySample::default(),
        };
        let Some(pid) = self.pid else {
            return MemorySample::default();
        };
        system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
        let Some(process) = system.process(pid) else {
            return MemorySample {
                memory_mb: 0.0,
                cpu_percent: None,
                limit_mb: self.limit_mb as f64,
                over_limit: false,
            };
        };
        let memory_mb = process.memory() as f64 / (1024.0 * 1024.0);
        let cpu = process.cpu_usage() as f64;
        MemorySample {
            memory_mb,
            cpu_percent: Some(cpu),
            limit_mb: self.limit_mb as f64,
            over_limit: self.limit_mb > 0 && memory_mb > self.limit_mb as f64,
        }
    }

    pub fn over_limit(&self) -> bool {
        self.sample().over_limit
    }
}

pub fn system_snapshot() -> (f64, f64) {
    let mut system = System::new();
    system.refresh_memory();
    let total_mb = system.total_memory() as f64 / (1024.0 * 1024.0);
    let used_mb = system.used_memory() as f64 / (1024.0 * 1024.0);
    (used_mb, total_mb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_without_pid_returns_empty_sample() {
        let tracker = MemoryTracker::new(None, 128);
        let sample = tracker.sample();
        assert_eq!(sample.memory_mb, 0.0);
        assert!(!sample.over_limit);
    }
}
