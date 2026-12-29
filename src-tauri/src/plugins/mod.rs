use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod hooks;
pub mod language;
pub mod loader;

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub requires: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    pub manifest: PluginManifest,
    pub path: String,
    pub enabled: bool,
    pub errors: Vec<String>,
}

pub const ALLOWED_PERMISSIONS: &[&str] = &["language", "tool", "analyzer", "ui"];

pub fn parse_manifest(json: &str) -> AppResult<PluginManifest> {
    let manifest: PluginManifest = serde_json::from_str(json).map_err(AppError::Serde)?;
    validate_manifest(&manifest)?;
    Ok(manifest)
}

pub fn validate_manifest(manifest: &PluginManifest) -> AppResult<()> {
    if manifest.id.trim().is_empty() {
        return Err(AppError::Other("plugin bez id".into()));
    }
    if manifest.version.trim().is_empty() {
        return Err(AppError::Other("plugin bez wersji".into()));
    }
    for permission in &manifest.permissions {
        if !ALLOWED_PERMISSIONS.contains(&permission.as_str()) {
            return Err(AppError::Other(format!(
                "plugin {} żąda nieznanego uprawnienia: {}",
                manifest.id, permission
            )));
        }
    }
    Ok(())
}

pub fn plugins_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "rustrunner", "RustRunner")
        .map(|d| d.data_dir().join("plugins"))
        .unwrap_or_else(|| PathBuf::from("plugins"))
}

pub fn discover(dir: &Path) -> Vec<PluginInfo> {
    let mut found = Vec::new();
    let Ok(read) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in read.flatten() {
        let path = entry.path();
        let manifest_path = if path.is_dir() {
            path.join("plugin.json")
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            path.clone()
        } else {
            continue;
        };
        if !manifest_path.exists() {
            continue;
        }
        let json = match std::fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(err) => {
                found.push(PluginInfo {
                    manifest: PluginManifest {
                        id: "invalid".to_string(),
                        name: "invalid".to_string(),
                        version: "0".to_string(),
                        description: String::new(),
                        languages: Vec::new(),
                        tools: Vec::new(),
                        permissions: Vec::new(),
                        requires: Vec::new(),
                    },
                    path: manifest_path.to_string_lossy().to_string(),
                    enabled: false,
                    errors: vec![err.to_string()],
                });
                continue;
            }
        };
        match parse_manifest(&json) {
            Ok(manifest) => found.push(PluginInfo {
                manifest,
                path: manifest_path.to_string_lossy().to_string(),
                enabled: true,
                errors: Vec::new(),
            }),
            Err(err) => found.push(PluginInfo {
                manifest: PluginManifest {
                    id: "invalid".to_string(),
                    name: "invalid".to_string(),
                    version: "0".to_string(),
                    description: String::new(),
                    languages: Vec::new(),
                    tools: Vec::new(),
                    permissions: Vec::new(),
                    requires: Vec::new(),
                },
                path: manifest_path.to_string_lossy().to_string(),
                enabled: false,
                errors: vec![err.to_string()],
            }),
        }
    }
    found
}

pub fn registry_map(plugins: &[PluginInfo]) -> HashMap<String, PluginInfo> {
    plugins
        .iter()
        .map(|p| (p.manifest.id.clone(), p.clone()))
        .collect()
}

pub fn language_ids(plugins: &[PluginInfo]) -> Vec<String> {
    plugins
        .iter()
        .filter(|p| p.enabled)
        .flat_map(|p| p.manifest.languages.iter().cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_json() -> &'static str {
        r#"{
            "id": "sample-plugin",
            "name": "Sample",
            "version": "1.0.0",
            "description": "test",
            "languages": ["zig"],
            "tools": ["zig"],
            "permissions": ["language", "tool"],
            "requires": []
        }"#
    }

    #[test]
    fn parses_valid_manifest() {
        let manifest = parse_manifest(manifest_json()).expect("manifest");
        assert_eq!(manifest.id, "sample-plugin");
        assert_eq!(manifest.languages, vec!["zig"]);
    }

    #[test]
    fn rejects_unknown_permission() {
        let json = r#"{"id":"p","name":"P","version":"1","permissions":["root"]}"#;
        assert!(parse_manifest(json).is_err());
    }

    #[test]
    fn rejects_missing_version() {
        let json = r#"{"id":"p","name":"P","version":""}"#;
        assert!(parse_manifest(json).is_err());
    }

    #[test]
    fn discovers_plugins_from_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let plugin_dir = dir.path().join("sample");
        std::fs::create_dir_all(&plugin_dir).expect("mkdir");
        std::fs::write(plugin_dir.join("plugin.json"), manifest_json()).expect("write");
        let found = discover(dir.path());
        assert_eq!(found.len(), 1);
        assert!(found[0].enabled);
        assert_eq!(language_ids(&found), vec!["zig"]);
    }

    #[test]
    fn invalid_manifest_is_reported_not_panicking() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("broken.json"), "{ not json").expect("write");
        let found = discover(dir.path());
        assert_eq!(found.len(), 1);
        assert!(!found[0].enabled);
        assert!(!found[0].errors.is_empty());
    }
}
