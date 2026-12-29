use std::process::Stdio;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use crate::core::error::{AppError, AppResult};

pub struct DapClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    seq: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterCommand {
    pub program: String,
    pub args: Vec<String>,
}

impl AdapterCommand {
    pub fn new(program: impl Into<String>, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }

    pub fn label(&self) -> String {
        if self.args.is_empty() {
            self.program.clone()
        } else {
            format!("{} {}", self.program, self.args.join(" "))
        }
    }
}

impl DapClient {
    pub async fn spawn_command(command: &AdapterCommand) -> AppResult<Self> {
        Self::spawn(&command.program, &command.args).await
    }

    pub async fn spawn(program: &str, args: &[String]) -> AppResult<Self> {
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command
            .spawn()
            .map_err(|e| AppError::Other(format!("nie udało się uruchomić debugera: {e}")))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::Other("brak stdin debugera".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::Other("brak stdout debugera".into()))?;
        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            seq: 0,
        })
    }

    pub async fn send(&mut self, command: &str, arguments: Value) -> AppResult<i64> {
        self.seq += 1;
        let seq = self.seq;
        let payload = json!({
            "seq": seq,
            "type": "request",
            "command": command,
            "arguments": arguments,
        });
        let body = serde_json::to_vec(&payload).map_err(AppError::Serde)?;
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        self.stdin
            .write_all(header.as_bytes())
            .await
            .map_err(|e| AppError::Other(e.to_string()))?;
        self.stdin
            .write_all(&body)
            .await
            .map_err(|e| AppError::Other(e.to_string()))?;
        self.stdin
            .flush()
            .await
            .map_err(|e| AppError::Other(e.to_string()))?;
        Ok(seq)
    }

    pub async fn read_message(&mut self) -> AppResult<Value> {
        let mut content_length: Option<usize> = None;
        loop {
            let mut line = String::new();
            let read = self
                .stdout
                .read_line(&mut line)
                .await
                .map_err(|e| AppError::Other(e.to_string()))?;
            if read == 0 {
                return Err(AppError::Other("debuger zakończył połączenie".into()));
            }
            let trimmed = line.trim();
            if trimmed.is_empty() {
                break;
            }
            if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
                content_length = rest.trim().parse::<usize>().ok();
            }
        }
        let length = content_length
            .ok_or_else(|| AppError::Other("brak nagłówka Content-Length".into()))?;
        let mut buffer = vec![0u8; length];
        self.stdout
            .read_exact(&mut buffer)
            .await
            .map_err(|e| AppError::Other(e.to_string()))?;
        serde_json::from_slice(&buffer).map_err(AppError::Serde)
    }

    pub async fn wait_for_response(&mut self, request_seq: i64) -> AppResult<Value> {
        loop {
            let message = self.read_message().await?;
            if message.get("type").and_then(|t| t.as_str()) == Some("response")
                && message.get("request_seq").and_then(|s| s.as_i64()) == Some(request_seq)
            {
                return Ok(message);
            }
        }
    }

    pub async fn wait_for_event(&mut self, event: &str, timeout_ms: u64) -> AppResult<Value> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
        loop {
            if std::time::Instant::now() > deadline {
                return Err(AppError::Timeout(timeout_ms));
            }
            let message = match tokio::time::timeout(
                std::time::Duration::from_millis(500),
                self.read_message(),
            )
            .await
            {
                Ok(result) => result?,
                Err(_) => continue,
            };
            if message.get("type").and_then(|t| t.as_str()) == Some("event")
                && message.get("event").and_then(|e| e.as_str()) == Some(event)
            {
                return Ok(message);
            }
        }
    }

    pub async fn terminate(&mut self) {
        let _ = self.child.kill().await;
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.id()
    }
}

pub fn encode_message(payload: &Value) -> AppResult<Vec<u8>> {
    let body = serde_json::to_vec(payload).map_err(AppError::Serde)?;
    let mut out = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    out.extend_from_slice(&body);
    Ok(out)
}

pub fn decode_messages(buffer: &[u8]) -> AppResult<(Vec<Value>, usize)> {
    let mut messages = Vec::new();
    let mut offset = 0usize;
    loop {
        let rest = &buffer[offset..];
        let Some(header_end) = find_subslice(rest, b"\r\n\r\n") else {
            break;
        };
        let header = String::from_utf8_lossy(&rest[..header_end]).to_string();
        let length = header
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length:"))
            .and_then(|v| v.trim().parse::<usize>().ok());
        let Some(length) = length else {
            return Err(AppError::Other("brak Content-Length".into()));
        };
        let body_start = offset + header_end + 4;
        if buffer.len() < body_start + length {
            break;
        }
        let value: Value = serde_json::from_slice(&buffer[body_start..body_start + length])
            .map_err(AppError::Serde)?;
        messages.push(value);
        offset = body_start + length;
    }
    Ok((messages, offset))
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_roundtrip() {
        let payload = json!({"seq": 1, "type": "request", "command": "initialize"});
        let bytes = encode_message(&payload).expect("encode");
        let (messages, consumed) = decode_messages(&bytes).expect("decode");
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["command"], "initialize");
        assert_eq!(consumed, bytes.len());
    }

    #[test]
    fn decodes_two_messages_in_one_buffer() {
        let a = encode_message(&json!({"seq": 1})).expect("encode");
        let b = encode_message(&json!({"seq": 2})).expect("encode");
        let mut buffer = a.clone();
        buffer.extend_from_slice(&b);
        let (messages, consumed) = decode_messages(&buffer).expect("decode");
        assert_eq!(messages.len(), 2);
        assert_eq!(consumed, buffer.len());
    }

    #[test]
    fn incomplete_message_is_not_consumed() {
        let bytes = encode_message(&json!({"seq": 1})).expect("encode");
        let partial = &bytes[..bytes.len() - 4];
        let (messages, consumed) = decode_messages(partial).expect("decode");
        assert!(messages.is_empty());
        assert_eq!(consumed, 0);
    }

    #[test]
    fn missing_content_length_is_an_error() {
        let buffer = b"X-Other: 1\r\n\r\n{}".to_vec();
        assert!(decode_messages(&buffer).is_err());
    }
}
