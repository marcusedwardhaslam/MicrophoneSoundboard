pub mod types;
pub use types::{Button, Config, Page};

use std::fs;
use std::path::PathBuf;

pub fn config_path() -> PathBuf {
    let base = dirs::config_dir().expect("no config dir");
    base.join("MicrophoneSoundboard").join("config.json")
}

pub fn load() -> Config {
    let path = config_path();
    if path.exists() {
        let data = fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        Config::default()
    }
}

pub fn save(config: &Config) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    let json = serde_json::to_string_pretty(config).unwrap();
    fs::write(&path, json).ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn save_and_load_roundtrip() {
        let tmp = env::temp_dir().join("soundboard_test_config.json");
        let config = Config::default();
        let json = serde_json::to_string_pretty(&config).unwrap();
        fs::write(&tmp, &json).unwrap();
        let loaded: Config = serde_json::from_str(&fs::read_to_string(&tmp).unwrap()).unwrap();
        assert_eq!(loaded.mic_level, config.mic_level);
        fs::remove_file(tmp).ok();
    }
}
