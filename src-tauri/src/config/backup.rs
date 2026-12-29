use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::Settings;
use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigBackup {
    pub created_at: String,
    pub app_version: String,
    pub settings: Settings,
}

pub fn backup_dir(base: &Path) -> PathBuf {
    base.join("backups")
}

pub fn create_backup(base: &Path, settings: &Settings) -> AppResult<PathBuf> {
    let dir = backup_dir(base);
    std::fs::create_dir_all(&dir)?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let path = dir.join(format!("config-{stamp}.json"));
    let backup = ConfigBackup {
        created_at: chrono::Utc::now().to_rfc3339(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        settings: settings.clone(),
    };
    let text = serde_json::to_string_pretty(&backup).map_err(AppError::Serde)?;
    std::fs::write(&path, text)?;
    Ok(path)
}

pub fn list_backups(base: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(backup_dir(base))
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found.reverse();
    found
}

pub fn restore_backup(path: &Path) -> AppResult<Settings> {
    let text = std::fs::read_to_string(path)?;
    let backup: ConfigBackup = serde_json::from_str(&text).map_err(AppError::Serde)?;
    Ok(backup.settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_lists_backups() {
        let dir = tempfile::tempdir().expect("tempdir");
        let settings = Settings::default();
        let path = create_backup(dir.path(), &settings).expect("backup");
        assert!(path.exists());
        let list = list_backups(dir.path());
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn restores_settings_from_backup() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut settings = Settings::default();
        settings.default_timeout_ms = 4242;
        let path = create_backup(dir.path(), &settings).expect("backup");
        let restored = restore_backup(&path).expect("restore");
        assert_eq!(restored.default_timeout_ms, 4242);
    }

    #[test]
    fn corrupt_backup_is_an_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("bad.json");
        std::fs::write(&path, "not json").expect("write");
        assert!(restore_backup(&path).is_err());
    }
}
