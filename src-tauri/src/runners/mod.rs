use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::core::{AppError, AppResult};

pub mod provider;

pub mod bash;
pub mod c;
pub mod cpp;
pub mod csharp;
pub mod go;
pub mod java;
pub mod javascript;
pub mod kotlin;
pub mod lua;
pub mod php;
pub mod powershell;
pub mod python;
pub mod ruby;
pub mod rust;
pub mod swift;
pub mod zig;
pub mod typescript;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Rust,
    C,
    Cpp,
    Python,
    Javascript,
    Typescript,
    Java,
    Go,
    Csharp,
    Kotlin,
    Php,
    Ruby,
    Lua,
    Bash,
    Powershell,
    Swift,
    Zig,
}

impl Language {
    pub fn all() -> &'static [Language] {
        &[
            Language::Rust,
            Language::C,
            Language::Cpp,
            Language::Python,
            Language::Javascript,
            Language::Typescript,
            Language::Java,
            Language::Go,
            Language::Csharp,
            Language::Kotlin,
            Language::Php,
            Language::Ruby,
            Language::Lua,
            Language::Bash,
            Language::Powershell,
            Language::Swift,
            Language::Zig,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::C => "c",
            Language::Cpp => "cpp",
            Language::Python => "python",
            Language::Javascript => "javascript",
            Language::Typescript => "typescript",
            Language::Java => "java",
            Language::Go => "go",
            Language::Csharp => "csharp",
            Language::Kotlin => "kotlin",
            Language::Php => "php",
            Language::Ruby => "ruby",
            Language::Lua => "lua",
            Language::Bash => "bash",
            Language::Powershell => "powershell",
            Language::Swift => "swift",
            Language::Zig => "zig",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::Python => "Python",
            Language::Javascript => "JavaScript",
            Language::Typescript => "TypeScript",
            Language::Java => "Java",
            Language::Go => "Go",
            Language::Csharp => "C#",
            Language::Kotlin => "Kotlin",
            Language::Php => "PHP",
            Language::Ruby => "Ruby",
            Language::Lua => "Lua",
            Language::Bash => "Bash",
            Language::Powershell => "PowerShell",
            Language::Swift => "Swift",
            Language::Zig => "Zig",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Language::Rust => "rs",
            Language::C => "c",
            Language::Cpp => "cpp",
            Language::Python => "py",
            Language::Javascript => "js",
            Language::Typescript => "ts",
            Language::Java => "java",
            Language::Go => "go",
            Language::Csharp => "cs",
            Language::Kotlin => "kt",
            Language::Php => "php",
            Language::Ruby => "rb",
            Language::Lua => "lua",
            Language::Bash => "sh",
            Language::Powershell => "ps1",
            Language::Swift => "swift",
            Language::Zig => "zig",
        }
    }

    pub fn from_id(id: &str) -> AppResult<Language> {
        let normalized = id.trim().to_lowercase();
        for lang in Language::all() {
            if lang.id() == normalized {
                return Ok(*lang);
            }
        }
        match normalized.as_str() {
            "c++" | "cxx" | "cc" => Ok(Language::Cpp),
            "js" | "node" | "nodejs" => Ok(Language::Javascript),
            "ts" => Ok(Language::Typescript),
            "cs" | "c#" => Ok(Language::Csharp),
            "py" => Ok(Language::Python),
            "rs" => Ok(Language::Rust),
            "rb" => Ok(Language::Ruby),
            "sh" | "bash" => Ok(Language::Bash),
            "ps1" | "pwsh" => Ok(Language::Powershell),
            "lua" => Ok(Language::Lua),
            "swift" => Ok(Language::Swift),
            "zig" | "zon" => Ok(Language::Zig),
            _ => Err(AppError::UnknownLanguage(id.to_string())),
        }
    }

    pub fn from_path(path: &Path) -> Option<Language> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        match ext.as_str() {
            "rs" => Some(Language::Rust),
            "c" => Some(Language::C),
            "cpp" | "cc" | "cxx" => Some(Language::Cpp),
            "py" => Some(Language::Python),
            "js" | "mjs" => Some(Language::Javascript),
            "ts" => Some(Language::Typescript),
            "java" => Some(Language::Java),
            "go" => Some(Language::Go),
            "cs" => Some(Language::Csharp),
            "kt" | "kts" => Some(Language::Kotlin),
            "php" => Some(Language::Php),
            "rb" => Some(Language::Ruby),
            "lua" => Some(Language::Lua),
            "sh" | "bash" => Some(Language::Bash),
            "ps1" => Some(Language::Powershell),
            "swift" => Some(Language::Swift),
            "zig" => Some(Language::Zig),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolchainStatus {
    pub language: String,
    pub available: bool,
    pub tool: String,
    pub path: Option<String>,
    pub version: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CompilePlan {
    pub program: String,
    pub args: Vec<String>,
    pub output_path: Option<PathBuf>,
    pub runtime_program: String,
    pub runtime_args: Vec<String>,
}

pub trait LanguageRunner: Send + Sync {
    fn language(&self) -> Language;
    fn tool(&self) -> &'static str;
    fn version_args(&self) -> Vec<&'static str> {
        vec!["--version"]
    }
    fn needs_compile(&self) -> bool {
        true
    }
    fn plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan>;
}

pub fn runner_for(language: Language) -> Box<dyn LanguageRunner> {
    match language {
        Language::Rust => Box::new(rust::RustRunner),
        Language::C => Box::new(c::CRunner),
        Language::Cpp => Box::new(cpp::CppRunner),
        Language::Python => Box::new(python::PythonRunner),
        Language::Javascript => Box::new(javascript::JavaScriptRunner),
        Language::Typescript => Box::new(typescript::TypeScriptRunner),
        Language::Java => Box::new(java::JavaRunner),
        Language::Go => Box::new(go::GoRunner),
        Language::Csharp => Box::new(csharp::CSharpRunner),
        Language::Kotlin => Box::new(kotlin::KotlinRunner),
        Language::Php => Box::new(php::PhpRunner),
        Language::Ruby => Box::new(ruby::RubyRunner),
        Language::Lua => Box::new(lua::LuaRunner),
        Language::Bash => Box::new(bash::BashRunner),
        Language::Powershell => Box::new(powershell::PowerShellRunner),
        Language::Swift => Box::new(swift::SwiftRunner),
        Language::Zig => Box::new(zig::ZigRunner),
    }
}

pub fn resolve_tool(
    language: Language,
    configured: &HashMap<String, String>,
    candidates: &[&str],
) -> Option<PathBuf> {
    if let Some(path) = configured.get(language.id()) {
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.exists() {
                return Some(p);
            }
        }
    }
    for candidate in candidates {
        if let Ok(found) = which::which(candidate) {
            return Some(found);
        }
    }
    None
}

