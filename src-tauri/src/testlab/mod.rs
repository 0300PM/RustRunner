use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

pub mod load;
pub mod runner;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    pub name: String,
    pub input: String,
    pub expected_output: String,
    pub timeout_ms: Option<u64>,
    pub memory_limit_mb: Option<u64>,
    pub args: Vec<String>,
}

impl Default for TestCase {
    fn default() -> Self {
        Self {
            name: "case".to_string(),
            input: String::new(),
            expected_output: String::new(),
            timeout_ms: None,
            memory_limit_mb: None,
            args: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub name: String,
    pub passed: bool,
    pub expected: String,
    pub actual: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub duration_ms: f64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSuiteResult {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub results: Vec<TestResult>,
}

impl TestSuiteResult {
    pub fn all_passed(&self) -> bool {
        self.failed == 0 && self.total > 0
    }
}

pub fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").trim_end().to_string()
}

pub fn compare(expected: &str, actual: &str) -> bool {
    normalize(expected) == normalize(actual)
}

pub fn evaluate(
    name: &str,
    expected: &str,
    actual: &str,
    exit_code: Option<i32>,
    timed_out: bool,
    duration_ms: f64,
) -> TestResult {
    let matches = compare(expected, actual);
    let passed = matches && exit_code == Some(0) && !timed_out;
    let message = if timed_out {
        "przekroczono limit czasu".to_string()
    } else if exit_code != Some(0) {
        format!("niezerowy kod wyjścia: {:?}", exit_code)
    } else if !matches {
        format!(
            "oczekiwano {:?}, otrzymano {:?}",
            normalize(expected),
            normalize(actual)
        )
    } else {
        "OK".to_string()
    };
    TestResult {
        name: name.to_string(),
        passed,
        expected: expected.to_string(),
        actual: actual.to_string(),
        exit_code,
        timed_out,
        duration_ms,
        message,
    }
}

pub fn summarize(results: Vec<TestResult>) -> TestSuiteResult {
    let total = results.len();
    let passed = results.iter().filter(|r| r.passed).count();
    TestSuiteResult {
        total,
        passed,
        failed: total - passed,
        results,
    }
}

pub fn parse_cases(json: &str) -> AppResult<Vec<TestCase>> {
    serde_json::from_str(json).map_err(AppError::Serde)
}

pub fn export_report(suite: &TestSuiteResult, language: &str, file_name: &str) -> String {
    let mut rows = String::new();
    for r in &suite.results {
        let status = if r.passed { "PASS" } else { "FAIL" };
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{:.3}</td><td>{:?}</td><td>{}</td></tr>",
            r.name, status, r.duration_ms, r.exit_code, r.message
        ));
    }
    format!(
        "<!doctype html><html lang=\"pl\"><head><meta charset=\"utf-8\"><title>RustRunner — raport testów</title><style>body{{font-family:system-ui,sans-serif;background:#0f1117;color:#e6e8ee;padding:32px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid #2a2f3a;padding:8px;text-align:left}}th{{background:#171b24}}</style></head><body><h1>Raport testów — {language} ({file_name})</h1><p>Wynik: {passed}/{total} zaliczonych</p><table><thead><tr><th>Test</th><th>Status</th><th>Czas (ms)</th><th>Exit code</th><th>Komunikat</th></tr></thead><tbody>{rows}</tbody></table></body></html>",
        passed = suite.passed,
        total = suite.total
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_with_normalized_newlines() {
        assert!(compare("hello\r\n", "hello\n"));
        assert!(!compare("hello", "world"));
    }

    #[test]
    fn passing_case_requires_zero_exit() {
        let result = evaluate("t1", "ok", "ok", Some(0), false, 1.0);
        assert!(result.passed);
        assert_eq!(result.message, "OK");
    }

    #[test]
    fn timeout_fails_case() {
        let result = evaluate("t1", "ok", "ok", Some(0), true, 5000.0);
        assert!(!result.passed);
        assert!(result.message.contains("limit czasu"));
    }

    #[test]
    fn suite_counts_passed_and_failed() {
        let results = vec![
            evaluate("a", "1", "1", Some(0), false, 1.0),
            evaluate("b", "2", "3", Some(0), false, 1.0),
        ];
        let suite = summarize(results);
        assert_eq!(suite.total, 2);
        assert_eq!(suite.passed, 1);
        assert_eq!(suite.failed, 1);
        assert!(!suite.all_passed());
    }

    #[test]
    fn parses_cases_from_json() {
        let json = r#"[{"name":"t1","input":"1 2","expected_output":"3","timeout_ms":1000,"memory_limit_mb":128,"args":[]}]"#;
        let cases = parse_cases(json).expect("parse");
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].name, "t1");
    }
}
