use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessSample {
    pub pid: u32,
    pub name: String,
    pub memory_mb: f64,
    pub cpu_percent: f64,
    pub threads: usize,
    pub children: usize,
    pub run_time_secs: u64,
    pub disk_read_mb: f64,
    pub disk_write_mb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessTreeSample {
    pub root: Option<ProcessSample>,
    pub children: Vec<ProcessSample>,
    pub total_memory_mb: f64,
    pub total_cpu_percent: f64,
    pub alerts: Vec<String>,
}

pub fn sample_tree(pid: u32, memory_limit_mb: u64) -> ProcessTreeSample {
    let mut system = System::new();
    let root_pid = Pid::from_u32(pid);
    system.refresh_processes(ProcessesToUpdate::All, true);

    let to_sample = |p: &sysinfo::Process| ProcessSample {
        pid: p.pid().as_u32(),
        name: p.name().to_string_lossy().to_string(),
        memory_mb: p.memory() as f64 / (1024.0 * 1024.0),
        cpu_percent: p.cpu_usage() as f64,
        threads: p.tasks().map(|t| t.len()).unwrap_or(1),
        children: 0,
        run_time_secs: p.run_time(),
        disk_read_mb: p.disk_usage().read_bytes as f64 / (1024.0 * 1024.0),
        disk_write_mb: p.disk_usage().written_bytes as f64 / (1024.0 * 1024.0),
    };

    let root = system.process(root_pid).map(to_sample);
    let children: Vec<ProcessSample> = root
        .as_ref()
        .map(|_| {
            system
                .processes()
                .values()
                .filter(|p| p.parent() == Some(root_pid))
                .map(to_sample)
                .collect()
        })
        .unwrap_or_default();

    let total_memory_mb = root.as_ref().map(|r| r.memory_mb).unwrap_or(0.0)
        + children.iter().map(|c| c.memory_mb).sum::<f64>();
    let total_cpu_percent = root.as_ref().map(|r| r.cpu_percent).unwrap_or(0.0)
        + children.iter().map(|c| c.cpu_percent).sum::<f64>();

    let mut alerts = Vec::new();
    if memory_limit_mb > 0 && total_memory_mb > memory_limit_mb as f64 {
        alerts.push(format!(
            "Przekroczono limit pamięci: {:.1} MB > {} MB",
            total_memory_mb, memory_limit_mb
        ));
    }
    if total_cpu_percent > 95.0 {
        alerts.push(format!("Wysokie zużycie CPU: {:.1}%", total_cpu_percent));
    }

    ProcessTreeSample {
        root,
        children,
        total_memory_mb,
        total_cpu_percent,
        alerts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_pid_returns_empty_tree() {
        let sample = sample_tree(u32::MAX - 1, 128);
        assert!(sample.root.is_none());
        assert!(sample.children.is_empty());
        assert_eq!(sample.total_memory_mb, 0.0);
    }
}