pub fn detect_version(tool: &Path, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(tool).args(args).output().ok()?;
    let text = if !output.stdout.is_empty() {
        String::from_utf8_lossy(&output.stdout).to_string()
    } else {
        String::from_utf8_lossy(&output.stderr).to_string()
    };
    text.lines().next().map(|l| l.trim().to_string())
}

pub fn candidate_tools(language: Language) -> Vec<&'static str> {
    match language {
        Language::Rust => vec!["rustc"],
        Language::C => vec!["gcc", "cc", "clang"],
        Language::Cpp => vec!["g++", "clang++"],
        Language::Python => vec!["python", "python3"],
        Language::Javascript => vec!["node"],
        Language::Typescript => vec!["tsx", "ts-node", "node"],
        Language::Java => vec!["java"],
        Language::Go => vec!["go"],
        Language::Csharp => vec!["dotnet"],
        Language::Kotlin => vec!["kotlinc", "kotlin"],
        Language::Php => vec!["php"],
        Language::Ruby => vec!["ruby"],
        Language::Lua => vec!["lua", "lua5.4", "luajit"],
        Language::Bash => vec!["bash"],
        Language::Powershell => vec!["pwsh", "powershell"],
        Language::Swift => vec!["swiftc"],
        Language::Zig => vec!["zig"],
    }
}

