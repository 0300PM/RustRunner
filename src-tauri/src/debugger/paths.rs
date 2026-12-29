use serde::{Deserialize, Serialize};

use crate::runners::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugCapability {
    pub language: String,
    pub supported: bool,
    pub adapter: Option<String>,
    pub reason: String,
}

pub fn capability(language: Language) -> DebugCapability {
    match language {
        Language::Python => DebugCapability {
            language: language.id().to_string(),
            supported: true,
            adapter: Some("debugpy".to_string()),
            reason: "adapter DAP debugpy (wymaga pakietu debugpy w środowisku Pythona)".to_string(),
        },
        other if has_native_adapter(other) => {
            let adapter = resolve_adapter(other);
            match adapter {
                Some(cmd) => DebugCapability {
                    language: other.id().to_string(),
                    supported: true,
                    adapter: Some(cmd.program.clone()),
                    reason: format!("adapter DAP {} gotowy", cmd.label()),
                },
                None => DebugCapability {
                    language: other.id().to_string(),
                    supported: true,
                    adapter: Some(candidate_adapter_programs(other)[0].to_string()),
                    reason: format!(
                        "adapter DAP nie jest zainstalowany — wymagane narzędzie: {}",
                        candidate_adapter_programs(other).join(" lub ")
                    ),
                },
            }
        }
        _ => DebugCapability {
            language: language.id().to_string(),
            supported: false,
            adapter: None,
            reason: "brak adaptera DAP dla tego języka — debugger nie jest dostępny".to_string(),
        },
    }
}

pub fn debug_adapter_command(language: Language) -> Option<Vec<String>> {
    match language {
        Language::Python => Some(vec!["-m".to_string(), "debugpy.adapter".to_string()]),
        _ => None,
    }
}

pub fn candidate_adapter_programs(language: Language) -> Vec<&'static str> {
    match language {
        Language::C | Language::Cpp | Language::Rust => vec!["lldb-dap", "lldb-vscode"],
        Language::Go => vec!["dlv"],
        _ => Vec::new(),
    }
}

pub fn adapter_args(language: Language) -> Vec<String> {
    match language {
        Language::Go => vec!["dap".to_string()],
        _ => Vec::new(),
    }
}

pub fn resolve_adapter(language: Language) -> Option<crate::debugger::dap::AdapterCommand> {
    let args = adapter_args(language);
    for candidate in candidate_adapter_programs(language) {
        if crate::runners::resolve_tool(language, &Default::default(), &[candidate]).is_some() {
            return Some(crate::debugger::dap::AdapterCommand {
                program: candidate.to_string(),
                args: args.clone(),
            });
        }
    }
    None
}

pub fn has_native_adapter(language: Language) -> bool {
    !candidate_adapter_programs(language).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_adapter_candidates_per_language() {
        assert_eq!(
            candidate_adapter_programs(Language::C),
            vec!["lldb-dap", "lldb-vscode"]
        );
        assert_eq!(candidate_adapter_programs(Language::Go), vec!["dlv"]);
        assert!(candidate_adapter_programs(Language::Ruby).is_empty());
        assert!(!has_native_adapter(Language::Ruby));
    }

    #[test]
    fn go_adapter_runs_dap_subcommand() {
        assert_eq!(adapter_args(Language::Go), vec!["dap".to_string()]);
        assert!(adapter_args(Language::C).is_empty());
    }

    #[test]
    fn resolve_adapter_is_none_when_tool_missing() {
        if crate::runners::resolve_tool(Language::C, &Default::default(), &["lldb-dap"]).is_some() {
            return;
        }
        assert!(resolve_adapter(Language::C).is_none());
    }

    #[test]
    fn python_has_adapter() {
        let cap = capability(Language::Python);
        assert!(cap.supported);
        assert_eq!(cap.adapter.as_deref(), Some("debugpy"));
        assert!(debug_adapter_command(Language::Python).is_some());
    }

    #[test]
    fn rust_uses_lldb_adapter() {
        let cap = capability(Language::Rust);
        assert!(cap.supported);
        assert_eq!(cap.adapter.as_deref(), Some("lldb-dap"));
        assert!(!cap.reason.is_empty());
    }

    #[test]
    fn ruby_reports_missing_adapter() {
        let cap = capability(Language::Ruby);
        assert!(!cap.supported);
        assert!(cap.reason.contains("brak adaptera"));
        assert!(debug_adapter_command(Language::Ruby).is_none());
    }

    #[test]
    fn every_language_returns_a_capability() {
        for language in Language::all() {
            let cap = capability(*language);
            assert_eq!(cap.language, language.id());
            assert!(!cap.reason.is_empty());
        }
    }
}
