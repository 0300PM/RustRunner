use std::path::Path;

use crate::core::error::AppResult;
use crate::plugins::{PluginInfo, discover, plugins_dir};

pub fn list_plugins(dir: Option<&Path>) -> Vec<PluginInfo> {
    let default_dir = plugins_dir();
    let target = dir.unwrap_or(&default_dir);
    discover(target)
}

pub fn install_manifest(dir: &Path, file_name: &str, json: &str) -> AppResult<PluginInfo> {
    let manifest = crate::plugins::parse_manifest(json)?;
    std::fs::create_dir_all(dir)?;
    let safe_name: String = file_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
        .collect();
    let name = if safe_name.is_empty() {
        format!("{}.json", manifest.id)
    } else {
        safe_name
    };
    let path = dir.join(name);
    std::fs::write(&path, json)?;
    Ok(PluginInfo {
        manifest,
        path: path.to_string_lossy().to_string(),
        enabled: true,
        errors: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_and_lists_plugin() {
        let dir = tempfile::tempdir().expect("tempdir");
        let json = r#"{"id":"demo","name":"Demo","version":"0.1.0","languages":["zig"]}"#;
        let info = install_manifest(dir.path(), "../evil name.json", json).expect("install");
        assert_eq!(info.manifest.id, "demo");
        assert!(info.path.contains("evil"));
        let listed = list_plugins(Some(dir.path()));
        assert_eq!(listed.len(), 1);
    }

    #[test]
    fn rejects_invalid_plugin_on_install() {
        let dir = tempfile::tempdir().expect("tempdir");
        let json = r#"{"id":"demo","name":"Demo","version":"0.1.0","permissions":["system"]}"#;
        assert!(install_manifest(dir.path(), "demo.json", json).is_err());
    }
}
