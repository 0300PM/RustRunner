use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::core::error::AppResult;
use crate::core::executor;
use crate::process::{CommandSpec, ProcessRegistry};
use crate::runners::Language;
use crate::testlab::{TestCase, TestResult, TestSuiteResult, evaluate, summarize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestLabRequest {
    pub language: String,
    pub code: String,
    pub file_name: Option<String>,
    pub cases: Vec<TestCase>,
    pub timeout_ms: u64,
    pub memory_limit_mb: u64,
    pub sandbox: bool,
    pub security_profile: Option<String>,
}

pub async fn run_suite(
    registry: Arc<ProcessRegistry>,
    request: TestLabRequest,
    compiler_paths: &std::collections::HashMap<String, String>,
) -> AppResult<TestSuiteResult> {
    let language = Language::from_id(&request.language)?;
    let artifacts = executor::prepare(
        language,
        &request.code,
        request.file_name.as_deref(),
        compiler_paths,
    )?;
    let compile = executor::compile_artifacts(&artifacts).await?;
    if let Some(ref output) = compile {
        if !output.success {
            let message = if output.stderr.trim().is_empty() {
                "kompilacja nie powiodła się".to_string()
            } else {
                output.stderr.clone()
            };
            let results = request
                .cases
                .iter()
                .map(|case| evaluate(&case.name, &case.expected_output, "", None, false, 0.0))
                .map(|mut r| {
                    r.message = message.clone();
                    r
                })
                .collect();
            return Ok(summarize(results));
        }
    }

    let profile = request
        .security_profile
        .as_deref()
        .and_then(crate::security::SecurityProfile::from_id);
    let mut results: Vec<TestResult> = Vec::with_capacity(request.cases.len());

    for case in &request.cases {
        let mut args = artifacts.plan.runtime_args.clone();
        args.extend(case.args.clone());
        let (output, _) = crate::process::execute(
            registry.clone(),
            CommandSpec {
                program: &artifacts.plan.runtime_program,
                args: &args,
                cwd: artifacts.temp_dir.path(),
                stdin: Some(&case.input),
                timeout_ms: case.timeout_ms.unwrap_or(request.timeout_ms),
                memory_limit_mb: case.memory_limit_mb.unwrap_or(request.memory_limit_mb),
                sandbox: request.sandbox,
                security_profile: profile,
            },
        )
        .await?;
        results.push(evaluate(
            &case.name,
            &case.expected_output,
            &output.stdout,
            output.exit_code,
            output.timed_out,
            output.duration_ms,
        ));
    }

    Ok(summarize(results))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn failing_compile_marks_all_cases_failed() {
        let paths = std::collections::HashMap::new();
        let request = TestLabRequest {
            language: "python".to_string(),
            code: "def broken(:\n".to_string(),
            file_name: Some("main.py".to_string()),
            cases: vec![TestCase {
                name: "t1".to_string(),
                input: String::new(),
                expected_output: "ok".to_string(),
                timeout_ms: None,
                memory_limit_mb: None,
                args: Vec::new(),
            }],
            timeout_ms: 5000,
            memory_limit_mb: 256,
            sandbox: false,
            security_profile: None,
        };
        let registry = ProcessRegistry::new();
        let suite = run_suite(registry, request, &paths).await.expect("suite");
        assert_eq!(suite.total, 1);
        assert_eq!(suite.failed, 1);
    }
}
