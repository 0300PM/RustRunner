use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};

use crate::core::{AppError, AppResult};
use crate::monitor::{MemorySample, MemoryTracker};
use crate::security::sandbox;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRequest {
    pub language: String,
    pub code: String,
    pub file_name: Option<String>,
    pub args: Vec<String>,
    pub stdin: String,
    pub timeout_ms: u64,
    pub memory_limit_mb: u64,
    pub sandbox: bool,
    pub security_profile: Option<String>,
}

impl Default for RunRequest {
    fn default() -> Self {
        Self {
            language: "python".to_string(),
            code: String::new(),
            file_name: None,
            args: Vec::new(),
            stdin: String::new(),
            timeout_ms: 10_000,
            memory_limit_mb: 512,
            sandbox: true,
            security_profile: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub cancelled: bool,
    pub duration_ms: f64,
    pub peak_memory_mb: f64,
    pub avg_cpu_percent: f64,
    pub sandbox_applied: bool,
    pub sandbox_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: f64,
    pub exit_code: Option<i32>,
}

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

struct RunningProcess {
    child: Mutex<Child>,
    cancelled: AtomicBool,
}

impl RunningProcess {
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Ok(mut child) = self.child.lock() {
            let _ = child.start_kill();
        }
    }
}

#[derive(Default)]
pub struct ProcessRegistry {
    running: Mutex<HashMap<u64, Arc<RunningProcess>>>,
}

impl ProcessRegistry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn next_id(&self) -> u64 {
        RUN_COUNTER.fetch_add(1, Ordering::SeqCst)
    }

    fn register(&self, id: u64, child: Child) -> Arc<RunningProcess> {
        let process = Arc::new(RunningProcess {
            child: Mutex::new(child),
            cancelled: AtomicBool::new(false),
        });
        if let Ok(mut map) = self.running.lock() {
            map.insert(id, process.clone());
        }
        process
    }

    fn unregister(&self, id: u64) {
        if let Ok(mut map) = self.running.lock() {
            map.remove(&id);
        }
    }

    pub fn cancel(&self, id: u64) -> bool {
        let process = self
            .running
            .lock()
            .ok()
            .and_then(|map| map.get(&id).cloned());
        match process {
            Some(p) => {
                p.cancel();
                true
            }
            None => false,
        }
    }

    pub fn cancel_all(&self) {
        if let Ok(mut map) = self.running.lock() {
            for (_, process) in map.drain() {
                process.cancel();
            }
        }
    }

    pub fn active_count(&self) -> usize {
        self.running.lock().map(|m| m.len()).unwrap_or(0)
    }

    pub fn last_active_id(&self) -> Option<u64> {
        self.running.lock().ok()?.keys().max().copied()
    }

    pub fn active_pid(&self) -> Option<u32> {
        let map = self.running.lock().ok()?;
        for process in map.values() {
            if let Ok(child) = process.child.lock() {
                if let Some(pid) = child.id() {
                    return Some(pid);
                }
            }
        }
        None
    }
}

pub struct CommandSpec<'a> {
    pub program: &'a str,
    pub args: &'a [String],
    pub cwd: &'a Path,
    pub stdin: Option<&'a str>,
    pub timeout_ms: u64,
    pub memory_limit_mb: u64,
    pub sandbox: bool,
    pub security_profile: Option<crate::security::SecurityProfile>,
}

