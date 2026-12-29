use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::core::error::AppResult;
use crate::core::search::{SearchQuery, search_in_text};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorDiagnostic {
    pub line: usize,
    pub column: usize,
    pub end_column: usize,
    pub message: String,
    pub severity: String,
    pub source: String,
}

const MAX_LINE_LENGTH: usize = 200;

pub fn from_search_hits(
    path: &str,
    content: &str,
    query: &SearchQuery,
    source: &str,
) -> Vec<EditorDiagnostic> {
    search_in_text(path, content, query)
        .into_iter()
        .map(|hit| {
            let end_column = hit.column + query.text.chars().count().max(1);
            EditorDiagnostic {
                line: hit.line,
                column: hit.column,
                end_column,
                message: format!("{}: {}", source, query.text),
                severity: "warning".to_string(),
                source: source.to_string(),
            }
        })
        .collect()
}

pub fn long_lines(content: &str) -> Vec<EditorDiagnostic> {
    content
        .lines()
        .enumerate()
        .filter(|(_, line)| line.chars().count() > MAX_LINE_LENGTH)
        .map(|(index, line)| EditorDiagnostic {
            line: index + 1,
            column: MAX_LINE_LENGTH + 1,
            end_column: line.chars().count(),
            message: format!("linia ma {} znaków (limit {})", line.chars().count(), MAX_LINE_LENGTH),
            severity: "info".to_string(),
            source: "rustrunner".to_string(),
        })
        .collect()
}

pub fn collect(path: &Path, content: &str, query: &SearchQuery) -> AppResult<Vec<EditorDiagnostic>> {
    let mut out = from_search_hits(&path.to_string_lossy(), content, query, "wyszukiwanie");
    out.extend(long_lines(content));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str) -> SearchQuery {
        SearchQuery {
            text: text.to_string(),
            case_sensitive: true,
            max_results: None,
            file_extension: None,
        }
    }

    #[test]
    fn maps_hits_to_diagnostics() {
        let content = "fn main() {\n    let x = 1;\n}\n";
        let diags = from_search_hits("main.rs", content, &query("let x"), "test");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].line, 2);
        assert_eq!(diags[0].column, 5);
        assert_eq!(diags[0].end_column, 10);
    }

    #[test]
    fn reports_long_lines() {
        let content = format!("{}\n", "x".repeat(250));
        let diags = long_lines(&content);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].line, 1);
        assert_eq!(diags[0].severity, "info");
    }

    #[test]
    fn collect_combines_sources() {
        let content = format!("{}\nlet value = 1;\n", "y".repeat(230));
        let diags = collect(Path::new("a.rs"), &content, &query("value")).expect("collect");
        assert_eq!(diags.len(), 2);
    }
}
