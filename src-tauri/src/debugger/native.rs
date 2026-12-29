use std::path::{Path, PathBuf};

use serde_json::json;

use crate::core::error::{AppError, AppResult};
use crate::debugger::dap::{AdapterCommand, DapClient};
use crate::debugger::session::{
    Breakpoint, DebugSession, DebugSnapshot, StackFrame, Variable,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeKind {
    Native,
    Go,
}

pub struct NativeSession {
    client: DapClient,
    kind: NativeKind,
    breakpoints: Vec<Breakpoint>,
    output: Vec<String>,
    finished: bool,
}

impl NativeSession {
    pub async fn start(
        adapter: &AdapterCommand,
        kind: NativeKind,
        program: &Path,
        args: &[String],
        source: &Path,
        stop_on_entry: bool,
    ) -> AppResult<Self> {
        let mut client = DapClient::spawn_command(adapter).await?;

        let init = client
            .send(
                "initialize",
                json!({
                    "clientID": "rustrunner",
                    "adapterID": match kind {
                        NativeKind::Native => "lldb",
                        NativeKind::Go => "go",
                    },
                    "linesStartAt1": true,
                    "columnsStartAt1": true,
                    "pathFormat": "path",
                    "supportsConfigurationDoneRequest": true,
                }),
            )
            .await?;
        client.wait_for_response(init).await?;

        let launch = match kind {
            NativeKind::Native => json!({
                "name": "RustRunner",
                "type": "lldb",
                "request": "launch",
                "program": program.to_string_lossy().to_string(),
                "args": args,
                "stopOnEntry": stop_on_entry,
                "cwd": source.parent().map(|p| p.to_string_lossy().to_string()),
            }),
            NativeKind::Go => json!({
                "name": "RustRunner",
                "type": "go",
                "request": "launch",
                "mode": "debug",
                "program": source.to_string_lossy().to_string(),
                "args": args,
                "stopOnEntry": stop_on_entry,
            }),
        };
        client.send("launch", launch).await?;

        let _ = client.wait_for_event("initialized", 20_000).await;

        Ok(Self {
            client,
            kind,
            breakpoints: Vec::new(),
            output: Vec::new(),
            finished: false,
        })
    }

    pub fn kind(&self) -> NativeKind {
        self.kind
    }

    pub async fn set_breakpoints(&mut self, source: &Path, lines: &[u32]) -> AppResult<Vec<Breakpoint>> {
        let payload: Vec<serde_json::Value> = lines.iter().map(|l| json!({ "line": l })).collect();
        let seq = self
            .client
            .send(
                "setBreakpoints",
                json!({
                    "source": { "path": source.to_string_lossy().to_string() },
                    "breakpoints": payload,
                }),
            )
            .await?;
        let response = self.client.wait_for_response(seq).await?;
        let mut verified = Vec::new();
        if let Some(items) = response["body"]["breakpoints"].as_array() {
            for item in items {
                verified.push(Breakpoint {
                    line: item["line"].as_u64().unwrap_or(0) as u32,
                    verified: item["verified"].as_bool().unwrap_or(false),
                });
            }
        }
        self.breakpoints = verified.clone();
        Ok(verified)
    }

    pub async fn configuration_done(&mut self) -> AppResult<()> {
        self.client.send("configurationDone", json!({})).await?;
        Ok(())
    }

    pub async fn wait_stopped(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let event = self.client.wait_for_event("stopped", timeout_ms).await?;
        let reason = event["body"]["reason"].as_str().unwrap_or("unknown").to_string();
        self.snapshot(Some(reason)).await
    }

    pub async fn snapshot(&mut self, reason: Option<String>) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        let frames = self.stack_frames(thread_id).await?;
        let variables = match frames.first() {
            Some(frame) => self.variables(frame.id).await?,
            None => Vec::new(),
        };
        Ok(DebugSnapshot {
            stopped: true,
            reason: reason.unwrap_or_else(|| "stopped".to_string()),
            frames,
            variables,
            output: self.output.clone(),
            breakpoints: self.breakpoints.clone(),
            finished: self.finished,
        })
    }

    async fn thread_id(&mut self) -> AppResult<u64> {
        let seq = self.client.send("threads", json!({})).await?;
        let response = self.client.wait_for_response(seq).await?;
        response["body"]["threads"]
            .as_array()
            .and_then(|t| t.first())
            .and_then(|t| t["id"].as_u64())
            .ok_or_else(|| AppError::Other("brak wątku w debugowanym procesie".into()))
    }

    async fn stack_frames(&mut self, thread_id: u64) -> AppResult<Vec<StackFrame>> {
        let seq = self
            .client
            .send("stackTrace", json!({ "threadId": thread_id }))
            .await?;
        let response = self.client.wait_for_response(seq).await?;
        let mut frames = Vec::new();
        if let Some(items) = response["body"]["stackFrames"].as_array() {
            for item in items {
                frames.push(StackFrame {
                    id: item["id"].as_u64().unwrap_or(0),
                    name: item["name"].as_str().unwrap_or("?").to_string(),
                    line: item["line"].as_u64().unwrap_or(0) as u32,
                    column: item["column"].as_u64().unwrap_or(0) as u32,
                    source: item["source"]["path"].as_str().map(|s| s.to_string()),
                });
            }
        }
        Ok(frames)
    }

    async fn variables(&mut self, frame_id: u64) -> AppResult<Vec<Variable>> {
        let seq = self.client.send("scopes", json!({ "frameId": frame_id })).await?;
        let response = self.client.wait_for_response(seq).await?;
        let Some(scopes) = response["body"]["scopes"].as_array() else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for scope in scopes {
            let Some(reference) = scope["variablesReference"].as_u64() else {
                continue;
            };
            if reference == 0 {
                continue;
            }
            let seq = self
                .client
                .send("variables", json!({ "variablesReference": reference }))
                .await?;
            let response = self.client.wait_for_response(seq).await?;
            if let Some(items) = response["body"]["variables"].as_array() {
                for item in items {
                    out.push(Variable {
                        name: item["name"].as_str().unwrap_or("?").to_string(),
                        value: item["value"].as_str().unwrap_or("").to_string(),
                        kind: item["type"].as_str().unwrap_or("").to_string(),
                    });
                }
            }
        }
        Ok(out)
    }

    pub async fn step_over(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client.send("next", json!({ "threadId": thread_id })).await?;
        self.wait_stopped(timeout_ms).await
    }

    pub async fn step_into(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client.send("stepIn", json!({ "threadId": thread_id })).await?;
        self.wait_stopped(timeout_ms).await
    }

    pub async fn step_out(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client.send("stepOut", json!({ "threadId": thread_id })).await?;
        self.wait_stopped(timeout_ms).await
    }

    pub async fn resume(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client.send("continue", json!({ "threadId": thread_id })).await?;
        match self.client.wait_for_event("terminated", timeout_ms).await {
            Ok(_) => {
                self.finished = true;
                Ok(DebugSnapshot {
                    stopped: false,
                    reason: "terminated".to_string(),
                    frames: Vec::new(),
                    variables: Vec::new(),
                    output: self.output.clone(),
                    breakpoints: self.breakpoints.clone(),
                    finished: true,
                })
            }
            Err(err) => Err(err),
        }
    }

    pub async fn stop(&mut self) {
        let _ = self
            .client
            .send("disconnect", json!({ "terminateDebuggee": true }))
            .await;
        self.client.terminate().await;
    }
}

