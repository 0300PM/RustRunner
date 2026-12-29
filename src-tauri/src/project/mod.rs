use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::runners::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSystemInfo {
    pub id: String,
    pub name: String,
    pub marker: String,
    pub build_command: Vec<String>,
    pub run_command: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectProfile {
    pub name: String,
    pub root: String,
    pub build_system: Option<BuildSystemInfo>,
    pub languages: Vec<String>,
    pub custom_build: Option<Vec<String>>,
    pub custom_run: Option<Vec<String>>,
    pub sources: Vec<String>,
}

pub fn detect_build_system(root: &Path) -> Option<BuildSystemInfo> {
    let candidates: &[(&str, &str, &str, &[&str], &[&str])] = &[
        (
            "cargo",
            "Cargo",
            "Cargo.toml",
            &["cargo", "build"],
            &["cargo", "run"],
        ),
        (
            "cmake",
            "CMake",
            "CMakeLists.txt",
            &["cmake", "--build", "build"],
            &[],
        ),
        (
            "npm",
            "npm",
            "package.json",
            &["npm", "run", "build"],
            &["npm", "start"],
        ),
        (
            "maven",
            "Maven",
            "pom.xml",
            &["mvn", "-q", "package"],
            &["mvn", "-q", "exec:java"],
        ),
        (
            "gradle",
            "Gradle",
            "build.gradle",
            &["gradle", "build"],
            &["gradle", "run"],
        ),
        (
            "go",
            "Go modules",
            "go.mod",
            &["go", "build", "./..."],
            &["go", "run", "."],
        ),
        (
            "make",
            "Make",
            "Makefile",
            &["make"],
            &[],
        ),
    ];

    for (id, name, marker, build, run) in candidates {
        if root.join(marker).exists() {
            return Some(BuildSystemInfo {
                id: id.to_string(),
                name: name.to_string(),
                marker: marker.to_string(),
                build_command: build.iter().map(|s| s.to_string()).collect(),
                run_command: run.iter().map(|s| s.to_string()).collect(),
            });
        }
    }
    None
}

pub fn collect_sources(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 3 || found.len() >= 200 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            if path.is_dir() {
                stack.push((path, depth + 1));
            } else if Language::from_path(&path).is_some() {
                found.push(path.to_string_lossy().to_string());
            }
        }
    }
    found.sort();
    found
}

pub fn analyze_project(root: &Path) -> AppResult<ProjectProfile> {
    if !root.exists() {
        return Err(AppError::Other(format!(
            "katalog projektu nie istnieje: {}",
            root.display()
        )));
    }
    let sources = collect_sources(root);
    let mut languages: Vec<String> = sources
        .iter()
        .filter_map(|p| Language::from_path(Path::new(p)))
        .map(|l| l.id().to_string())
        .collect();
    languages.sort();
    languages.dedup();
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "projekt".to_string());
    Ok(ProjectProfile {
        name,
        root: root.to_string_lossy().to_string(),
        build_system: detect_build_system(root),
        languages,
        custom_build: None,
        custom_run: None,
        sources,
    })
}

pub fn profile_path(root: &Path) -> PathBuf {
    root.join("rustrunner.project.json")
}

pub fn load_profile(root: &Path) -> AppResult<ProjectProfile> {
    let path = profile_path(root);
    if !path.exists() {
        return analyze_project(root);
    }
    let text = std::fs::read_to_string(&path)?;
    let profile: ProjectProfile = serde_json::from_str(&text).map_err(AppError::Serde)?;
    Ok(profile)
}

pub fn save_profile(root: &Path, profile: &ProjectProfile) -> AppResult<PathBuf> {
    let path = profile_path(root);
    let text = serde_json::to_string_pretty(profile).map_err(AppError::Serde)?;
    std::fs::write(&path, text)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cargo_project() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("Cargo.toml"), "[package]\nname=\"x\"").expect("write");
        let info = detect_build_system(dir.path()).expect("build system");
        assert_eq!(info.id, "cargo");
        assert_eq!(info.build_command, vec!["cargo", "build"]);
    }

    #[test]
    fn detects_no_build_system() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(detect_build_system(dir.path()).is_none());
    }

    #[test]
    fn collects_sources_and_languages() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("main.py"), "print(1)").expect("write");
        std::fs::write(dir.path().join("lib.rs"), "fn main() {}").expect("write");
        let profile = analyze_project(dir.path()).expect("profile");
        assert_eq!(profile.sources.len(), 2);
        assert!(profile.languages.contains(&"python".to_string()));
        assert!(profile.languages.contains(&"rust".to_string()));
    }

    #[test]
    fn saves_and_loads_custom_commands() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut profile = analyze_project(dir.path()).expect("profile");
        profile.custom_build = Some(vec!["make".into(), "all".into()]);
        save_profile(dir.path(), &profile).expect("save");
        let loaded = load_profile(dir.path()).expect("load");
        assert_eq!(
            loaded.custom_build,
            Some(vec!["make".to_string(), "all".to_string()])
        );
    }

    #[test]
    fn missing_directory_is_an_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let missing = dir.path().join("nie-ma");
        assert!(analyze_project(&missing).is_err());
    }
}
