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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_has_adapter() {
        let cap = capability(Language::Python);
        assert!(cap.supported);
        assert_eq!(cap.adapter.as_deref(), Some("debugpy"));
        assert!(debug_adapter_command(Language::Python).is_some());
    }

    #[test]
    fn other_languages_report_missing_adapter() {
        let cap = capability(Language::Rust);
        assert!(!cap.supported);
        assert!(cap.reason.contains("brak adaptera"));
        assert!(debug_adapter_command(Language::Rust).is_none());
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
