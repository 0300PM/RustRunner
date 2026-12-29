use std::collections::HashMap;


use rustrunner_lib::core::executor;
use rustrunner_lib::process::{CommandSpec, ProcessRegistry, RunRequest};
use rustrunner_lib::runners::{self, Language};

#[tokio::test]
async fn runs_python_script_and_captures_stdout() {
    let paths = HashMap::new();
    let available = runners::toolchain_status(Language::Python, &paths).available;
    if !available {
        return;
    }
    let registry = ProcessRegistry::new();
    let request = RunRequest {
        language: "python".to_string(),
        code: "import sys\nprint('hello')\nprint(sys.stdin.read().strip())\n".to_string(),
        file_name: Some("main.py".to_string()),
        args: Vec::new(),
        stdin: "from-stdin".to_string(),
        timeout_ms: 10_000,
        memory_limit_mb: 256,
        sandbox: false,
        security_profile: None,
    };
    let result = executor::run(registry, request, &paths).await.expect("run");
    let output = result.output.expect("output");
    assert_eq!(output.exit_code, Some(0));
    assert!(output.stdout.contains("hello"));
    assert!(output.stdout.contains("from-stdin"));
}

#[tokio::test]
async fn reports_nonzero_exit_code() {
    let paths = HashMap::new();
    if !runners::toolchain_status(Language::Python, &paths).available {
        return;
    }
    let registry = ProcessRegistry::new();
    let request = RunRequest {
        language: "python".to_string(),
        code: "import sys\nsys.stderr.write('boom')\nsys.exit(3)\n".to_string(),
        file_name: Some("main.py".to_string()),
        args: Vec::new(),
        stdin: String::new(),
        timeout_ms: 10_000,
        memory_limit_mb: 256,
        sandbox: false,
        security_profile: None,
    };
    let result = executor::run(registry, request, &paths).await.expect("run");
    let output = result.output.expect("output");
    assert_eq!(output.exit_code, Some(3));
    assert!(output.stderr.contains("boom"));
    assert!(!result.success);
}

#[tokio::test]
async fn enforces_timeout() {
    let paths = HashMap::new();
    if !runners::toolchain_status(Language::Python, &paths).available {
        return;
    }
    let registry = ProcessRegistry::new();
    let request = RunRequest {
        language: "python".to_string(),
        code: "import time\ntime.sleep(30)\n".to_string(),
        file_name: Some("main.py".to_string()),
        args: Vec::new(),
        stdin: String::new(),
        timeout_ms: 400,
        memory_limit_mb: 256,
        sandbox: false,
        security_profile: None,
    };
    let result = executor::run(registry, request, &paths).await.expect("run");
    let output = result.output.expect("output");
    assert!(output.timed_out);
}

#[tokio::test]
async fn cancel_stops_running_process() {
    let paths = HashMap::new();
    if !runners::toolchain_status(Language::Python, &paths).available {
        return;
    }
    let registry = ProcessRegistry::new();
    let cancel_handle = registry.clone();
    let request = RunRequest {
        language: "python".to_string(),
        code: "import time\ntime.sleep(30)\n".to_string(),
        file_name: Some("main.py".to_string()),
        args: Vec::new(),
        stdin: String::new(),
        timeout_ms: 30_000,
        memory_limit_mb: 256,
        sandbox: false,
        security_profile: None,
    };
    let handle = tokio::spawn({
        let paths = paths.clone();
        async move { executor::run(registry, request, &paths).await }
    });
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    cancel_handle.cancel_all();
    let result = handle.await.expect("join").expect("run");
    let output = result.output.expect("output");
    assert!(output.cancelled);
}

#[tokio::test]
async fn unknown_language_returns_error() {
    let paths = HashMap::new();
    let registry = ProcessRegistry::new();
    let request = RunRequest {
        language: "brainfuck".to_string(),
        code: "+".to_string(),
        file_name: None,
        args: Vec::new(),
        stdin: String::new(),
        timeout_ms: 1000,
        memory_limit_mb: 128,
        sandbox: false,
        security_profile: None,
    };
    let result = executor::run(registry, request, &paths).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn direct_command_execution_returns_stdout() {
    let registry = ProcessRegistry::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let args = vec!["-c".to_string(), "print(2+2)".to_string()];
    let tool = if cfg!(windows) { "python" } else { "python3" };
    if which::which(tool).is_err() {
        return;
    }
    let (output, _) = rustrunner_lib::process::execute(
        registry,
        CommandSpec {
            program: tool,
            args: &args,
            cwd: dir.path(),
            stdin: None,
            timeout_ms: 5000,
            memory_limit_mb: 128,
            sandbox: false,
            security_profile: None,
        },
    )
    .await
    .expect("execute");
    assert!(output.stdout.contains('4'));
}
