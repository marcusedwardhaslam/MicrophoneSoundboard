use std::sync::Mutex;
use crate::config::{self, Config};

pub struct AppState {
    pub config: Mutex<Config>,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            config: Mutex::new(config::load()),
        }
    }

    pub fn save_config(&self) {
        let config = self.config.lock().unwrap();
        config::save(&config);
    }
}