pub async fn execute(
    registry: Arc<ProcessRegistry>,
    spec: CommandSpec<'_>,
) -> AppResult<(ProcessOutput, u64)> {
    let run_id = registry.next_id();
    let mut command = Command::new(spec.program);
    command
        .args(spec.args)
        .current_dir(spec.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let applied = if !spec.sandbox {
        sandbox::SandboxResult {
            applied: false,
            note: "Sandbox wyłączony w ustawieniach".to_string(),
        }
    } else if let Some(profile) = spec.security_profile {
        sandbox::apply_profile(&mut command, profile, spec.memory_limit_mb)
    } else {
        sandbox::apply(&mut command, spec.memory_limit_mb)
    };

    let started = std::time::Instant::now();
    let mut child = command
        .spawn()
        .map_err(|e| AppError::Other(format!("nie udało się uruchomić procesu: {e}")))?;

    let pid = child.id();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdin_pipe = child.stdin.take();

    let tracker = MemoryTracker::new(pid, spec.memory_limit_mb);
    let process = registry.register(run_id, child);

    if let Some(mut stdin) = stdin_pipe {
        let data = spec.stdin.unwrap_or("").to_string();
        tokio::spawn(async move {
            let _ = stdin.write_all(data.as_bytes()).await;
            let _ = stdin.shutdown().await;
        });
    }

    let stdout_task = tokio::spawn(read_all(stdout_pipe));
    let stderr_task = tokio::spawn(read_all(stderr_pipe));

    let mut timed_out = false;
    let mut exit_code: Option<i32> = None;
    let mut peak_mb = 0.0_f64;
    let mut cpu_samples: Vec<f64> = Vec::new();

    let timeout = Duration::from_millis(spec.timeout_ms.max(100));
    let poll_result = tokio::time::timeout(timeout, async {
        loop {
            let status = {
                let mut guard = process
                    .child
                    .lock()
                    .map_err(|_| AppError::Other("nie udało się zablokować procesu".into()))?;
                guard.try_wait().map_err(AppError::Io)?
            };
            let sample = tracker.sample();
            peak_mb = peak_mb.max(sample.memory_mb);
            if let Some(cpu) = sample.cpu_percent {
                cpu_samples.push(cpu);
            }
            if tracker.over_limit() {
                process.cancel();
            }
            if let Some(status) = status {
                return Ok::<Option<i32>, AppError>(status.code());
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;

    match poll_result {
        Ok(Ok(code)) => exit_code = code,
        Ok(Err(e)) => {
            registry.unregister(run_id);
            return Err(e);
        }
        Err(_) => {
            timed_out = true;
            process.cancel();
        }
    }

    let cancelled = process.cancelled.load(Ordering::SeqCst) && !timed_out;
    let stdout = stdout_task.await.unwrap_or_default();
    let stderr = stderr_task.await.unwrap_or_default();
    registry.unregister(run_id);

    if !timed_out && !cancelled && exit_code.is_none() && tracker.over_limit() {
        return Err(AppError::MemoryLimit);
    }

    let duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    let avg_cpu = if cpu_samples.is_empty() {
        0.0
    } else {
        cpu_samples.iter().sum::<f64>() / cpu_samples.len() as f64
    };

    Ok((
        ProcessOutput {
            stdout,
            stderr,
            exit_code,
            timed_out,
            cancelled,
            duration_ms,
            peak_memory_mb: peak_mb,
            avg_cpu_percent: avg_cpu,
            sandbox_applied: applied.applied,
            sandbox_note: applied.note,
        },
        run_id,
    ))
}

async fn read_all<R: tokio::io::AsyncRead + Unpin>(pipe: Option<R>) -> String {
    let mut buf = Vec::new();
    if let Some(mut out) = pipe {
        let _ = out.read_to_end(&mut buf).await;
    }
    String::from_utf8_lossy(&buf).to_string()
}

pub async fn compile(
    program: &str,
    args: &[String],
    cwd: &Path,
    timeout_ms: u64,
) -> AppResult<CompileOutput> {
    let started = std::time::Instant::now();
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let child = command
        .spawn()
        .map_err(|e| AppError::Other(format!("nie udało się uruchomić kompilatora: {e}")))?;

    let output = tokio::time::timeout(
        Duration::from_millis(timeout_ms.max(1000)),
        child.wait_with_output(),
    )
    .await
    .map_err(|_| AppError::Timeout(timeout_ms))?
    .map_err(AppError::Io)?;

    Ok(CompileOutput {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        duration_ms: started.elapsed().as_secs_f64() * 1000.0,
        exit_code: output.status.code(),
    })
}

pub fn sample_memory(pid: Option<u32>, limit_mb: u64) -> MemorySample {
    MemoryTracker::new(pid, limit_mb).sample()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn registry_allocates_unique_ids() {
        let registry = ProcessRegistry::new();
        let a = registry.next_id();
        let b = registry.next_id();
        assert_ne!(a, b);
    }
}
