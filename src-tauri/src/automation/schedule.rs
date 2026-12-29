use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleEntry {
    pub name: String,
    pub pipeline: String,
    pub interval_minutes: u64,
    pub enabled: bool,
    pub last_run: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub entries: Vec<ScheduleEntry>,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

pub fn schedule_file(root: &Path) -> PathBuf {
    root.join("rustrunner.schedule.json")
}

pub fn load(root: &Path) -> Schedule {
    let path = schedule_file(root);
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(root: &Path, schedule: &Schedule) -> AppResult<PathBuf> {
    for entry in &schedule.entries {
        if entry.name.trim().is_empty() {
            return Err(AppError::Other("wpis harmonogramu bez nazwy".into()));
        }
        if entry.interval_minutes == 0 {
            return Err(AppError::Other(format!(
                "wpis {} ma zerowy interwał",
                entry.name
            )));
        }
    }
    let path = schedule_file(root);
    let text = serde_json::to_string_pretty(schedule).map_err(AppError::Serde)?;
    std::fs::write(&path, text)?;
    Ok(path)
}

pub fn due(entry: &ScheduleEntry, now_minutes: u64) -> bool {
    if !entry.enabled {
        return false;
    }
    match &entry.last_run {
        None => true,
        Some(stamp) => {
            let last = chrono::DateTime::parse_from_rfc3339(stamp)
                .map(|dt| dt.timestamp() / 60)
                .unwrap_or(0) as u64;
            now_minutes.saturating_sub(last) >= entry.interval_minutes
        }
    }
}

pub fn mark_run(entry: &mut ScheduleEntry) {
    entry.last_run = Some(chrono::Utc::now().to_rfc3339());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(interval: u64) -> ScheduleEntry {
        ScheduleEntry {
            name: "nightly".into(),
            pipeline: "build".into(),
            interval_minutes: interval,
            enabled: true,
            last_run: None,
        }
    }

    #[test]
    fn entry_without_last_run_is_due() {
        assert!(due(&entry(5), 100));
    }

    #[test]
    fn disabled_entry_is_never_due() {
        let mut e = entry(5);
        e.enabled = false;
        assert!(!due(&e, 100));
    }

    #[test]
    fn respects_interval() {
        let mut e = entry(10);
        mark_run(&mut e);
        let now = chrono::Utc::now().timestamp() as u64 / 60;
        assert!(!due(&e, now));
        assert!(due(&e, now + 11));
    }

    #[test]
    fn rejects_zero_interval() {
        let dir = tempfile::tempdir().expect("tempdir");
        let schedule = Schedule {
            entries: vec![entry(0)],
        };
        assert!(save(dir.path(), &schedule).is_err());
    }

    #[test]
    fn saves_and_loads_schedule() {
        let dir = tempfile::tempdir().expect("tempdir");
        let schedule = Schedule {
            entries: vec![entry(15)],
        };
        save(dir.path(), &schedule).expect("save");
        let loaded = load(dir.path());
        assert_eq!(loaded.entries.len(), 1);
        assert_eq!(loaded.entries[0].interval_minutes, 15);
    }
}
