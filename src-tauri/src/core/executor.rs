use std::path::PathBuf;
use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::process::{
    self, CommandSpec, CompileOutput, ProcessOutput, ProcessRegistry, RunRequest,
};
use crate::runners::provider::LanguageProvider;
use crate::runners::{self, CompilePlan, Language};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub run_id: String,
    pub language: String,
    pub file_name: String,
    pub compile: Option<CompileOutput>,
    pub output: Option<ProcessOutput>,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug)]
pub struct ExecutionArtifacts {
    pub temp_dir: tempfile::TempDir,
    pub source_path: PathBuf,
    pub plan: CompilePlan,
    pub language: Language,
}

pub fn prepare(
    language: Language,
    code: &str,
    file_name: Option<&str>,
    compiler_paths: &std::collections::HashMap<String, String>,
) -> AppResult<ExecutionArtifacts> {
    let tool = runners::tool_for(language, compiler_paths)?;
    let temp_dir = tempfile::tempdir().map_err(AppError::Io)?;
    let name = file_name
        .map(|n| n.to_string())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("main.{}", language.extension()));
    let source_path = temp_dir.path().join(name);
    std::fs::write(&source_path, code).map_err(AppError::Io)?;
    let runner = runners::runner_for(language);
    let provider = runners::provider::StaticProvider::new(language);
    provider.validate(&source_path)?;
    let plan = runner.plan(&source_path, &tool.to_string_lossy(), temp_dir.path())?;
    Ok(ExecutionArtifacts {
        temp_dir,
        source_path,
        plan,
        language,
    })
}

pub struct PluginArtifacts {
    pub temp_dir: tempfile::TempDir,
    pub source_path: PathBuf,
    pub plan: CompilePlan,
    pub language: crate::runners::PluginLanguage,
}

pub fn prepare_plugin(
    language: &crate::runners::PluginLanguage,
    code: &str,
    file_name: Option<&str>,
    compiler_paths: &std::collections::HashMap<String, String>,
) -> AppResult<PluginArtifacts> {
    let provider = crate::runners::provider::PluginLanguageProvider::new(language.clone());
    let tool = provider
        .detect(compiler_paths)
        .ok_or_else(|| AppError::MissingToolchain {
            language: language.display_name.clone(),
            tool: language.tool.clone(),
        })?;
    let temp_dir = tempfile::tempdir().map_err(AppError::Io)?;
    let name = file_name
        .map(|n| n.to_string())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("main.{}", language.extension));
    let source_path = temp_dir.path().join(name);
    std::fs::write(&source_path, code).map_err(AppError::Io)?;
    provider.validate(&source_path)?;
    let plan = provider.build_plan(&source_path, &tool.to_string_lossy(), temp_dir.path())?;
    Ok(PluginArtifacts {
        temp_dir,
        source_path,
        plan,
        language: language.clone(),
    })
}

pub async fn run_plugin(
    registry: Arc<ProcessRegistry>,
    request: RunRequest,
    language: &crate::runners::PluginLanguage,
    compiler_paths: &std::collections::HashMap<String, String>,
) -> AppResult<ExecutionResult> {
    let artifacts = prepare_plugin(language, &request.code, request.file_name.as_deref(), compiler_paths)?;
    let compile = if language.needs_compile {
        let output = process::compile(
            &artifacts.plan.program,
            &artifacts.plan.args,
            artifacts.temp_dir.path(),
            120_000,
        )
        .await?;
        if !output.success {
            return Ok(ExecutionResult {
                run_id: Uuid::new_v4().to_string(),
                language: language.id.clone(),
                file_name: file_name_of(&artifacts.source_path),
                compile: Some(output),
                output: None,
                success: false,
                error: Some("kompilacja nie powiodła się".to_string()),
            });
        }
        Some(output)
    } else {
        None
    };

    let mut args = artifacts.plan.runtime_args.clone();
    args.extend(request.args.clone());
    let (output, _) = process::execute(
        registry,
        CommandSpec {
            program: &artifacts.plan.runtime_program,
            args: &args,
            cwd: artifacts.temp_dir.path(),
            stdin: Some(&request.stdin),
            timeout_ms: request.timeout_ms,
            memory_limit_mb: request.memory_limit_mb,
            sandbox: request.sandbox,
            security_profile: request
                .security_profile
                .as_deref()
                .and_then(crate::security::SecurityProfile::from_id),
        },
    )
    .await?;
    let success = output.exit_code == Some(0) && !output.timed_out && !output.cancelled;
    Ok(ExecutionResult {
        run_id: Uuid::new_v4().to_string(),
        language: language.id.clone(),
        file_name: file_name_of(&artifacts.source_path),
        compile,
        output: Some(output),
        success,
        error: None,
    })
}

