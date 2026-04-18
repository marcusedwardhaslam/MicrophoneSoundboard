use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub selected_input_device: String,
    pub selected_output_device: String,
    pub selected_monitor_device: String,
    pub mic_level: f32,
    pub duck_factor: f32,
    pub master_level: f32,
    pub monitor_volume: f32,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub buttons: Vec<Button>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Button {
    pub id: String,
    pub label: String,
    pub file_path: String,
    pub volume: f32,
    pub hotkey: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            selected_input_device: String::new(),
            selected_output_device: String::new(),
            selected_monitor_device: String::new(),
            mic_level: 0.8,
            duck_factor: 0.2,
            master_level: 1.0,
            monitor_volume: 0.8,
            pages: vec![Page {
                id: Uuid::new_v4().to_string(),
                name: "Page 1".to_string(),
                buttons: vec![],
            }],
        }
    }
}

impl Default for Page {
    fn default() -> Self {
        Page::new("")
    }
}

impl Default for Button {
    fn default() -> Self {
        Button::new("", "")
    }
}

impl Page {
    pub fn new(name: &str) -> Self {
        Page {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            buttons: vec![],
        }
    }
}

impl Button {
    pub fn new(label: &str, file_path: &str) -> Self {
        Button {
            id: Uuid::new_v4().to_string(),
            label: label.to_string(),
            file_path: file_path.to_string(),
            volume: 0.8,
            hotkey: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_one_page() {
        let config = Config::default();
        assert_eq!(config.pages.len(), 1);
        assert_eq!(config.pages[0].name, "Page 1");
    }

    #[test]
    fn default_config_levels_are_valid() {
        let config = Config::default();
        assert_eq!(config.mic_level, 0.8);
        assert_eq!(config.duck_factor, 0.2);
        assert_eq!(config.master_level, 1.0);
    }

    #[test]
    fn button_new_sets_defaults() {
        let btn = Button::new("Fart", "/path/to/fart.mp3");
        assert_eq!(btn.label, "Fart");
        assert_eq!(btn.volume, 0.8);
        assert!(btn.hotkey.is_none());
        assert!(!btn.id.is_empty());
    }

    #[test]
    fn config_roundtrip_json() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let restored: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.pages.len(), 1);
        assert_eq!(restored.mic_level, config.mic_level);
    }
}
