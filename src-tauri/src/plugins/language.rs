use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::runners::provider::LanguageProvider;
use crate::runners::{CompilePlan, PluginLanguage};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginLanguageSpec {
    pub id: String,
    pub name: String,
    pub extension: String,
    #[serde(default)]
    pub tool: String,
    #[serde(default)]
    pub tool_candidates: Vec<String>,
    #[serde(default)]
    pub version_args: Vec<String>,
    #[serde(default)]
    pub compile_args: Vec<String>,
    #[serde(default)]
    pub run_args: Vec<String>,
    #[serde(default)]
    pub needs_compile: bool,
}

pub fn load_spec(plugin_dir: &Path) -> AppResult<Vec<PluginLanguageSpec>> {
    let path = plugin_dir.join("languages.json");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path)?;
    let specs: Vec<PluginLanguageSpec> = serde_json::from_str(&text).map_err(AppError::Serde)?;
    for spec in &specs {
        validate_spec(spec)?;
    }
    Ok(specs)
}

pub fn validate_spec(spec: &PluginLanguageSpec) -> AppResult<()> {
    if spec.id.trim().is_empty() {
        return Err(AppError::Other("język pluginu bez id".into()));
    }
    if spec.extension.trim().is_empty() {
        return Err(AppError::Other(format!(
            "język {} pluginu bez rozszerzenia",
            spec.id
        )));
    }
    if spec.tool.trim().is_empty() && spec.tool_candidates.is_empty() {
        return Err(AppError::Other(format!(
            "język {} pluginu nie wskazuje narzędzia",
            spec.id
        )));
    }
    if crate::runners::Language::from_id(&spec.id).is_ok() {
        return Err(AppError::Other(format!(
            "język {} jest już wbudowany i nie może być nadpisany przez plugin",
            spec.id
        )));
    }
    Ok(())
}

pub fn plugin_languages(plugins: &[crate::plugins::PluginInfo]) -> Vec<PluginLanguage> {
    let mut out = Vec::new();
    for plugin in plugins.iter().filter(|p| p.enabled) {
        let dir = Path::new(&plugin.path)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_default();
        let Ok(specs) = load_spec(&dir) else {
            continue;
        };
        for spec in specs {
            if !plugin.manifest.languages.contains(&spec.id) {
                continue;
            }
            if out.iter().any(|l: &PluginLanguage| l.id == spec.id) {
                continue;
            }
            out.push(PluginLanguage {
                id: spec.id.clone(),
                display_name: spec.name.clone(),
                extension: spec.extension.clone(),
                tool: spec.tool.clone(),
                tool_candidates: spec.tool_candidates.clone(),
                version_args: spec.version_args.clone(),
                compile_args: spec.compile_args.clone(),
                run_args: spec.run_args.clone(),
                needs_compile: spec.needs_compile,
                plugin_id: plugin.manifest.id.clone(),
            });
        }
    }
    out
}

pub fn plugin_provider(language: &PluginLanguage) -> Box<dyn LanguageProvider> {
    Box::new(crate::runners::provider::PluginLanguageProvider::new(language.clone()))
}

pub fn toolchain_status(
    language: &PluginLanguage,
    configured: &HashMap<String, String>,
) -> crate::runners::ToolchainStatus {
    let runner = crate::runners::provider::PluginLanguageProvider::new(language.clone());
    let resolved = runner.detect(configured);
    match resolved {
        Some(path) => crate::runners::ToolchainStatus {
            language: language.id.clone(),
            available: true,
            tool: language.tool.clone(),
            path: Some(path.to_string_lossy().to_string()),
            version: runner.get_version(&path),
            message: None,
        },
        None => crate::runners::ToolchainStatus {
            language: language.id.clone(),
            available: false,
            tool: language.tool.clone(),
            path: None,
            version: None,
            message: Some(format!(
                "Nie znaleziono narzędzia {} dla języka {} (plugin {})",
                language.tool, language.display_name, language.plugin_id
            )),
        },
    }
}

pub fn build_plan(language: &PluginLanguage, source: &Path, workdir: &Path) -> AppResult<CompilePlan> {
    let runner = crate::runners::provider::PluginLanguageProvider::new(language.clone());
    let tool = language.tool.clone();
    runner.build_plan(source, &tool, workdir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> PluginLanguageSpec {
        PluginLanguageSpec {
            id: "crystal".into(),
            name: "Crystal".into(),
            extension: "cr".into(),
            tool: "crystal".into(),
            tool_candidates: vec!["crystal".into()],
            version_args: vec!["--version".into()],
            compile_args: vec!["build".into()],
            run_args: vec![].into(),
            needs_compile: true,
        }
    }

    #[test]
    fn accepts_new_language() {
        assert!(validate_spec(&spec()).is_ok());
    }

    #[test]
    fn rejects_builtin_language_id() {
        let mut s = spec();
        s.id = "rust".into();
        assert!(validate_spec(&s).is_err());
    }

    #[test]
    fn rejects_missing_tool() {
        let mut s = spec();
        s.tool = String::new();
        s.tool_candidates.clear();
        assert!(validate_spec(&s).is_err());
    }

    #[test]
    fn loads_specs_from_plugin_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let json = serde_json::to_string(&vec![spec()]).expect("json");
        std::fs::write(dir.path().join("languages.json"), json).expect("write");
        let specs = load_spec(dir.path()).expect("load");
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].extension, "cr");
    }

    #[test]
    fn plugin_without_languages_file_is_empty() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(load_spec(dir.path()).expect("load").is_empty());
    }
}
