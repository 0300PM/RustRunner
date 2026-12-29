use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct CRunner;

impl LanguageRunner for CRunner {
    fn language(&self) -> Language {
        Language::C
    }

    fn tool(&self) -> &'static str {
        "gcc"
    }

    fn plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        let binary = workdir.join("main");
        let binary_str = binary.to_string_lossy().to_string();
        Ok(CompilePlan {
            program: tool.to_string(),
            args: vec![
                source.to_string_lossy().to_string(),
                "-O2".to_string(),
                "-o".to_string(),
                binary_str.clone(),
            ],
            output_path: Some(binary),
            runtime_program: binary_str,
            runtime_args: Vec::new(),
        })
    }
}
