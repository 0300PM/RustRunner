use std::path::Path;

use crate::analyzer::{AnalysisReport, Finding, ToolRun, analyze_source, count_lines, summarize};
use crate::core::error::AppResult;
use crate::runners::Language;

pub async fn run_tool(
    name: &str,
    program: &str,
    args: &[&str],
    cwd: &Path,
    timeout_ms: u64,
) -> ToolRun {
    let mut all_args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    if !all_args.is_empty() {
        all_args.push(".".to_string());
    }
    let result = crate::process::compile(program, &all_args, cwd, timeout_ms).await;
    match result {
        Ok(output) => ToolRun {
            name: name.to_string(),
            available: true,
            output: format!("{}{}", output.stdout, output.stderr),
            exit_code: output.exit_code,
        },
        Err(_) => ToolRun {
            name: name.to_string(),
            available: false,
            output: String::new(),
            exit_code: None,
        },
    }
}

pub async fn analyze(
    language: Language,
    code: &str,
    source_path: &Path,
    timeout_ms: u64,
) -> AppResult<AnalysisReport> {
    let findings: Vec<Finding> = analyze_source(language, code);
    let lines = count_lines(code);
    let mut tools = Vec::new();

    if let Some((program, args)) = crate::analyzer::tool_for_language(language) {
        let cwd = source_path.parent().unwrap_or(Path::new("."));
        let run = run_tool("narzędzie zewnętrzne", program, &args, cwd, timeout_ms).await;
        tools.push(run);
    }

    Ok(AnalysisReport {
        language: language.id().to_string(),
        lines,
        summary: summarize(&findings, lines),
        findings,
        tools,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn unavailable_tool_is_reported() {
        let dir = tempfile::tempdir().expect("tempdir");
        let run = run_tool(
            "test",
            "definitely-not-a-real-tool-xyz",
            &["--version"],
            dir.path(),
            1000,
        )
        .await;
        assert!(!run.available);
        assert!(run.output.is_empty());
    }
}
