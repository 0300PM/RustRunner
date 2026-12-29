pub mod backup;
pub mod shortcuts;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub font_size: u32,
    pub font_family: String,
    pub default_timeout_ms: u64,
    pub default_memory_limit_mb: u64,
    pub benchmark_repetitions: u32,
    pub projects_dir: String,
    pub compiler_paths: std::collections::HashMap<String, String>,
    pub sandbox_enabled: bool,
    pub security_profile: String,
    #[serde(default)]
    pub shortcuts: std::collections::BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            font_size: 14,
            font_family: "JetBrains Mono".to_string(),
            default_timeout_ms: 10_000,
            default_memory_limit_mb: 512,
            benchmark_repetitions: 10,
            projects_dir: default_projects_dir().to_string_lossy().to_string(),
            compiler_paths: std::collections::HashMap::new(),
            sandbox_enabled: true,
            security_profile: "restricted".to_string(),
            shortcuts: std::collections::BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &PathBuf) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let data = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())
    }
}

pub fn config_path() -> PathBuf {
    directories::ProjectDirs::from("com", "rustrunner", "RustRunner")
        .map(|d| d.config_dir().join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("rustrunner-settings.json"))
}

pub fn default_projects_dir() -> PathBuf {
    directories::UserDirs::new()
        .and_then(|d| d.document_dir().map(|p| p.join("RustRunnerProjects")))
        .unwrap_or_else(|| PathBuf::from("RustRunnerProjects"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("settings.json");
        let mut s = Settings::default();
        s.font_size = 18;
        s.save(&path).expect("save");
        let loaded = Settings::load(&path);
        assert_eq!(loaded.font_size, 18);
    }

    #[test]
    fn missing_file_returns_defaults() {
        let loaded = Settings::load(&PathBuf::from("does-not-exist-settings.json"));
        assert_eq!(loaded.theme, "dark");
    }
}
