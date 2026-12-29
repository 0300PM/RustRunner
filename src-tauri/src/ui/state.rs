use std::path::PathBuf;
use std::sync::Arc;

use crate::config::{config_path, Settings};
use crate::core::{AppError, AppResult};
use crate::database::{database_path, Database};
use crate::process::ProcessRegistry;

pub struct AppState {
    pub settings: std::sync::Mutex<Settings>,
    pub settings_path: PathBuf,
    pub database: Database,
    pub registry: Arc<ProcessRegistry>,
    pub debug_session: std::sync::Arc<tokio::sync::Mutex<Option<crate::debugger::native::AnySession>>>,
}

impl AppState {
    pub fn new(_handle: &tauri::AppHandle) -> AppResult<Arc<Self>> {
        let path = config_path();
        let settings = Settings::load(&path);
        let database = Database::open(&database_path())?;
        Ok(Arc::new(Self {
            settings: std::sync::Mutex::new(settings),
            settings_path: path,
            database,
            registry: ProcessRegistry::new(),
            debug_session: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
        }))
    }

    pub fn settings(&self) -> Settings {
        self.settings
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn update_settings(&self, settings: Settings) -> AppResult<()> {
        settings
            .save(&self.settings_path)
            .map_err(AppError::Other)?;
        *self
            .settings
            .lock()
            .map_err(|_| AppError::Other("nie udało się zapisać ustawień".into()))? = settings;
        Ok(())
    }
}
