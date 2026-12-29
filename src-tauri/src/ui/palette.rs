use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PaletteCommand {
    pub id: String,
    pub label: String,
    pub hint: String,
}

pub fn builtin_commands() -> Vec<PaletteCommand> {
    vec![
        cmd("run", "Uruchom kod", "F5"),
        cmd("build", "Zbuduj kod", "Ctrl+B"),
        cmd("benchmark", "Uruchom benchmark", "Ctrl+Shift+B"),
        cmd("stop", "Zatrzymaj proces", "Esc"),
        cmd("save", "Zapisz plik", "Ctrl+S"),
        cmd("open-file", "Otwórz plik", "Ctrl+O"),
        cmd("open-project", "Otwórz katalog projektu", "Ctrl+Shift+O"),
        cmd("tests", "Uruchom testy", "Ctrl+T"),
        cmd("analysis", "Analizuj kod", "Ctrl+Shift+A"),
        cmd("settings", "Ustawienia", "Ctrl+,"),
        cmd("history", "Historia uruchomień", ""),
        cmd("clear-console", "Wyczyść konsolę", ""),
        cmd("new-tab", "Nowa zakładka", "Ctrl+N"),
    ]
}

fn cmd(id: &str, label: &str, hint: &str) -> PaletteCommand {
    PaletteCommand {
        id: id.to_string(),
        label: label.to_string(),
        hint: hint.to_string(),
    }
}

pub fn filter_commands(commands: &[PaletteCommand], query: &str) -> Vec<PaletteCommand> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return commands.to_vec();
    }
    commands
        .iter()
        .filter(|c| {
            c.label.to_lowercase().contains(&q)
                || c.id.to_lowercase().contains(&q)
                || c.hint.to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_commands_are_unique() {
        let commands = builtin_commands();
        let mut ids: Vec<&str> = commands.iter().map(|c| c.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), commands.len());
    }

    #[test]
    fn filter_matches_label_and_id() {
        let commands = builtin_commands();
        let by_label = filter_commands(&commands, "benchmark");
        assert!(by_label.iter().any(|c| c.id == "benchmark"));
        let by_id = filter_commands(&commands, "settings");
        assert_eq!(by_id.len(), 1);
    }

    #[test]
    fn empty_query_returns_everything() {
        let commands = builtin_commands();
        assert_eq!(filter_commands(&commands, "  ").len(), commands.len());
    }
}
