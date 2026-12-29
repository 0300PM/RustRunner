use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct ZigRunner;

impl LanguageRunner for ZigRunner {
    fn language(&self) -> Language {
        Language::Zig
    }

    fn tool(&self) -> &'static str {
        "zig"
    }

    fn needs_compile(&self) -> bool {
        true
    }

    fn version_args(&self) -> Vec<&'static str> {
        vec!["version"]
    }

    fn plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        let output = workdir.join("main_bin");
        Ok(CompilePlan {
            program: tool.to_string(),
            args: vec![
                "build-exe".to_string(),
                source.to_string_lossy().to_string(),
                format!("-femit-bin={}", output.to_string_lossy()),
            ],
            output_path: Some(output.clone()),
            runtime_program: output.to_string_lossy().to_string(),
            runtime_args: Vec::new(),
        })
    }
}
