use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

pub mod schedule;

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStep {
    pub name: String,
    pub program: String,
    pub args: Vec<String>,
    pub continue_on_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pipeline {
    pub name: String,
    pub steps: Vec<PipelineStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepOutcome {
    pub name: String,
    pub success: bool,
    pub exit_code: Option<i32>,
    pub output: String,
    pub duration_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineOutcome {
    pub name: String,
    pub success: bool,
    pub steps: Vec<StepOutcome>,
}

pub async fn run_pipeline(
    pipeline: &Pipeline,
    cwd: &Path,
    timeout_ms: u64,
) -> AppResult<PipelineOutcome> {
    if pipeline.steps.is_empty() {
        return Err(AppError::Other("pipeline bez kroków".into()));
    }
    let mut outcomes = Vec::new();
    let mut success = true;
    for step in &pipeline.steps {
        let result = crate::process::compile(&step.program, &step.args, cwd, timeout_ms).await;
        match result {
            Ok(output) => {
                let step_ok = output.exit_code == Some(0);
                outcomes.push(StepOutcome {
                    name: step.name.clone(),
                    success: step_ok,
                    exit_code: output.exit_code,
                    output: format!("{}{}", output.stdout, output.stderr),
                    duration_ms: output.duration_ms,
                });
                if !step_ok {
                    success = false;
                    if !step.continue_on_error {
                        break;
                    }
                }
            }
            Err(err) => {
                success = false;
                outcomes.push(StepOutcome {
                    name: step.name.clone(),
                    success: false,
                    exit_code: None,
                    output: err.to_string(),
                    duration_ms: 0.0,
                });
                if !step.continue_on_error {
                    break;
                }
            }
        }
    }
    Ok(PipelineOutcome {
        name: pipeline.name.clone(),
        success,
        steps: outcomes,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchState {
    pub path: String,
    pub last_modified: Option<u64>,
}

pub fn snapshot(root: &Path) -> AppResult<WatchState> {
    if !root.exists() {
        return Err(AppError::Other(format!(
            "katalog nie istnieje: {}",
            root.display()
        )));
    }
    let mut latest: Option<SystemTime> = None;
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 4 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push((path, depth + 1));
            } else if let Ok(meta) = entry.metadata() {
                if let Ok(modified) = meta.modified() {
                    latest = Some(match latest {
                        Some(current) if current > modified => current,
                        _ => modified,
                    });
                }
            }
        }
    }
    let last_modified = latest
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    Ok(WatchState {
        path: root.to_string_lossy().to_string(),
        last_modified,
    })
}

pub fn changed(previous: &WatchState, current: &WatchState) -> bool {
    previous.last_modified != current.last_modified
}

pub fn pipeline_file(root: &Path) -> PathBuf {
    root.join("rustrunner.pipeline.json")
}

pub fn load_pipeline(root: &Path) -> AppResult<Option<Pipeline>> {
    let path = pipeline_file(root);
    if !path.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)?;
    let pipeline: Pipeline = serde_json::from_str(&text).map_err(AppError::Serde)?;
    Ok(Some(pipeline))
}

pub fn save_pipeline(root: &Path, pipeline: &Pipeline) -> AppResult<PathBuf> {
    let path = pipeline_file(root);
    let text = serde_json::to_string_pretty(pipeline).map_err(AppError::Serde)?;
    std::fs::write(&path, text)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(name: &str, program: &str, args: &[&str], cont: bool) -> PipelineStep {
        PipelineStep {
            name: name.to_string(),
            program: program.to_string(),
            args: args.iter().map(|s| s.to_string()).collect(),
            continue_on_error: cont,
        }
    }

    #[tokio::test]
    async fn stops_on_first_failure() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pipeline = Pipeline {
            name: "test".to_string(),
            steps: vec![
                step("bad", "definitely-missing-binary-xyz", &[], false),
                step("never", "echo", &["never"], false),
            ],
        };
        let outcome = run_pipeline(&pipeline, dir.path(), 2000).await.expect("outcome");
        assert!(!outcome.success);
        assert_eq!(outcome.steps.len(), 1);
    }

    #[tokio::test]
    async fn continues_when_flagged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pipeline = Pipeline {
            name: "test".to_string(),
            steps: vec![
                step("bad", "definitely-missing-binary-xyz", &[], true),
                step("after", "definitely-missing-too", &[], true),
            ],
        };
        let outcome = run_pipeline(&pipeline, dir.path(), 2000).await.expect("outcome");
        assert_eq!(outcome.steps.len(), 2);
        assert!(!outcome.success);
    }

    #[test]
    fn empty_pipeline_is_rejected() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pipeline = Pipeline {
            name: "empty".to_string(),
            steps: Vec::new(),
        };
        let result = tokio::runtime::Runtime::new()
            .expect("rt")
            .block_on(run_pipeline(&pipeline, dir.path(), 1000));
        assert!(result.is_err());
    }

    #[test]
    fn snapshot_detects_missing_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(snapshot(&dir.path().join("nie-ma")).is_err());
    }

    #[test]
    fn saves_and_loads_pipeline() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pipeline = Pipeline {
            name: "build".to_string(),
            steps: vec![step("echo", "echo", &["ok"], true)],
        };
        save_pipeline(dir.path(), &pipeline).expect("save");
        let loaded = load_pipeline(dir.path()).expect("load").expect("some");
        assert_eq!(loaded.name, "build");
        assert_eq!(loaded.steps.len(), 1);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchRun {
    pub root: String,
    pub changed: bool,
    pub ran: bool,
    pub outcome: Option<PipelineOutcome>,
    pub state: WatchState,
}

pub fn watch_interval_ms() -> u64 {
    1_000
}

pub async fn watch_once(
    root: &Path,
    previous: &WatchState,
    pipeline: &Pipeline,
    timeout_ms: u64,
) -> AppResult<WatchRun> {
    let current = snapshot(root)?;
    if !changed(previous, &current) {
        return Ok(WatchRun {
            root: root.to_string_lossy().to_string(),
            changed: false,
            ran: false,
            outcome: None,
            state: current,
        });
    }
    let outcome = run_pipeline(pipeline, root, timeout_ms).await?;
    Ok(WatchRun {
        root: root.to_string_lossy().to_string(),
        changed: true,
        ran: true,
        outcome: Some(outcome),
        state: current,
    })
}

#[cfg(test)]
mod watch_tests {
    use super::*;

    #[test]
    fn snapshot_detects_new_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.txt"), "one").expect("write");
        let first = snapshot(dir.path()).expect("snapshot");
        std::thread::sleep(std::time::Duration::from_millis(1100));
        std::fs::write(dir.path().join("b.txt"), "two").expect("write");
        let second = snapshot(dir.path()).expect("snapshot");
        assert!(changed(&first, &second));
    }

    #[tokio::test]
    async fn watch_once_skips_when_nothing_changed() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.txt"), "one").expect("write");
        let state = snapshot(dir.path()).expect("snapshot");
        let pipeline = Pipeline {
            name: "demo".into(),
            steps: vec![PipelineStep {
                name: "echo".into(),
                program: "cmd".into(),
                args: vec!["/C".into(), "echo".into(), "ok".into()],
                continue_on_error: false,
            }],
        };
        let run = watch_once(dir.path(), &state, &pipeline, 5_000)
            .await
            .expect("watch");
        assert!(!run.changed);
        assert!(!run.ran);
        assert!(run.outcome.is_none());
    }
}
