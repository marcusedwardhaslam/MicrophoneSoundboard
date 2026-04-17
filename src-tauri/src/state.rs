use std::sync::Mutex;
use crate::audio::AudioEngine;
use crate::config::{self, Config};

pub struct AppState {
    pub config: Mutex<Config>,
    pub audio: AudioEngine,
}

impl AppState {
    pub fn new(app: tauri::AppHandle) -> Self {
        let config = config::load();
        let audio = AudioEngine::spawn(&config, app);
        AppState {
            config: Mutex::new(config),
            audio,
        }
    }

    pub fn save_config(&self) {
        let config = self.config.lock().unwrap();
        config::save(&config);
    }
}
