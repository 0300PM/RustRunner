use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct KotlinRunner;

impl LanguageRunner for KotlinRunner {
    fn language(&self) -> Language {
        Language::Kotlin
    }

    fn tool(&self) -> &'static str {
        "kotlinc"
    }

    fn needs_compile(&self) -> bool {
        false
    }

    fn plan(&self, source: &Path, tool: &str, _workdir: &Path) -> AppResult<CompilePlan> {
        Ok(CompilePlan {
            program: tool.to_string(),
            args: Vec::new(),
            output_path: None,
            runtime_program: tool.to_string(),
            runtime_args: vec![source.to_string_lossy().to_string()],
        })
    }
}
