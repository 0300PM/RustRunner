use std::path::Path;

use crate::core::AppResult;
use crate::runners::{CompilePlan, Language, LanguageRunner};

pub struct SwiftRunner;

impl LanguageRunner for SwiftRunner {
    fn language(&self) -> Language {
        Language::Swift
    }

    fn tool(&self) -> &'static str {
        "swiftc"
    }

    fn needs_compile(&self) -> bool {
        true
    }

    fn version_args(&self) -> Vec<&'static str> {
        vec!["--version"]
    }

    fn plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        let output = workdir.join("main_bin");
        Ok(CompilePlan {
            program: tool.to_string(),
            args: vec![
                source.to_string_lossy().to_string(),
                "-o".to_string(),
                output.to_string_lossy().to_string(),
            ],
            output_path: Some(output.clone()),
            runtime_program: output.to_string_lossy().to_string(),
            runtime_args: Vec::new(),
        })
    }
}
