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

pub fn list_directory(path: &str) -> AppResult<Vec<FsEntry>> {
    let root = PathBuf::from(path);
    if !root.is_dir() {
        return Err(AppError::Other("ścieżka nie jest katalogiem".into()));
    }
    let mut entries = Vec::new();
    for item in std::fs::read_dir(&root).map_err(AppError::Io)? {
        let item = item.map_err(AppError::Io)?;
        let p = item.path();
        let is_dir = p.is_dir();
        let name = item.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        entries.push(FsEntry {
            name,
            path: p.to_string_lossy().to_string(),
            is_dir,
            children: if is_dir { Vec::new() } else { Vec::new() },
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    Ok(entries)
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
}
