use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("nieznany język: {0}")]
    UnknownLanguage(String),
    #[error("brak kompilatora/interpretera dla {language}: {tool}")]
    MissingToolchain { language: String, tool: String },
    #[error("błąd kompilacji: {0}")]
    CompileFailed(String),
    #[error("przekroczono limit czasu ({0} ms)")]
    Timeout(u64),
    #[error("przekroczono limit pamięci")]
    MemoryLimit,
    #[error("błąd wejścia/wyjścia: {0}")]
    Io(#[from] std::io::Error),
    #[error("błąd bazy danych: {0}")]
    Database(String),
    #[error("błąd serializacji: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("proces został anulowany")]
    Cancelled,
    #[error("{0}")]
    Other(String),
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_message_contains_ms() {
        let err = AppError::Timeout(500);
        assert!(err.to_string().contains("500"));
    }
}
