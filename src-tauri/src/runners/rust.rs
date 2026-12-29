use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct RustRunner;

impl LanguageRunner for RustRunner {
    fn language(&self) -> Language {
        Language::Rust
    }

    fn tool(&self) -> &'static str {
        "rustc"
    }

    fn plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        let binary = workdir.join("main");
        let binary_str = binary.to_string_lossy().to_string();
        Ok(CompilePlan {
            program: tool.to_string(),
            args: vec![
                source.to_string_lossy().to_string(),
                "-O".to_string(),
                "-o".to_string(),
                binary_str.clone(),
            ],
            output_path: Some(binary),
            runtime_program: binary_str,
            runtime_args: Vec::new(),
        })
    }
}