pub enum AnySession {
    Python(DebugSession),
    Native(NativeSession),
}

impl AnySession {
    pub async fn step_over(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        match self {
            AnySession::Python(s) => s.step_over(timeout_ms).await,
            AnySession::Native(s) => s.step_over(timeout_ms).await,
        }
    }

    pub async fn step_into(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        match self {
            AnySession::Python(s) => s.step_into(timeout_ms).await,
            AnySession::Native(s) => s.step_into(timeout_ms).await,
        }
    }

    pub async fn step_out(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        match self {
            AnySession::Python(s) => s.step_out(timeout_ms).await,
            AnySession::Native(s) => s.step_out(timeout_ms).await,
        }
    }

    pub async fn resume(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        match self {
            AnySession::Python(s) => s.resume(timeout_ms).await,
            AnySession::Native(s) => s.resume(timeout_ms).await,
        }
    }

    pub async fn stop(&mut self) {
        match self {
            AnySession::Python(s) => s.stop().await,
            AnySession::Native(s) => s.stop().await,
        }
    }
}

pub fn executable_name(workdir: &Path, stem: &str) -> PathBuf {
    if cfg!(windows) {
        workdir.join(format!("{stem}.exe"))
    } else {
        workdir.join(stem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_name_uses_platform_suffix() {
        let path = executable_name(Path::new("."), "main");
        if cfg!(windows) {
            assert_eq!(path.file_name().and_then(|f| f.to_str()), Some("main.exe"));
        } else {
            assert_eq!(path.file_name().and_then(|f| f.to_str()), Some("main"));
        }
    }
}
