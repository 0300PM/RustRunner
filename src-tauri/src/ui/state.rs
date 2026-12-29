use std::path::PathBuf;
use std::sync::Arc;

use crate::config::{config_path, Settings};
use crate::core::{AppError, AppResult};

pub struct AppState {
    pub settings: std::sync::Mutex<Settings>,
    pub settings_path: PathBuf,
}

impl AppState {
    pub fn new(_handle: &tauri::AppHandle) -> AppResult<Arc<Self>> {
        let path = config_path();
        let settings = Settings::load(&path);
        Ok(Arc::new(Self {
            settings: std::sync::Mutex::new(settings),
            settings_path: path,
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
