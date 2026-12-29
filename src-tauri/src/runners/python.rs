use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct PythonRunner;

impl LanguageRunner for PythonRunner {
    fn language(&self) -> Language {
        Language::Python
    }

    fn tool(&self) -> &'static str {
        "python"
    }

    fn needs_compile(&self) -> bool {
        false
    }

    fn plan(&self, source: &Path, tool: &str, _workdir: &Path) -> AppResult<CompilePlan> {
        Ok(CompilePlan {
            program: tool.to_string(),
            args: vec!["-I".to_string(), "-B".to_string()],
            output_path: None,
            runtime_program: tool.to_string(),
            runtime_args: vec![
                "-I".to_string(),
                "-B".to_string(),
                source.to_string_lossy().to_string(),
            ],
        })
    }
}
