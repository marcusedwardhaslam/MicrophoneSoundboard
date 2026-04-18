use tauri::State;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use crate::state::AppState;
use crate::config::{Button, Page};
use crate::audio::{AudioDevice, list_input_devices, list_output_devices};
use crate::audio::{check_virtual_device_installed, setup_linux_virtual_device};
use crate::audio::AudioCommand;

#[tauri::command]
pub fn get_config(state: State<AppState>) -> crate::config::Config {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn add_page(state: State<AppState>, name: String) {
    let mut config = state.config.lock().unwrap();
    config.pages.push(Page::new(&name));
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn rename_page(state: State<AppState>, page_id: String, name: String) {
    let mut config = state.config.lock().unwrap();
    if let Some(page) = config.pages.iter_mut().find(|p| p.id == page_id) {
        page.name = name;
    }
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn delete_page(state: State<AppState>, page_id: String) {
    let mut config = state.config.lock().unwrap();
    config.pages.retain(|p| p.id != page_id);
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn add_button(state: State<AppState>, page_id: String, label: String, file_path: String) {
    let mut config = state.config.lock().unwrap();
    if let Some(page) = config.pages.iter_mut().find(|p| p.id == page_id) {
        page.buttons.push(Button::new(&label, &file_path));
    }
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn update_button(state: State<AppState>, page_id: String, button: Button) {
    let mut config = state.config.lock().unwrap();
    if let Some(page) = config.pages.iter_mut().find(|p| p.id == page_id) {
        if let Some(b) = page.buttons.iter_mut().find(|b| b.id == button.id) {
            *b = button;
        }
    }
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn delete_button(state: State<AppState>, page_id: String, button_id: String) {
    let mut config = state.config.lock().unwrap();
    if let Some(page) = config.pages.iter_mut().find(|p| p.id == page_id) {
        page.buttons.retain(|b| b.id != button_id);
    }
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_mic_level(state: State<AppState>, level: f32) {
    let clamped = level.clamp(0.0, 1.0);
    state.audio.send(AudioCommand::SetMicLevel(clamped));
    let mut config = state.config.lock().unwrap();
    config.mic_level = clamped;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_duck_factor(state: State<AppState>, factor: f32) {
    let clamped = factor.clamp(0.0, 1.0);
    state.audio.send(AudioCommand::SetDuckFactor(clamped));
    let mut config = state.config.lock().unwrap();
    config.duck_factor = clamped;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_master_level(state: State<AppState>, level: f32) {
    let clamped = level.clamp(0.0, 1.0);
    state.audio.send(AudioCommand::SetMasterLevel(clamped));
    let mut config = state.config.lock().unwrap();
    config.master_level = clamped;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_monitor_volume(state: State<AppState>, level: f32) {
    let clamped = level.clamp(0.0, 1.0);
    state.audio.send(AudioCommand::SetMonitorVolume(clamped));
    let mut config = state.config.lock().unwrap();
    config.monitor_volume = clamped;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_monitor_device(state: State<AppState>, name: String) {
    state.audio.send(AudioCommand::SetMonitorDevice(name.clone()));
    let mut config = state.config.lock().unwrap();
    config.selected_monitor_device = name;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_input_device(state: State<AppState>, name: String) {
    state.audio.send(AudioCommand::SetInputDevice(name.clone()));
    let mut config = state.config.lock().unwrap();
    config.selected_input_device = name;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_output_device(state: State<AppState>, name: String) {
    state.audio.send(AudioCommand::SetOutputDevice(name.clone()));
    let mut config = state.config.lock().unwrap();
    config.selected_output_device = name;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn get_input_devices() -> Vec<AudioDevice> {
    list_input_devices()
}

#[tauri::command]
pub fn get_output_devices() -> Vec<AudioDevice> {
    list_output_devices()
}

#[tauri::command]
pub fn check_virtual_device() -> bool {
    check_virtual_device_installed()
}

#[tauri::command]
pub fn setup_linux_device() -> Result<(), String> {
    setup_linux_virtual_device()
}

#[tauri::command]
pub fn trigger_sound(state: State<AppState>, file_path: String, volume: f32) {
    state.audio.send(AudioCommand::TriggerSound { file_path, volume });
}

#[tauri::command]
pub fn set_mic_muted(state: State<AppState>, muted: bool) {
    state.audio.send(AudioCommand::SetMicMuted(muted));
}

#[tauri::command]
pub fn register_hotkey(
    app: tauri::AppHandle,
    hotkey: String,
    file_path: String,
    volume: f32,
    state: State<AppState>,
) -> Result<(), String> {
    let audio_sender = state.audio.sender.clone();
    app.global_shortcut()
        .on_shortcut(hotkey.as_str(), move |_app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                audio_sender
                    .send(AudioCommand::TriggerSound {
                        file_path: file_path.clone(),
                        volume,
                    })
                    .ok();
            }
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn unregister_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<(), String> {
    app.global_shortcut()
        .unregister(hotkey.as_str())
        .map_err(|e| e.to_string())
}
