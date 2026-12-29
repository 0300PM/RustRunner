use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::AppResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchQuery {
    pub text: String,
    pub case_sensitive: bool,
    pub max_results: Option<usize>,
    pub file_extension: Option<String>,
}

const SKIP_DIRS: &[&str] = &["node_modules", "target", ".git", "dist", "build", ".venv"];
const MAX_FILE_BYTES: u64 = 512 * 1024;

fn should_skip(path: &Path) -> bool {
    path.components().any(|c| {
        let name = c.as_os_str().to_string_lossy();
        SKIP_DIRS.contains(&name.as_ref())
    })
}

fn collect_files(root: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 5 || out.len() >= 5000 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if should_skip(&path) {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, depth + 1, out);
        } else {
            out.push(path);
        }
    }
}

pub fn search_in_text(path: &str, content: &str, query: &SearchQuery) -> Vec<SearchHit> {
    let needle = if query.case_sensitive {
        query.text.clone()
    } else {
        query.text.to_lowercase()
    };
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let haystack = if query.case_sensitive {
            line.to_string()
        } else {
            line.to_lowercase()
        };
        if let Some(position) = haystack.find(&needle) {
            hits.push(SearchHit {
                path: path.to_string(),
                line: index + 1,
                column: position + 1,
                preview: line.trim().chars().take(200).collect(),
            });
        }
    }
    hits
}

pub fn search_directory(root: &Path, query: &SearchQuery) -> AppResult<Vec<SearchHit>> {
    let limit = query.max_results.unwrap_or(200);
    let mut files = Vec::new();
    collect_files(root, 0, &mut files);
    let mut hits = Vec::new();

    for file in files {
        if hits.len() >= limit {
            break;
        }
        if let Some(ext) = &query.file_extension {
            if file.extension().and_then(|e| e.to_str()) != Some(ext.as_str()) {
                continue;
            }
        }
        let Ok(meta) = std::fs::metadata(&file) else {
            continue;
        };
        if meta.len() > MAX_FILE_BYTES {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&file) else {
            continue;
        };
        let path = file.to_string_lossy().to_string();
        for hit in search_in_text(&path, &content, query) {
            if hits.len() >= limit {
                break;
            }
            hits.push(hit);
        }
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_matches_with_line_and_column() {
        let content = "let a = 1;\nlet b = foo();\n";
        let query = SearchQuery {
            text: "foo".to_string(),
            case_sensitive: true,
            max_results: None,
            file_extension: None,
        };
        let hits = search_in_text("main.rs", content, &query);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 2);
        assert_eq!(hits[0].column, 9);
    }

    #[test]
    fn case_insensitive_by_default() {
        let query = SearchQuery {
            text: "FOO".to_string(),
            case_sensitive: false,
            max_results: None,
            file_extension: None,
        };
        assert_eq!(search_in_text("a.py", "foo = 1", &query).len(), 1);
    }

    #[test]
    fn empty_query_returns_nothing() {
        let query = SearchQuery::default();
        assert!(search_in_text("a.py", "foo", &query).is_empty());
    }

    #[test]
    fn searches_directory_and_respects_extension_filter() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.py"), "needle here").expect("write");
        std::fs::write(dir.path().join("b.txt"), "needle there").expect("write");
        let query = SearchQuery {
            text: "needle".to_string(),
            case_sensitive: true,
            max_results: Some(10),
            file_extension: Some("py".to_string()),
        };
        let hits = search_directory(dir.path(), &query).expect("hits");
        assert_eq!(hits.len(), 1);
        assert!(hits[0].path.ends_with("a.py"));
    }

    #[test]
    fn skips_node_modules_and_target() {
        let dir = tempfile::tempdir().expect("tempdir");
        let nested = dir.path().join("node_modules");
        std::fs::create_dir_all(&nested).expect("mkdir");
        std::fs::write(nested.join("x.js"), "needle").expect("write");
        let query = SearchQuery {
            text: "needle".to_string(),
            case_sensitive: true,
            max_results: None,
            file_extension: None,
        };
        assert!(search_directory(dir.path(), &query).expect("hits").is_empty());
    }
}
