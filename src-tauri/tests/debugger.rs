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

#[test]
fn frame_codec_handles_adapter_payloads() {
    let payload = json!({"seq": 3, "type": "event", "event": "stopped", "body": {"reason": "breakpoint"}});
    let encoded = encode_message(&payload).expect("encode");
    let (messages, consumed) = decode_messages(&encoded).expect("decode");
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["event"], "stopped");
    assert_eq!(consumed, encoded.len());
}
