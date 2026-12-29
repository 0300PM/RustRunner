use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::core::error::{AppError, AppResult};
use crate::debugger::dap::DapClient;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Breakpoint {
    pub line: u32,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackFrame {
    pub id: u64,
    pub name: String,
    pub line: u32,
    pub column: u32,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugSnapshot {
    pub stopped: bool,
    pub reason: String,
    pub frames: Vec<StackFrame>,
    pub variables: Vec<Variable>,
    pub output: Vec<String>,
    pub breakpoints: Vec<Breakpoint>,
    pub finished: bool,
}

pub struct DebugSession {
    client: DapClient,
    output: Vec<String>,
    breakpoints: Vec<Breakpoint>,
    finished: bool,
}

impl DebugSession {
    pub async fn start(program: &str, script: &Path) -> AppResult<Self> {
        let args = vec![
            "-m".to_string(),
            "debugpy.adapter".to_string(),
        ];
        let mut client = DapClient::spawn(program, &args).await?;

        let init = client
            .send(
                "initialize",
                json!({
                    "clientID": "rustrunner",
                    "adapterID": "debugpy",
                    "linesStartAt1": true,
                    "columnsStartAt1": true,
                    "pathFormat": "path",
                }),
            )
            .await?;
        client.wait_for_response(init).await?;

        client
            .send(
                "launch",
                json!({
                    "name": "RustRunner",
                    "type": "python",
                    "request": "launch",
                    "program": script.to_string_lossy().to_string(),
                    "console": "internalConsole",
                    "justMyCode": true,
                }),
            )
            .await?;

        let _ = client
            .wait_for_event("initialized", 20_000)
            .await;

        Ok(Self {
            client,
            output: Vec::new(),
            breakpoints: Vec::new(),
            finished: false,
        })
    }

    pub async fn set_breakpoints(&mut self, script: &Path, lines: &[u32]) -> AppResult<Vec<Breakpoint>> {
        let payload_lines: Vec<Value> = lines.iter().map(|l| json!({ "line": l })).collect();
        let seq = self
            .client
            .send(
                "setBreakpoints",
                json!({
                    "source": { "path": script.to_string_lossy().to_string() },
                    "breakpoints": payload_lines,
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
        let reason = event["body"]["reason"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();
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
        let seq = self
            .client
            .send("scopes", json!({ "frameId": frame_id }))
            .await?;
        let response = self.client.wait_for_response(seq).await?;
        let Some(scopes) = response["body"]["scopes"].as_array() else {
            return Ok(Vec::new());
        };
        let mut variables = Vec::new();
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
                    variables.push(Variable {
                        name: item["name"].as_str().unwrap_or("?").to_string(),
                        value: item["value"].as_str().unwrap_or("").to_string(),
                        kind: item["type"].as_str().unwrap_or("").to_string(),
                    });
                }
            }
        }
        Ok(variables)
    }

    pub async fn step_over(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client
            .send("next", json!({ "threadId": thread_id }))
            .await?;
        self.wait_stopped(timeout_ms).await
    }

    pub async fn step_into(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client
            .send("stepIn", json!({ "threadId": thread_id }))
            .await?;
        self.wait_stopped(timeout_ms).await
    }

    pub async fn step_out(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client
            .send("stepOut", json!({ "threadId": thread_id }))
            .await?;
        self.wait_stopped(timeout_ms).await
    }

    pub async fn resume(&mut self, timeout_ms: u64) -> AppResult<DebugSnapshot> {
        let thread_id = self.thread_id().await?;
        self.client
            .send("continue", json!({ "threadId": thread_id }))
            .await?;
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
        let _ = self.client.send("disconnect", json!({ "terminateDebuggee": true })).await;
        self.client.terminate().await;
    }
}

pub type SharedSession = Arc<Mutex<Option<DebugSession>>>;

pub fn new_shared_session() -> SharedSession {
    Arc::new(Mutex::new(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_serializes() {
        let bp = Breakpoint {
            line: 7,
            verified: true,
        };
        let text = serde_json::to_string(&bp).expect("json");
        assert!(text.contains("\"line\":7"));
    }

    #[test]
    fn snapshot_defaults_are_reported() {
        let snapshot = DebugSnapshot {
            stopped: false,
            reason: "terminated".into(),
            frames: Vec::new(),
            variables: Vec::new(),
            output: Vec::new(),
            breakpoints: Vec::new(),
            finished: true,
        };
        assert!(snapshot.finished);
    }
}