pub fn validate_source(language: Language, source: &Path) -> AppResult<()> {
    if !source.exists() {
        return Err(AppError::Other(format!(
            "plik źródłowy nie istnieje: {}",
            source.display()
        )));
    }
    let metadata = std::fs::metadata(source).map_err(AppError::Io)?;
    if metadata.len() == 0 {
        return Err(AppError::Other("plik źródłowy jest pusty".into()));
    }
    if metadata.len() > 10 * 1024 * 1024 {
        return Err(AppError::Other("plik źródłowy jest zbyt duży".into()));
    }
    let expected = language.extension();
    match source.extension().and_then(|e| e.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case(expected) => Ok(()),
        Some(ext) => Err(AppError::Other(format!(
            "rozszerzenie .{ext} nie pasuje do języka {} (oczekiwano .{expected})",
            language.display_name()
        ))),
        None => Err(AppError::Other("plik nie ma rozszerzenia".into())),
    }
}

pub fn toolchain_status(
    language: Language,
    configured: &HashMap<String, String>,
) -> ToolchainStatus {
    let runner = runner_for(language);
    let tool = runner.tool();
    let candidates = candidate_tools(language);

    let resolved = resolve_tool(language, configured, &candidates);
    match resolved {
        Some(path) => {
            let version = detect_version(&path, &runner.version_args());
            ToolchainStatus {
                language: language.id().to_string(),
                available: true,
                tool: tool.to_string(),
                path: Some(path.to_string_lossy().to_string()),
                version,
                message: None,
            }
        }
        None => ToolchainStatus {
            language: language.id().to_string(),
            available: false,
            tool: tool.to_string(),
            path: None,
            version: None,
            message: Some(format!(
                "Nie znaleziono narzędzia {} dla języka {}",
                tool,
                language.display_name()
            )),
        },
    }
}

pub fn tool_for(language: Language, configured: &HashMap<String, String>) -> AppResult<PathBuf> {
    let runner = runner_for(language);
    let candidates = candidate_tools(language);
    resolve_tool(language, configured, &candidates).ok_or_else(|| AppError::MissingToolchain {
        language: language.display_name().to_string(),
        tool: runner.tool().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_roundtrip_by_id() {
        for lang in Language::all() {
            assert_eq!(Language::from_id(lang.id()).expect("id"), *lang);
        }
    }

    #[test]
    fn detects_language_from_extension() {
        assert_eq!(
            Language::from_path(Path::new("main.cpp")),
            Some(Language::Cpp)
        );
        assert_eq!(
            Language::from_path(Path::new("script.py")),
            Some(Language::Python)
        );
        assert_eq!(Language::from_path(Path::new("README.md")), None);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginLanguage {
    pub id: String,
    pub display_name: String,
    pub extension: String,
    pub tool: String,
    pub tool_candidates: Vec<String>,
    pub version_args: Vec<String>,
    pub compile_args: Vec<String>,
    pub run_args: Vec<String>,
    pub needs_compile: bool,
    pub plugin_id: String,
}

pub struct PluginLanguageRunner {
    spec: PluginLanguage,
}

impl PluginLanguageRunner {
    pub fn new(spec: PluginLanguage) -> Self {
        Self { spec }
    }
}

impl LanguageRunner for PluginLanguageRunner {
    fn language(&self) -> Language {
        Language::Python
    }

    fn tool(&self) -> &'static str {
        ""
    }

    fn needs_compile(&self) -> bool {
        self.spec.needs_compile
    }

    fn plan(&self, source: &Path, tool: &str, workdir: &Path) -> AppResult<CompilePlan> {
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| AppError::Other("plik źródłowy bez nazwy".into()))?;
        let mut args = Vec::new();
        for arg in &self.spec.compile_args {
            args.push(arg.replace("{source}", &source.to_string_lossy()));
        }
        let output = workdir.join(format!("{stem}.bin"));
        if self.spec.needs_compile {
            args.push(source.to_string_lossy().to_string());
            Ok(CompilePlan {
                program: tool.to_string(),
                args,
                output_path: Some(output.clone()),
                runtime_program: output.to_string_lossy().to_string(),
                runtime_args: self.spec.run_args.clone(),
            })
        } else {
            let mut run_args = vec![source.to_string_lossy().to_string()];
            run_args.extend(self.spec.run_args.clone());
            Ok(CompilePlan {
                program: tool.to_string(),
                args: Vec::new(),
                output_path: None,
                runtime_program: tool.to_string(),
                runtime_args: run_args,
            })
        }
    }
}
