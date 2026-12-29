use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::runners::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreRunHook {
    pub program: String,
    pub args: Vec<String>,
    pub blocking: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookOutcome {
    pub program: String,
    pub success: bool,
    pub exit_code: Option<i32>,
    pub output: String,
}

pub async fn run_pre_run_hooks(
    hooks: &[PreRunHook],
    cwd: &std::path::Path,
    timeout_ms: u64,
) -> AppResult<Vec<HookOutcome>> {
    let mut outcomes = Vec::new();
    for hook in hooks {
        let result = crate::process::compile(&hook.program, &hook.args, cwd, timeout_ms).await;
        match result {
            Ok(output) => {
                let success = output.exit_code == Some(0);
                outcomes.push(HookOutcome {
                    program: hook.program.clone(),
                    success,
                    exit_code: output.exit_code,
                    output: format!("{}{}", output.stdout, output.stderr),
                });
                if hook.blocking && !success {
                    return Err(AppError::Other(format!(
                        "hook {} zakończył się błędem",
                        hook.program
                    )));
                }
            }
            Err(err) => {
                if hook.blocking {
                    return Err(err);
                }
                outcomes.push(HookOutcome {
                    program: hook.program.clone(),
                    success: false,
                    exit_code: None,
                    output: err.to_string(),
                });
            }
        }
    }
    Ok(outcomes)
}

pub fn hook_languages(hooks: &[PreRunHook], _language: Language) -> usize {
    hooks.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn blocking_hook_failure_stops_execution() {
        let dir = tempfile::tempdir().expect("tempdir");
        let hooks = vec![PreRunHook {
            program: "definitely-missing-binary-xyz".to_string(),
            args: vec![],
            blocking: true,
        }];
        let result = run_pre_run_hooks(&hooks, dir.path(), 2000).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn non_blocking_hook_failure_is_recorded() {
        let dir = tempfile::tempdir().expect("tempdir");
        let hooks = vec![PreRunHook {
            program: "definitely-missing-binary-xyz".to_string(),
            args: vec![],
            blocking: false,
        }];
        let outcomes = run_pre_run_hooks(&hooks, dir.path(), 2000)
            .await
            .expect("outcomes");
        assert_eq!(outcomes.len(), 1);
        assert!(!outcomes[0].success);
    }
}
