use rustrunner_lib::debugger::dap::{decode_messages, encode_message};
use rustrunner_lib::debugger::session::DebugSession;
use serde_json::json;

fn python_with_debugpy() -> Option<String> {
    for candidate in ["python", "python3"] {
        let probe = std::process::Command::new(candidate)
            .args(["-c", "import debugpy"])
            .status();
        if let Ok(status) = probe {
            if status.success() {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

#[tokio::test]
async fn breakpoint_stops_python_debuggee() {
    let Some(python) = python_with_debugpy() else {
        return;
    };

    let dir = std::env::temp_dir().join(format!("rustrunner-debug-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let script = dir.join("main.py");
    std::fs::write(
        &script,
        "def add(a, b):\n    return a + b\n\nx = 5\ny = add(x, 7)\nprint(y)\n",
    )
    .expect("write");

    let mut session = DebugSession::start(&python, &script)
        .await
        .expect("session start");
    let breakpoints = session.set_breakpoints(&script, &[5]).await.expect("breakpoints");
    assert!(!breakpoints.is_empty());
    session.configuration_done().await.expect("configurationDone");

    let snapshot = session.wait_stopped(30_000).await.expect("stopped");
    assert!(snapshot.stopped);
    assert!(!snapshot.frames.is_empty(), "brak ramek stosu");
    assert!(
        snapshot.frames.iter().any(|f| f.line == 5),
        "debugger nie zatrzymał się w linii 5: {:?}",
        snapshot.frames
    );

    session.stop().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn stepping_produces_new_frames() {
    let Some(python) = python_with_debugpy() else {
        return;
    };

    let dir = std::env::temp_dir().join(format!("rustrunner-debug-step-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let script = dir.join("main.py");
    std::fs::write(&script, "a = 1\nb = 2\nc = a + b\nprint(c)\n").expect("write");

    let mut session = DebugSession::start(&python, &script)
        .await
        .expect("session start");
    session.set_breakpoints(&script, &[2]).await.expect("breakpoints");
    session.configuration_done().await.expect("configurationDone");
    let first = session.wait_stopped(30_000).await.expect("stopped");

    let second = session.step_over(20_000).await.expect("step");
    assert_ne!(
        first.frames.first().map(|f| f.line),
        second.frames.first().map(|f| f.line),
        "step over nie zmienił linii"
    );

    session.stop().await;
    let _ = std::fs::remove_dir_all(&dir);
}

fn lldb_dap_available() -> bool {
    ["lldb-dap", "lldb-vscode"].iter().any(|tool| {
        std::process::Command::new(tool)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

#[tokio::test]
async fn native_debugger_stops_on_breakpoint() {
    if !lldb_dap_available() {
        return;
    }
    let Some(compiler) = ["cc", "clang", "gcc"].iter().find(|c| {
        std::process::Command::new(c)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }) else {
        return;
    };

    let dir_path = std::env::temp_dir().join(format!("rustrunner-native-{}", std::process::id()));
    std::fs::create_dir_all(&dir_path).expect("mkdir");
    let dir = dir_path.as_path();
    let source = dir.join("main.c");
    std::fs::write(
        &source,
        "int add(int a, int b) { return a + b; }\nint main(void) {\n  int x = 5;\n  int y = add(x, 7);\n  return y;\n}\n",
    )
    .expect("write");
    let binary = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
    let status = std::process::Command::new(compiler)
        .args(["-g", "-O0", "-o"])
        .arg(&binary)
        .arg(&source)
        .status()
        .expect("compile");
    assert!(status.success(), "kompilacja przykładu nie powiodła się");

    let adapter = rustrunner_lib::debugger::paths::resolve_adapter(
        rustrunner_lib::runners::Language::C,
    )
    .expect("adapter lldb-dap");
    let mut session = rustrunner_lib::debugger::native::NativeSession::start(
        &adapter,
        rustrunner_lib::debugger::native::NativeKind::Native,
        &binary,
        &[],
        &source,
        false,
    )
    .await
    .expect("sesja natywna");
    let breakpoints = session
        .set_breakpoints(&source, &[4])
        .await
        .expect("breakpointy");
    assert!(!breakpoints.is_empty());
    session.configuration_done().await.expect("configurationDone");
    let snapshot = session.wait_stopped(30_000).await.expect("stop");
    assert!(!snapshot.frames.is_empty(), "brak ramek stosu");
    session.stop().await;
}

#[test]
fn frame_codec_handles_adapter_payloads() {
    let payload = json!({"seq": 3, "type": "event", "event": "stopped", "body": {"reason": "breakpoint"}});
    let encoded = encode_message(&payload).expect("encode");
    let (messages, consumed) = decode_messages(&encoded).expect("decode");
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["event"], "stopped");
    assert_eq!(consumed, encoded.len());
}
