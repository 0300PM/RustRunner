use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::runners::{CompilePlan, Language};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub extension: String,
    pub tool: String,
    pub available: bool,
    pub path: Option<String>,
    pub version: Option<String>,
}

pub trait LanguageProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn extension(&self) -> &'static str;
    fn tool_candidates(&self) -> Vec<&'static str>;
    fn version_args(&self) -> Vec<&'static str> {
        vec!["--version"]
    }
    fn needs_compile(&self) -> bool;
    fn detect(&self, configured: &std::collections::HashMap<String, String>) -> Option<PathBuf>;
    fn validate(&self, source: &Path) -> AppResult<()>;
    fn build_plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan>;
    fn get_version(&self, tool: &Path) -> Option<String>;
}

pub struct StaticProvider {
    pub language: Language,
}

impl StaticProvider {
    pub fn new(language: Language) -> Self {
        Self { language }
    }
}

impl LanguageProvider for StaticProvider {
    fn id(&self) -> &'static str {
        self.language.id()
    }

    fn display_name(&self) -> &'static str {
        self.language.display_name()
    }

    fn extension(&self) -> &'static str {
        self.language.extension()
    }

    fn tool_candidates(&self) -> Vec<&'static str> {
        crate::runners::candidate_tools(self.language)
    }

    fn version_args(&self) -> Vec<&'static str> {
        crate::runners::runner_for(self.language).version_args()
    }

    fn needs_compile(&self) -> bool {
        crate::runners::runner_for(self.language).needs_compile()
    }

    fn detect(&self, configured: &std::collections::HashMap<String, String>) -> Option<PathBuf> {
        crate::runners::resolve_tool(self.language, configured, &self.tool_candidates())
    }

    fn validate(&self, source: &Path) -> AppResult<()> {
        crate::runners::validate_source(self.language, source)
    }

    fn build_plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        crate::runners::runner_for(self.language).plan(source, tool, workdir)
    }

    fn get_version(&self, tool: &Path) -> Option<String> {
        let args = self.version_args();
        crate::runners::detect_version(tool, &args)
    }
}

pub struct PluginLanguageProvider {
    spec: crate::runners::PluginLanguage,
}

impl PluginLanguageProvider {
    pub fn new(spec: crate::runners::PluginLanguage) -> Self {
        Self { spec }
    }
}

impl LanguageProvider for PluginLanguageProvider {
    fn id(&self) -> &'static str {
        Box::leak(self.spec.id.clone().into_boxed_str())
    }

    fn display_name(&self) -> &'static str {
        Box::leak(self.spec.display_name.clone().into_boxed_str())
    }

    fn extension(&self) -> &'static str {
        Box::leak(self.spec.extension.clone().into_boxed_str())
    }

    fn tool_candidates(&self) -> Vec<&'static str> {
        if self.spec.tool_candidates.is_empty() {
            vec![Box::leak(self.spec.tool.clone().into_boxed_str()) as &'static str]
        } else {
            self.spec
                .tool_candidates
                .iter()
                .map(|c| Box::leak(c.clone().into_boxed_str()) as &'static str)
                .collect()
        }
    }

    fn version_args(&self) -> Vec<&'static str> {
        self.spec
            .version_args
            .iter()
            .map(|a| Box::leak(a.clone().into_boxed_str()) as &'static str)
            .collect()
    }

    fn needs_compile(&self) -> bool {
        self.spec.needs_compile
    }

    fn detect(&self, configured: &std::collections::HashMap<String, String>) -> Option<PathBuf> {
        let candidates = self.tool_candidates();
        crate::runners::resolve_tool(crate::runners::Language::Python, configured, &candidates)
    }

    fn validate(&self, source: &Path) -> AppResult<()> {
        if !source.exists() {
            return Err(AppError::Other("plik źródłowy nie istnieje".into()));
        }
        Ok(())
    }

    fn build_plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        use crate::runners::LanguageRunner;
        crate::runners::PluginLanguageRunner::new(self.spec.clone()).plan(source, tool, workdir)
    }

    fn get_version(&self, tool: &Path) -> Option<String> {
        let args = self.version_args();
        crate::runners::detect_version(tool, &args)
    }
}

pub fn all_providers() -> Vec<StaticProvider> {
    Language::all()
        .iter()
        .map(|lang| StaticProvider::new(*lang))
        .collect()
}

pub fn provider_info(
    provider: &dyn LanguageProvider,
    configured: &std::collections::HashMap<String, String>,
) -> ProviderInfo {
    let path = provider.detect(configured);
    let version = path.as_ref().and_then(|p| provider.get_version(p));
    ProviderInfo {
        id: provider.id().to_string(),
        name: provider.display_name().to_string(),
        extension: provider.extension().to_string(),
        tool: provider.tool_candidates().first().copied().unwrap_or("").to_string(),
        available: path.is_some(),
        path: path.map(|p| p.to_string_lossy().to_string()),
        version,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_providers_cover_all_languages() {
        assert_eq!(all_providers().len(), Language::all().len());
    }

    #[test]
    fn validate_rejects_wrong_extension() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("main.txt");
        std::fs::write(&file, "x").expect("write");
        assert!(crate::runners::validate_source(Language::Python, &file).is_err());
    }

    #[test]
    fn validate_accepts_matching_extension() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("main.py");
        std::fs::write(&file, "print(1)").expect("write");
        assert!(crate::runners::validate_source(Language::Python, &file).is_ok());
    }

    #[test]
    fn provider_reports_extension_and_tool() {
        let provider = StaticProvider::new(Language::Cpp);
        assert_eq!(provider.extension(), "cpp");
        assert!(provider.tool_candidates().contains(&"g++"));
    }
}
