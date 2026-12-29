use serde::{Deserialize, Serialize};

pub mod tools;

use crate::runners::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub rule: String,
    pub severity: String,
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub language: String,
    pub lines: usize,
    pub findings: Vec<Finding>,
    pub tools: Vec<ToolRun>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRun {
    pub name: String,
    pub available: bool,
    pub output: String,
    pub exit_code: Option<i32>,
}

struct Rule {
    name: &'static str,
    severity: &'static str,
    needles: &'static [&'static str],
    message: &'static str,
}

const RULES: &[Rule] = &[
    Rule {
        name: "unwrap",
        severity: "warning",
        needles: &[".unwrap()", ".expect("],
        message: "wywołanie unwrap/expect może panikować — rozważ obsługę błędu",
    },
    Rule {
        name: "todo",
        severity: "info",
        needles: &["TODO", "FIXME", "todo!("],
        message: "pozostawiony znacznik TODO/FIXME",
    },
    Rule {
        name: "debug-print",
        severity: "info",
        needles: &["dbg!(", "console.log(", "print("],
        message: "pozostawione wywołanie debugowe",
    },
    Rule {
        name: "panic",
        severity: "warning",
        needles: &["panic!(", "panic("],
        message: "jawne wywołanie panic",
    },
];

pub fn analyze_source(_language: Language, code: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in code.lines().enumerate() {
        for rule in RULES {
            if rule.needles.iter().any(|n| line.contains(n)) {
                findings.push(Finding {
                    rule: rule.name.to_string(),
                    severity: rule.severity.to_string(),
                    line: index + 1,
                    message: rule.message.to_string(),
                });
            }
        }
    }
    findings
}

pub fn count_lines(code: &str) -> usize {
    code.lines().count()
}

pub fn summarize(findings: &[Finding], lines: usize) -> String {
    let warnings = findings.iter().filter(|f| f.severity == "warning").count();
    let infos = findings.iter().filter(|f| f.severity == "info").count();
    format!(
        "{} linii, {} ostrzeżeń, {} informacji (analiza heurystyczna — nie jest to diagnoza)",
        lines, warnings, infos
    )
}

pub fn tool_for_language(language: Language) -> Option<(&'static str, Vec<&'static str>)> {
    match language {
        Language::Rust => Some(("cargo", vec!["clippy", "--message-format=short"])),
        Language::Javascript | Language::Typescript => Some(("npx", vec!["eslint", "--no-color"])),
        Language::Python => Some(("python", vec!["-m", "py_compile"])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_unwrap_and_todo() {
        let code = "let x = foo().unwrap();\n// TODO: fix\n";
        let findings = analyze_source(Language::Rust, code);
        assert!(findings.iter().any(|f| f.rule == "unwrap"));
        assert!(findings.iter().any(|f| f.rule == "todo"));
    }

    #[test]
    fn clean_code_has_no_findings() {
        let code = "fn main() { println!(\"ok\"); }\n";
        assert!(analyze_source(Language::Rust, code).is_empty());
    }

    #[test]
    fn summary_mentions_heuristic_nature() {
        let summary = summarize(&[], 10);
        assert!(summary.contains("heurystyczna"));
    }
}
