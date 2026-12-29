use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct PowerShellRunner;

impl LanguageRunner for PowerShellRunner {
    fn language(&self) -> Language {
        Language::Powershell
    }

    fn tool(&self) -> &'static str {
        "pwsh"
    }

    fn needs_compile(&self) -> bool {
        false
    }

    fn plan(&self, source: &Path, tool: &str, _workdir: &Path) -> AppResult<CompilePlan> {
        Ok(CompilePlan {
            program: tool.to_string(),
            args: vec![
                "-NoProfile".to_string(),
                "-ExecutionPolicy".to_string(),
                "Bypass".to_string(),
                "-File".to_string(),
            ],
            output_path: None,
            runtime_program: tool.to_string(),
            runtime_args: vec![
                "-NoProfile".to_string(),
                "-ExecutionPolicy".to_string(),
                "Bypass".to_string(),
                "-File".to_string(),
                source.to_string_lossy().to_string(),
            ],
        })
    }
}
