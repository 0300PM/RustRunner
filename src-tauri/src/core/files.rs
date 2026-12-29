use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Vec<FsEntry>,
}

pub fn read_text_file(path: &str) -> AppResult<String> {
    let p = PathBuf::from(path);
    let meta = std::fs::metadata(&p).map_err(AppError::Io)?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(AppError::Other("plik jest zbyt duży".into()));
    }
    let content = std::fs::read_to_string(&p).map_err(AppError::Io)?;
    Ok(content)
}

pub fn write_text_file(path: &str, content: &str) -> AppResult<()> {
    let p = PathBuf::from(path);
    if let Some(parent) = p.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(AppError::Io)?;
        }
    }
    std::fs::write(&p, content).map_err(AppError::Io)?;
    Ok(())
}

const MAX_DEPTH: usize = 4;
const MAX_ENTRIES: usize = 2000;

fn read_entries(dir: &Path, depth: usize, budget: &mut usize) -> Vec<FsEntry> {
    if depth > MAX_DEPTH || *budget == 0 {
        return Vec::new();
    }
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for item in read.flatten() {
        if *budget == 0 {
            break;
        }
        let p = item.path();
        let name = item.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let is_dir = p.is_dir();
        *budget -= 1;
        let children = if is_dir {
            read_entries(&p, depth + 1, budget)
        } else {
            Vec::new()
        };
        entries.push(FsEntry {
            name,
            path: p.to_string_lossy().to_string(),
            is_dir,
            children,
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    entries
}

pub fn list_directory(path: &str) -> AppResult<Vec<FsEntry>> {
    let root = PathBuf::from(path);
    if !root.is_dir() {
        return Err(AppError::Other("ścieżka nie jest katalogiem".into()));
    }
    let mut budget = MAX_ENTRIES;
    Ok(read_entries(&root, 0, &mut budget))
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_text() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        write_text_file(&file.to_string_lossy(), "hello").expect("write");
        assert_eq!(read_text_file(&file.to_string_lossy()).expect("read"), "hello");
    }

    #[test]
    fn lists_directory_sorted() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("b.py"), "").expect("w");
        std::fs::write(dir.path().join("a.py"), "").expect("w");
        let entries = list_directory(&dir.path().to_string_lossy()).expect("list");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "a.py");
    }

    #[test]
    fn lists_nested_directories() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sub = dir.path().join("src");
        std::fs::create_dir_all(&sub).expect("mkdir");
        std::fs::write(sub.join("lib.py"), "").expect("w");
        let entries = list_directory(&dir.path().to_string_lossy()).expect("list");
        let src = entries.iter().find(|e| e.name == "src").expect("src");
        assert!(src.is_dir);
        assert_eq!(src.children.len(), 1);
        assert_eq!(src.children[0].name, "lib.py");
    }
}