fn file_name_of(path: &std::path::Path) -> String {
    path.file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub async fn compile_artifacts(artifacts: &ExecutionArtifacts) -> AppResult<Option<CompileOutput>> {
    let runner = runners::runner_for(artifacts.language);
    if !runner.needs_compile() {
        return Ok(None);
    }
    let output = process::compile(
        &artifacts.plan.program,
        &artifacts.plan.args,
        artifacts.temp_dir.path(),
        120_000,
    )
    .await?;
    Ok(Some(output))
}

pub async fn run(
    registry: Arc<ProcessRegistry>,
    request: RunRequest,
    compiler_paths: &std::collections::HashMap<String, String>,
) -> AppResult<ExecutionResult> {
    let language = Language::from_id(&request.language)?;
    let artifacts = prepare(language, &request.code, request.file_name.as_deref(), compiler_paths)?;
    let compile = compile_artifacts(&artifacts).await?;

    if let Some(ref compile_output) = compile {
        if !compile_output.success {
            return Ok(ExecutionResult {
                run_id: Uuid::new_v4().to_string(),
                language: language.id().to_string(),
                file_name: artifacts
                    .source_path
                    .file_name()
                    .map(|f| f.to_string_lossy().to_string())
                    .unwrap_or_default(),
                compile: compile.clone(),
                output: None,
                success: false,
                error: Some("kompilacja nie powiodła się".to_string()),
            });
        }
    }

    let mut args = artifacts.plan.runtime_args.clone();
    args.extend(request.args.clone());

    let (output, _) = process::execute(
        registry,
        CommandSpec {
            program: &artifacts.plan.runtime_program,
            args: &args,
            cwd: artifacts.temp_dir.path(),
            stdin: Some(&request.stdin),
            timeout_ms: request.timeout_ms,
            memory_limit_mb: request.memory_limit_mb,
            sandbox: request.sandbox,
            security_profile: request
                .security_profile
                .as_deref()
                .and_then(crate::security::SecurityProfile::from_id),
        },
    )
    .await?;

    let success = output.exit_code == Some(0) && !output.timed_out && !output.cancelled;
    Ok(ExecutionResult {
        run_id: Uuid::new_v4().to_string(),
        language: language.id().to_string(),
        file_name: artifacts
            .source_path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default(),
        compile,
        output: Some(output),
        success,
        error: None,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub id: String,
    pub created_at: String,
    pub language: String,
    pub file_name: String,
    pub compile_time_ms: f64,
    pub execution_time_ms: f64,
    pub memory_mb: f64,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub fn summarize(result: &ExecutionResult) -> RunSummary {
    let output = result.output.as_ref();
    RunSummary {
        id: result.run_id.clone(),
        created_at: Utc::now().to_rfc3339(),
        language: result.language.clone(),
        file_name: result.file_name.clone(),
        compile_time_ms: result
            .compile
            .as_ref()
            .map(|c| c.duration_ms)
            .unwrap_or(0.0),
        execution_time_ms: output.map(|o| o.duration_ms).unwrap_or(0.0),
        memory_mb: output.map(|o| o.peak_memory_mb).unwrap_or(0.0),
        exit_code: output.and_then(|o| o.exit_code),
        stdout: output.map(|o| o.stdout.clone()).unwrap_or_default(),
        stderr: output.map(|o| o.stderr.clone()).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn prepare_writes_source_file_and_plan() {
        let paths = HashMap::new();
        let artifacts = prepare(Language::Python, "print(1)", Some("main.py"), &paths)
            .expect("prepare");
        assert!(artifacts.source_path.exists());
        assert!(artifacts.plan.runtime_program.to_lowercase().contains("python"));
    }

    #[test]
    fn summarize_handles_missing_output() {
        let result = ExecutionResult {
            run_id: "x".into(),
            language: "python".into(),
            file_name: "main.py".into(),
            compile: None,
            output: None,
            success: false,
            error: Some("błąd".into()),
        };
        let summary = summarize(&result);
        assert_eq!(summary.execution_time_ms, 0.0);
        assert_eq!(summary.exit_code, None);
    }
}
