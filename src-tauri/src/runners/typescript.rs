use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct TypeScriptRunner;

impl LanguageRunner for TypeScriptRunner {
    fn language(&self) -> Language {
        Language::Typescript
    }

    fn tool(&self) -> &'static str {
        "tsx"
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
