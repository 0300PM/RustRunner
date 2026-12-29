use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shortcut {
    pub action: String,
    pub keys: String,
}

pub fn default_shortcuts() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    map.insert("run".to_string(), "F5".to_string());
    map.insert("build".to_string(), "F6".to_string());
    map.insert("benchmark".to_string(), "Ctrl+Shift+B".to_string());
    map.insert("analysis".to_string(), "Ctrl+Shift+A".to_string());
    map.insert("tests".to_string(), "Ctrl+Shift+T".to_string());
    map.insert("palette".to_string(), "Ctrl+P".to_string());
    map.insert("save".to_string(), "Ctrl+Shift+S".to_string());
    map.insert("search".to_string(), "Ctrl+Shift+F".to_string());
    map
}

pub fn normalize(keys: &str) -> AppResult<String> {
    let trimmed = keys.trim();
    if trimmed.is_empty() {
        return Err(AppError::Other("skrót nie może być pusty".into()));
    }
    let parts: Vec<&str> = trimmed.split('+').map(|p| p.trim()).collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(AppError::Other(format!("nieprawidłowy skrót: {keys}")));
    }
    let mut modifiers = Vec::new();
    let mut key = String::new();
    for part in parts {
        let lower = part.to_lowercase();
        match lower.as_str() {
            "ctrl" | "control" => modifiers.push("Ctrl".to_string()),
            "shift" => modifiers.push("Shift".to_string()),
            "alt" => modifiers.push("Alt".to_string()),
            "meta" | "cmd" => modifiers.push("Meta".to_string()),
            _ => key = part.to_uppercase(),
        }
    }
    if key.is_empty() {
        return Err(AppError::Other(format!("skrót bez klawisza: {keys}")));
    }
    modifiers.push(key);
    Ok(modifiers.join("+"))
}

pub fn merge(custom: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut map = default_shortcuts();
    for (action, keys) in custom {
        if let Ok(normalized) = normalize(keys) {
            map.insert(action.clone(), normalized);
        }
    }
    map
}

pub fn conflicts(map: &BTreeMap<String, String>) -> Vec<String> {
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut out = Vec::new();
    for (action, keys) in map {
        if let Some(previous) = seen.get(keys) {
            out.push(format!("{keys}: {previous} i {action}"));
        } else {
            seen.insert(keys.clone(), action.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_modifier_case() {
        assert_eq!(normalize("ctrl+shift+b").expect("ok"), "Ctrl+Shift+B");
    }

    #[test]
    fn rejects_shortcut_without_key() {
        assert!(normalize("ctrl+").is_err());
        assert!(normalize("").is_err());
    }

    #[test]
    fn merge_overrides_defaults() {
        let mut custom = BTreeMap::new();
        custom.insert("run".to_string(), "ctrl+r".to_string());
        let merged = merge(&custom);
        assert_eq!(merged.get("run").map(|s| s.as_str()), Some("Ctrl+R"));
        assert_eq!(merged.get("benchmark").map(|s| s.as_str()), Some("Ctrl+Shift+B"));
    }

    #[test]
    fn detects_conflicts() {
        let mut map = default_shortcuts();
        map.insert("extra".to_string(), "Ctrl+P".to_string());
        let found = conflicts(&map);
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("Ctrl+P"));
    }
}
