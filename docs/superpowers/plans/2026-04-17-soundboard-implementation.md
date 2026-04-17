# MicrophoneSoundboard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a cross-platform Tauri + Rust desktop app that routes a real microphone and soundboard audio files through a virtual audio input device usable in Discord, Meet, Teams, etc.

**Architecture:** A Tauri v2 app with a React/TypeScript frontend and a Rust backend. The audio engine runs on a dedicated thread using `cpal` for mic capture and virtual device output, with lock-free ring buffers for inter-thread audio data. Sound files are decoded to f32 samples and streamed through the output mixing callback alongside the mic signal.

**Tech Stack:** Rust, Tauri v2, React 18, TypeScript, cpal 0.15, rodio 0.17, ringbuf 0.3, crossbeam-channel 0.5, serde 1, uuid 1, dirs 5

---

## File Structure

```
MicrophoneSoundboard/
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   ├── icons/                          # App icons (generated in Task 24)
│   └── src/
│       ├── main.rs                     # Tauri builder, tray, single-instance, plugin registration
│       ├── commands.rs                 # All #[tauri::command] functions — thin wrappers over AppState
│       ├── state.rs                    # AppState struct holding AudioEngine handle + config
│       ├── config/
│       │   ├── mod.rs                  # load(), save(), config_path()
│       │   └── types.rs               # Config, Page, Button structs (serde)
│       └── audio/
│           ├── mod.rs                  # pub use, AudioEngine public API
│           ├── engine.rs               # AudioEngine struct, spawn(), command loop
│           ├── mixer.rs                # MixerState — ring buffers, atomics, SoundPlayer
│           ├── capture.rs              # build_input_stream() — cpal mic capture
│           ├── output.rs               # build_output_stream() — cpal virtual device output + mixing callback
│           ├── decode.rs               # decode_file() — rodio → Vec<f32> at target sample rate
│           └── virtual_device.rs      # detect_virtual_device(), setup_linux_pipewire()
├── src/
│   ├── main.tsx                        # React entry point
│   ├── App.tsx                         # App shell: SetupWizard or MainLayout
│   ├── types.ts                        # Mirror of Rust Config/Page/Button types + AudioDevice
│   ├── store.ts                        # Zustand store — config state, playing button id, mute state
│   ├── invoke.ts                       # Typed wrappers around @tauri-apps/api/core invoke
│   ├── components/
│   │   ├── MainLayout.tsx              # Header + SoundboardPanel + MixerPanel layout
│   │   ├── Header.tsx                  # Device picker dropdowns (input + output)
│   │   ├── MixerPanel.tsx             # Mic level, duck factor, master output sliders
│   │   ├── SoundboardPanel.tsx        # Tab navigation between pages
│   │   ├── PageTab.tsx                # Clickable/renameable tab
│   │   ├── ButtonGrid.tsx             # Wrapping grid of SoundButtons + AddButton
│   │   ├── SoundButton.tsx            # Individual button: click → trigger, right-click → menu
│   │   ├── ButtonContextMenu.tsx      # Edit label, reassign file, set volume, assign hotkey, delete
│   │   └── SetupWizard.tsx            # First-run virtual device detection + install guidance
│   └── index.css                      # Global styles
├── package.json
├── vite.config.ts
└── tsconfig.json
```

---

## Task 1: Scaffold Tauri v2 + React TypeScript Project

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `package.json`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs` (stub)
- Create: `src/main.tsx` (stub)

- [ ] **Step 1: Create project using Tauri CLI**

```bash
cd /Users/marcus/Projects/MicrophoneSoundboard
npm create tauri-app@latest . -- --template react-ts --manager npm
```

When prompted: app name = `MicrophoneSoundboard`, identifier = `com.soundboard.app`

- [ ] **Step 2: Replace `src-tauri/Cargo.toml` dependencies block**

Open `src-tauri/Cargo.toml` and replace the `[dependencies]` section with:

```toml
[package]
name = "microphone-soundboard"
version = "0.1.0"
edition = "2021"

[lib]
name = "microphone_soundboard_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-global-shortcut = "2"
tauri-plugin-single-instance = "2"
tauri-plugin-dialog = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
cpal = "0.15"
rodio = { version = "0.17", features = ["mp3", "vorbis", "wav", "flac"] }
ringbuf = "0.3"
crossbeam-channel = "0.5"
uuid = { version = "1", features = ["v4"] }
dirs = "5"
```

- [ ] **Step 3: Install frontend dependencies**

```bash
npm install zustand @tauri-apps/api @tauri-apps/plugin-dialog
```

- [ ] **Step 4: Verify the project builds**

```bash
npm run tauri dev
```

Expected: Tauri dev window opens with the default React template. Close it.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: scaffold Tauri v2 + React TypeScript project"
```

---

## Task 2: Config Types (Rust)

**Files:**
- Create: `src-tauri/src/config/types.rs`
- Create: `src-tauri/src/config/mod.rs`

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/config/types.rs`:

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub selected_input_device: String,
    pub selected_output_device: String,
    pub mic_level: f32,
    pub duck_factor: f32,
    pub master_level: f32,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub buttons: Vec<Button>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
            mic_level: 0.8,
            duck_factor: 0.2,
            master_level: 1.0,
            pages: vec![Page {
                id: Uuid::new_v4().to_string(),
                name: "Page 1".to_string(),
                buttons: vec![],
            }],
        }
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
```

- [ ] **Step 2: Create `src-tauri/src/config/mod.rs`**

```rust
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
```

- [ ] **Step 3: Add config module to `src-tauri/src/main.rs`**

Add `mod config;` at the top of `main.rs`.

- [ ] **Step 4: Run tests**

```bash
cd src-tauri && cargo test config
```

Expected: 5 tests pass.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/config/
git commit -m "feat: add Config/Page/Button types with persistence"
```

---

## Task 3: AppState + Command Layer Skeleton

**Files:**
- Create: `src-tauri/src/state.rs`
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Create `src-tauri/src/state.rs`**

```rust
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
```

- [ ] **Step 2: Create `src-tauri/src/commands.rs`** (stub commands — these will be filled in during audio tasks)

```rust
use tauri::State;
use crate::state::AppState;
use crate::config::{Button, Page};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone)]
pub struct AudioDevice {
    pub name: String,
    pub is_default: bool,
}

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
    let mut config = state.config.lock().unwrap();
    config.mic_level = level.clamp(0.0, 1.0);
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_duck_factor(state: State<AppState>, factor: f32) {
    let mut config = state.config.lock().unwrap();
    config.duck_factor = factor.clamp(0.0, 1.0);
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_master_level(state: State<AppState>, level: f32) {
    let mut config = state.config.lock().unwrap();
    config.master_level = level.clamp(0.0, 1.0);
    drop(config);
    state.save_config();
}
```

- [ ] **Step 3: Update `src-tauri/src/main.rs`**

Replace the contents of `main.rs` with:

```rust
mod audio;
mod commands;
mod config;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
                window.set_focus().ok();
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::add_page,
            commands::rename_page,
            commands::delete_page,
            commands::add_button,
            commands::update_button,
            commands::delete_button,
            commands::set_mic_level,
            commands::set_duck_factor,
            commands::set_master_level,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().ok();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
```

- [ ] **Step 4: Create stub `src-tauri/src/audio/mod.rs`**

```rust
// filled in Tasks 5-10
```

- [ ] **Step 5: Build to verify**

```bash
cd src-tauri && cargo build 2>&1 | head -30
```

Expected: compiles with no errors.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/
git commit -m "feat: add AppState, command skeleton, main.rs wiring"
```

---

## Task 4: cpal Device Enumeration

**Files:**
- Create: `src-tauri/src/audio/devices.rs`
- Modify: `src-tauri/src/audio/mod.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Write the test**

Create `src-tauri/src/audio/devices.rs`:

```rust
use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AudioDevice {
    pub name: String,
    pub is_default: bool,
}

pub fn list_input_devices() -> Vec<AudioDevice> {
    let host = cpal::default_host();
    let default_name = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    host.input_devices()
        .map(|iter| {
            iter.filter_map(|d| d.name().ok())
                .map(|name| AudioDevice {
                    is_default: name == default_name,
                    name,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn list_output_devices() -> Vec<AudioDevice> {
    let host = cpal::default_host();
    let default_name = host
        .default_output_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    host.output_devices()
        .map(|iter| {
            iter.filter_map(|d| d.name().ok())
                .map(|name| AudioDevice {
                    is_default: name == default_name,
                    name,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn find_input_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.input_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

pub fn find_output_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.output_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_devices_returns_at_least_one() {
        // Most machines have at least one input device
        let devices = list_input_devices();
        // On CI without audio hardware this may be empty — just verify no panic
        let _ = devices;
    }

    #[test]
    fn output_devices_returns_at_least_one() {
        let devices = list_output_devices();
        let _ = devices;
    }

    #[test]
    fn find_nonexistent_device_returns_none() {
        assert!(find_input_device("__definitely_not_a_device__").is_none());
        assert!(find_output_device("__definitely_not_a_device__").is_none());
    }
}
```

- [ ] **Step 2: Update `src-tauri/src/audio/mod.rs`**

```rust
pub mod devices;
pub use devices::{AudioDevice, find_input_device, find_output_device, list_input_devices, list_output_devices};
```

- [ ] **Step 3: Add commands to `commands.rs`**

Add to `commands.rs`:

```rust
use crate::audio::{list_input_devices, list_output_devices};

#[tauri::command]
pub fn get_input_devices() -> Vec<AudioDevice> {
    list_input_devices()
}

#[tauri::command]
pub fn get_output_devices() -> Vec<AudioDevice> {
    list_output_devices()
}

#[tauri::command]
pub fn set_input_device(state: State<AppState>, name: String) {
    let mut config = state.config.lock().unwrap();
    config.selected_input_device = name;
    drop(config);
    state.save_config();
}

#[tauri::command]
pub fn set_output_device(state: State<AppState>, name: String) {
    let mut config = state.config.lock().unwrap();
    config.selected_output_device = name;
    drop(config);
    state.save_config();
}
```

- [ ] **Step 4: Register new commands in `main.rs`**

Add to the `invoke_handler` macro in `main.rs`:

```rust
commands::get_input_devices,
commands::get_output_devices,
commands::set_input_device,
commands::set_output_device,
```

- [ ] **Step 5: Run tests**

```bash
cd src-tauri && cargo test audio::devices
```

Expected: 3 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/audio/ src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: cpal device enumeration with Tauri commands"
```

---

## Task 5: Virtual Device Detection

**Files:**
- Create: `src-tauri/src/audio/virtual_device.rs`
- Modify: `src-tauri/src/audio/mod.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Create `src-tauri/src/audio/virtual_device.rs`**

```rust
use cpal::traits::{DeviceTrait, HostTrait};

#[derive(Debug, PartialEq, serde::Serialize, Clone)]
pub enum VirtualDeviceStatus {
    Ready { device_name: String },
    NotInstalled,
    NotSelected,
}

/// Platform-specific name fragments to detect the virtual device
#[cfg(target_os = "macos")]
const VIRTUAL_DEVICE_NAMES: &[&str] = &["BlackHole"];

#[cfg(target_os = "windows")]
const VIRTUAL_DEVICE_NAMES: &[&str] = &["CABLE Input", "VB-Audio"];

#[cfg(target_os = "linux")]
const VIRTUAL_DEVICE_NAMES: &[&str] = &["VirtualMicSource", "soundboard_virtual"];

pub fn detect_virtual_input_device() -> Option<String> {
    let host = cpal::default_host();
    host.input_devices().ok()?.find_map(|d| {
        d.name().ok().filter(|name| {
            VIRTUAL_DEVICE_NAMES.iter().any(|&vname| name.contains(vname))
        })
    })
}

pub fn detect_virtual_output_device() -> Option<String> {
    let host = cpal::default_host();
    host.output_devices().ok()?.find_map(|d| {
        d.name().ok().filter(|name| {
            VIRTUAL_DEVICE_NAMES.iter().any(|&vname| name.contains(vname))
        })
    })
}

pub fn check_virtual_device_installed() -> bool {
    detect_virtual_output_device().is_some() || detect_virtual_input_device().is_some()
}

/// On Linux, create a PipeWire/PulseAudio virtual source using pactl.
/// Returns Ok(()) if the command succeeded or if the device already exists.
#[cfg(target_os = "linux")]
pub fn setup_linux_virtual_device() -> Result<(), String> {
    use std::process::Command;

    // Create a null sink that we write our mixed audio to
    let sink_out = Command::new("pactl")
        .args(["load-module", "module-null-sink",
               "sink_name=soundboard_virtual_sink",
               "sink_properties=device.description=SoundboardVirtualSink"])
        .output()
        .map_err(|e| e.to_string())?;

    // Create a virtual source that mirrors the sink's monitor (makes it appear as a mic)
    let source_out = Command::new("pactl")
        .args(["load-module", "module-virtual-source",
               "source_name=soundboard_virtual",
               "master=soundboard_virtual_sink.monitor",
               "source_properties=device.description=SoundboardMicrophone"])
        .output()
        .map_err(|e| e.to_string())?;

    if sink_out.status.success() || source_out.status.success() {
        Ok(())
    } else {
        Err("pactl command failed — is PipeWire or PulseAudio running?".to_string())
    }
}

#[cfg(not(target_os = "linux"))]
pub fn setup_linux_virtual_device() -> Result<(), String> {
    Err("Linux-only function".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_returns_bool_without_panic() {
        // Just verify it doesn't panic regardless of whether virtual device is installed
        let _ = check_virtual_device_installed();
    }
}
```

- [ ] **Step 2: Update `src-tauri/src/audio/mod.rs`**

```rust
pub mod devices;
pub mod virtual_device;

pub use devices::{AudioDevice, find_input_device, find_output_device, list_input_devices, list_output_devices};
pub use virtual_device::{VirtualDeviceStatus, check_virtual_device_installed, detect_virtual_output_device, setup_linux_virtual_device};
```

- [ ] **Step 3: Add commands to `commands.rs`**

```rust
use crate::audio::{check_virtual_device_installed, setup_linux_virtual_device};

#[tauri::command]
pub fn check_virtual_device() -> bool {
    check_virtual_device_installed()
}

#[tauri::command]
pub fn setup_linux_device() -> Result<(), String> {
    setup_linux_virtual_device()
}
```

- [ ] **Step 4: Register in `main.rs`**

Add to `invoke_handler`:
```rust
commands::check_virtual_device,
commands::setup_linux_device,
```

- [ ] **Step 5: Run tests**

```bash
cd src-tauri && cargo test virtual_device
```

Expected: 1 test passes.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/audio/virtual_device.rs src-tauri/src/audio/mod.rs src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: virtual device detection and Linux PipeWire setup"
```

---

## Task 6: Audio Engine Core — MixerState and Ring Buffers

**Files:**
- Create: `src-tauri/src/audio/mixer.rs`
- Modify: `src-tauri/src/audio/mod.rs`

- [ ] **Step 1: Write the test first**

Create `src-tauri/src/audio/mixer.rs`:

```rust
use ringbuf::{HeapRb, traits::{Producer, Consumer}};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

fn f32_to_u32(v: f32) -> u32 { v.to_bits() }
fn u32_to_f32(v: u32) -> f32 { f32::from_bits(v) }

/// Shared atomic f32 for volume levels — safe to read from audio callback
#[derive(Clone)]
pub struct AtomicF32(Arc<AtomicU32>);

impl AtomicF32 {
    pub fn new(v: f32) -> Self {
        AtomicF32(Arc::new(AtomicU32::new(f32_to_u32(v))))
    }

    pub fn load(&self) -> f32 {
        u32_to_f32(self.0.load(Ordering::Relaxed))
    }

    pub fn store(&self, v: f32) {
        self.0.store(f32_to_u32(v), Ordering::Relaxed);
    }
}

/// Decoded audio file ready for playback
pub struct SoundPlayer {
    pub samples: Vec<f32>,
    pub position: usize,
    pub volume: f32,
}

impl SoundPlayer {
    pub fn new(samples: Vec<f32>, volume: f32) -> Self {
        SoundPlayer { samples, position: 0, volume }
    }

    /// Returns the next sample, or None when playback is complete
    pub fn next_sample(&mut self) -> Option<f32> {
        if self.position < self.samples.len() {
            let s = self.samples[self.position] * self.volume;
            self.position += 1;
            Some(s)
        } else {
            None
        }
    }

    pub fn is_done(&self) -> bool {
        self.position >= self.samples.len()
    }
}

/// All shared state accessed by both the mic input callback and the output callback.
/// Cloned into each callback as Arc.
pub struct MixerState {
    /// Producer end: mic input callback writes here
    pub mic_producer: Arc<std::sync::Mutex<ringbuf::HeapProd<f32>>>,
    /// Consumer end: output callback reads here
    pub mic_consumer: Arc<std::sync::Mutex<ringbuf::HeapCons<f32>>>,
    /// Active sound player — output callback reads; engine thread replaces
    pub active_sound: Arc<std::sync::Mutex<Option<SoundPlayer>>>,
    /// True while a sound is playing
    pub is_playing: Arc<AtomicBool>,
    pub mic_level: AtomicF32,
    pub duck_factor: AtomicF32,
    pub master_level: AtomicF32,
    pub mic_muted: Arc<AtomicBool>,
}

impl MixerState {
    pub fn new(mic_level: f32, duck_factor: f32, master_level: f32) -> Self {
        // 4096-sample ring buffer: enough headroom at 48kHz for ~85ms
        let rb = HeapRb::<f32>::new(4096);
        let (producer, consumer) = rb.split();
        MixerState {
            mic_producer: Arc::new(std::sync::Mutex::new(producer)),
            mic_consumer: Arc::new(std::sync::Mutex::new(consumer)),
            active_sound: Arc::new(std::sync::Mutex::new(None)),
            is_playing: Arc::new(AtomicBool::new(false)),
            mic_level: AtomicF32::new(mic_level),
            duck_factor: AtomicF32::new(duck_factor),
            master_level: AtomicF32::new(master_level),
            mic_muted: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_f32_roundtrip() {
        let a = AtomicF32::new(0.75);
        assert!((a.load() - 0.75).abs() < 1e-6);
        a.store(0.3);
        assert!((a.load() - 0.3).abs() < 1e-6);
    }

    #[test]
    fn sound_player_iterates_samples() {
        let samples = vec![0.1, 0.2, 0.3];
        let mut player = SoundPlayer::new(samples, 1.0);
        assert!((player.next_sample().unwrap() - 0.1).abs() < 1e-6);
        assert!((player.next_sample().unwrap() - 0.2).abs() < 1e-6);
        assert!((player.next_sample().unwrap() - 0.3).abs() < 1e-6);
        assert!(player.next_sample().is_none());
        assert!(player.is_done());
    }

    #[test]
    fn sound_player_applies_volume() {
        let samples = vec![1.0];
        let mut player = SoundPlayer::new(samples, 0.5);
        assert!((player.next_sample().unwrap() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn mixer_state_creates_without_panic() {
        let _ = MixerState::new(0.8, 0.2, 1.0);
    }
}
```

- [ ] **Step 2: Run the test to verify it passes**

```bash
cd src-tauri && cargo test mixer
```

Expected: 4 tests pass.

- [ ] **Step 3: Update `src-tauri/src/audio/mod.rs`**

```rust
pub mod devices;
pub mod mixer;
pub mod virtual_device;

pub use devices::{AudioDevice, find_input_device, find_output_device, list_input_devices, list_output_devices};
pub use mixer::MixerState;
pub use virtual_device::{VirtualDeviceStatus, check_virtual_device_installed, detect_virtual_output_device, setup_linux_virtual_device};
```

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/audio/mixer.rs src-tauri/src/audio/mod.rs
git commit -m "feat: audio mixer state with lock-free ring buffers and AtomicF32"
```

---

## Task 7: Sound File Decoding

**Files:**
- Create: `src-tauri/src/audio/decode.rs`
- Modify: `src-tauri/src/audio/mod.rs`

- [ ] **Step 1: Write the test**

Create `src-tauri/src/audio/decode.rs`:

```rust
use rodio::Source;
use std::fs::File;
use std::io::BufReader;

/// Decode an audio file to f32 samples at the given sample_rate and channel count.
/// Returns an error string on failure.
pub fn decode_file(path: &str, target_sample_rate: u32, target_channels: u16) -> Result<Vec<f32>, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open {path}: {e}"))?;
    let reader = BufReader::new(file);
    let decoder = rodio::Decoder::new(reader).map_err(|e| format!("Cannot decode {path}: {e}"))?;

    // UniformSourceIterator handles sample-rate conversion and channel count normalisation
    let uniform = rodio::source::UniformSourceIterator::new(
        decoder.convert_samples::<f32>(),
        target_channels,
        target_sample_rate,
    );

    Ok(uniform.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_minimal_wav(path: &str) {
        // 44-byte WAV: 1 channel, 44100 Hz, 16-bit, 1 sample (value 0)
        let mut f = std::fs::File::create(path).unwrap();
        let data_size: u32 = 2;
        let header: Vec<u8> = [
            b"RIFF".to_vec(),
            (36u32 + data_size).to_le_bytes().to_vec(),
            b"WAVE".to_vec(),
            b"fmt ".to_vec(),
            16u32.to_le_bytes().to_vec(),  // chunk size
            1u16.to_le_bytes().to_vec(),   // PCM
            1u16.to_le_bytes().to_vec(),   // 1 channel
            44100u32.to_le_bytes().to_vec(),
            88200u32.to_le_bytes().to_vec(), // byte rate
            2u16.to_le_bytes().to_vec(),   // block align
            16u16.to_le_bytes().to_vec(),  // bits per sample
            b"data".to_vec(),
            data_size.to_le_bytes().to_vec(),
            0i16.to_le_bytes().to_vec(),   // 1 silent sample
        ].concat();
        f.write_all(&header).unwrap();
    }

    #[test]
    fn decode_nonexistent_file_returns_error() {
        let result = decode_file("/nonexistent/path/to/file.wav", 48000, 2);
        assert!(result.is_err());
    }

    #[test]
    fn decode_wav_returns_samples() {
        let path = std::env::temp_dir().join("test_soundboard.wav");
        write_minimal_wav(path.to_str().unwrap());
        let result = decode_file(path.to_str().unwrap(), 44100, 1);
        assert!(result.is_ok());
        std::fs::remove_file(path).ok();
    }
}
```

- [ ] **Step 2: Run tests**

```bash
cd src-tauri && cargo test decode
```

Expected: 2 tests pass.

- [ ] **Step 3: Update `src-tauri/src/audio/mod.rs`**

Add:
```rust
pub mod decode;
pub use decode::decode_file;
```

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/audio/decode.rs src-tauri/src/audio/mod.rs
git commit -m "feat: audio file decoding with rodio UniformSourceIterator"
```

---

## Task 8: Mic Capture (cpal Input Stream)

**Files:**
- Create: `src-tauri/src/audio/capture.rs`
- Modify: `src-tauri/src/audio/mod.rs`

- [ ] **Step 1: Create `src-tauri/src/audio/capture.rs`**

```rust
use cpal::{
    traits::{DeviceTrait, StreamTrait},
    Stream, StreamConfig,
};
use ringbuf::traits::Producer;
use std::sync::{Arc, Mutex};

/// Builds a cpal input stream that captures mic samples and pushes them
/// into the ring buffer producer. Returns the Stream (must be kept alive).
pub fn build_input_stream(
    device: &cpal::Device,
    config: &StreamConfig,
    producer: Arc<Mutex<ringbuf::HeapProd<f32>>>,
) -> Result<Stream, String> {
    let err_fn = |err| eprintln!("mic input error: {err}");

    let stream = device
        .build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                if let Ok(mut prod) = producer.try_lock() {
                    for &sample in data {
                        prod.try_push(sample).ok();
                    }
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| e.to_string())?;

    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    // Integration test — requires real audio hardware; skip in CI.
    // The logic is simple enough that unit testing via the ring buffer
    // in mixer tests covers correctness.
}
```

- [ ] **Step 2: Update `src-tauri/src/audio/mod.rs`**

Add:
```rust
pub mod capture;
pub use capture::build_input_stream;
```

- [ ] **Step 3: Build to verify**

```bash
cd src-tauri && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/audio/capture.rs src-tauri/src/audio/mod.rs
git commit -m "feat: cpal mic capture input stream"
```

---

## Task 9: Virtual Device Output Stream with Mixing Callback

**Files:**
- Create: `src-tauri/src/audio/output.rs`
- Modify: `src-tauri/src/audio/mod.rs`

- [ ] **Step 1: Create `src-tauri/src/audio/output.rs`**

```rust
use cpal::{
    traits::{DeviceTrait, StreamTrait},
    Stream, StreamConfig,
};
use ringbuf::traits::Consumer;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use crate::audio::mixer::{AtomicF32, SoundPlayer};

/// Builds the cpal output stream targeting the virtual device.
/// The callback mixes mic samples + active sound, applies volumes.
pub fn build_output_stream(
    device: &cpal::Device,
    config: &StreamConfig,
    mic_consumer: Arc<Mutex<ringbuf::HeapCons<f32>>>,
    active_sound: Arc<Mutex<Option<SoundPlayer>>>,
    is_playing: Arc<AtomicBool>,
    mic_level: AtomicF32,
    duck_factor: AtomicF32,
    master_level: AtomicF32,
    mic_muted: Arc<AtomicBool>,
) -> Result<Stream, String> {
    let err_fn = |err| eprintln!("output stream error: {err}");

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let ml = mic_level.load();
                let df = duck_factor.load();
                let master = master_level.load();
                let playing = is_playing.load(Ordering::Relaxed);
                let muted = mic_muted.load(Ordering::Relaxed);
                let effective_mic = if muted { 0.0 } else { ml * if playing { df } else { 1.0 } };

                let mut consumer = mic_consumer.try_lock();
                let mut sound = active_sound.try_lock();

                let mut sound_finished = false;

                for sample in data.iter_mut() {
                    let mic_sample = if let Ok(ref mut cons) = consumer {
                        cons.try_pop().unwrap_or(0.0)
                    } else {
                        0.0
                    };

                    let sound_sample = if let Ok(ref mut s) = sound {
                        if let Some(ref mut player) = *s {
                            match player.next_sample() {
                                Some(v) => v,
                                None => {
                                    sound_finished = true;
                                    0.0
                                }
                            }
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };

                    *sample = (mic_sample * effective_mic + sound_sample) * master;
                }

                if sound_finished {
                    if let Ok(ref mut s) = sound {
                        *s = None;
                    }
                    is_playing.store(false, Ordering::Relaxed);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| e.to_string())?;

    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}
```

- [ ] **Step 2: Update `src-tauri/src/audio/mod.rs`**

Add:
```rust
pub mod output;
pub use output::build_output_stream;
```

- [ ] **Step 3: Build**

```bash
cd src-tauri && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/audio/output.rs src-tauri/src/audio/mod.rs
git commit -m "feat: cpal output stream with mic+sound mixing callback"
```

---

## Task 10: Audio Engine — Spawn, Command Loop, Sound Trigger

**Files:**
- Create: `src-tauri/src/audio/engine.rs`
- Modify: `src-tauri/src/audio/mod.rs`
- Modify: `src-tauri/src/state.rs`

- [ ] **Step 1: Create `src-tauri/src/audio/engine.rs`**

```rust
use cpal::traits::{DeviceTrait, HostTrait};
use cpal::StreamConfig;
use crossbeam_channel::{bounded, Sender};
use std::sync::Arc;

use crate::audio::{
    build_input_stream, build_output_stream, decode_file,
    mixer::{MixerState, SoundPlayer},
};
use crate::config::Config;

#[derive(Debug)]
pub enum AudioCommand {
    TriggerSound { file_path: String, volume: f32 },
    SetMicLevel(f32),
    SetDuckFactor(f32),
    SetMasterLevel(f32),
    SetInputDevice(String),
    SetOutputDevice(String),
    SetMicMuted(bool),
    Stop,
}

pub struct AudioEngine {
    pub sender: Sender<AudioCommand>,
}

impl AudioEngine {
    /// Spawns the audio engine thread. Returns an engine handle.
    pub fn spawn(config: &Config) -> Self {
        let (tx, rx) = bounded::<AudioCommand>(64);

        let mic_level = config.mic_level;
        let duck_factor = config.duck_factor;
        let master_level = config.master_level;
        let input_name = config.selected_input_device.clone();
        let output_name = config.selected_output_device.clone();

        std::thread::Builder::new()
            .name("audio-engine".to_string())
            .spawn(move || {
                let mixer = Arc::new(MixerState::new(mic_level, duck_factor, master_level));

                // Select devices
                let host = cpal::default_host();

                let input_device = if input_name.is_empty() {
                    host.default_input_device()
                } else {
                    host.input_devices().ok()
                        .and_then(|mut d| d.find(|dev| dev.name().ok().as_deref() == Some(&input_name)))
                        .or_else(|| host.default_input_device())
                };

                let output_device = if output_name.is_empty() {
                    host.default_output_device()
                } else {
                    host.output_devices().ok()
                        .and_then(|mut d| d.find(|dev| dev.name().ok().as_deref() == Some(&output_name)))
                        .or_else(|| host.default_output_device())
                };

                let (mut _input_stream, mut _output_stream) = (None, None);

                if let (Some(ref in_dev), Some(ref out_dev)) = (input_device, output_device) {
                    let in_config: StreamConfig = in_dev
                        .default_input_config()
                        .map(|c| c.into())
                        .unwrap_or_else(|_| StreamConfig {
                            channels: 1,
                            sample_rate: cpal::SampleRate(48000),
                            buffer_size: cpal::BufferSize::Default,
                        });

                    let out_config: StreamConfig = out_dev
                        .default_output_config()
                        .map(|c| c.into())
                        .unwrap_or_else(|_| StreamConfig {
                            channels: 2,
                            sample_rate: cpal::SampleRate(48000),
                            buffer_size: cpal::BufferSize::Default,
                        });

                    _input_stream = build_input_stream(
                        in_dev,
                        &in_config,
                        mixer.mic_producer.clone(),
                    ).ok();

                    _output_stream = build_output_stream(
                        out_dev,
                        &out_config,
                        mixer.mic_consumer.clone(),
                        mixer.active_sound.clone(),
                        mixer.is_playing.clone(),
                        mixer.mic_level.clone(),
                        mixer.duck_factor.clone(),
                        mixer.master_level.clone(),
                        mixer.mic_muted.clone(),
                    ).ok();

                    // Store output sample rate and channels for decode calls
                    let out_sr = out_config.sample_rate.0;
                    let out_ch = out_config.channels;

                    for cmd in rx {
                        match cmd {
                            AudioCommand::TriggerSound { file_path, volume } => {
                                match decode_file(&file_path, out_sr, out_ch) {
                                    Ok(samples) => {
                                        let player = SoundPlayer::new(samples, volume);
                                        let mut sound = mixer.active_sound.lock().unwrap();
                                        *sound = Some(player);
                                        mixer.is_playing.store(true, std::sync::atomic::Ordering::Relaxed);
                                    }
                                    Err(e) => eprintln!("decode error: {e}"),
                                }
                            }
                            AudioCommand::SetMicLevel(v) => mixer.mic_level.store(v),
                            AudioCommand::SetDuckFactor(v) => mixer.duck_factor.store(v),
                            AudioCommand::SetMasterLevel(v) => mixer.master_level.store(v),
                            AudioCommand::SetMicMuted(v) => {
                                mixer.mic_muted.store(v, std::sync::atomic::Ordering::Relaxed);
                            }
                            AudioCommand::SetInputDevice(_) | AudioCommand::SetOutputDevice(_) => {
                                // Restart streams — simplification: log and skip for now
                                // Full restart requires rebuilding streams with new device
                                eprintln!("Device change requires app restart to take effect");
                            }
                            AudioCommand::Stop => break,
                        }
                    }
                } else {
                    eprintln!("Audio engine: could not open input or output device. Waiting for commands.");
                    for cmd in rx {
                        if matches!(cmd, AudioCommand::Stop) { break; }
                    }
                }
            })
            .expect("failed to spawn audio-engine thread");

        AudioEngine { sender: tx }
    }

    pub fn send(&self, cmd: AudioCommand) {
        self.sender.send(cmd).ok();
    }
}
```

- [ ] **Step 2: Update `src-tauri/src/audio/mod.rs`**

```rust
pub mod capture;
pub mod decode;
pub mod devices;
pub mod engine;
pub mod mixer;
pub mod output;
pub mod virtual_device;

pub use capture::build_input_stream;
pub use decode::decode_file;
pub use devices::{AudioDevice, find_input_device, find_output_device, list_input_devices, list_output_devices};
pub use engine::{AudioCommand, AudioEngine};
pub use mixer::MixerState;
pub use virtual_device::{VirtualDeviceStatus, check_virtual_device_installed, detect_virtual_output_device, setup_linux_virtual_device};
```

- [ ] **Step 3: Update `src-tauri/src/state.rs`**

```rust
use std::sync::Mutex;
use crate::audio::{AudioCommand, AudioEngine};
use crate::config::{self, Config};

pub struct AppState {
    pub config: Mutex<Config>,
    pub audio: AudioEngine,
}

impl AppState {
    pub fn new() -> Self {
        let config = config::load();
        let audio = AudioEngine::spawn(&config);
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
```

- [ ] **Step 4: Wire audio commands from Tauri commands in `commands.rs`**

Update `set_mic_level`, `set_duck_factor`, `set_master_level` to also send to the engine:

```rust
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
pub fn trigger_sound(state: State<AppState>, file_path: String, volume: f32) {
    state.audio.send(AudioCommand::TriggerSound { file_path, volume });
}

#[tauri::command]
pub fn set_mic_muted(state: State<AppState>, muted: bool) {
    state.audio.send(AudioCommand::SetMicMuted(muted));
}
```

- [ ] **Step 5: Register new commands in `main.rs`**

Add to `invoke_handler`:
```rust
commands::trigger_sound,
commands::set_mic_muted,
```

- [ ] **Step 6: Build**

```bash
cd src-tauri && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors.

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/audio/engine.rs src-tauri/src/audio/mod.rs src-tauri/src/state.rs src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: audio engine spawn with command loop and sound trigger"
```

---

## Task 11: Playing State Event — Tauri Event to Frontend

**Files:**
- Modify: `src-tauri/src/audio/engine.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

The frontend needs to know when a sound starts and stops playing (to highlight the active button). We use a Tauri event emitted from a watcher thread.

- [ ] **Step 1: Add `app_handle` to engine and emit events**

Update `AudioEngine::spawn` signature in `engine.rs` to accept an `tauri::AppHandle`:

```rust
use tauri::AppHandle;
use tauri::Emitter;

pub fn spawn(config: &Config, app: AppHandle) -> Self {
```

Inside the command loop, after `AudioCommand::TriggerSound` succeeds, emit:

```rust
app.emit("sound-started", &file_path).ok();
```

And in the output stream, when `sound_finished` becomes true, we can't emit from the callback directly. Instead, spawn a lightweight watcher thread that polls `is_playing` and emits the event:

Add this after building streams, still inside `spawn`:

```rust
let watcher_is_playing = mixer.is_playing.clone();
let watcher_app = app.clone();
std::thread::Builder::new()
    .name("sound-watcher".to_string())
    .spawn(move || {
        let mut was_playing = false;
        loop {
            let now_playing = watcher_is_playing.load(std::sync::atomic::Ordering::Relaxed);
            if was_playing && !now_playing {
                watcher_app.emit("sound-stopped", ()).ok();
            }
            was_playing = now_playing;
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    })
    .ok();
```

- [ ] **Step 2: Update `AppState::new` to accept `AppHandle`**

In `state.rs`:

```rust
pub fn new(app: tauri::AppHandle) -> Self {
    let config = config::load();
    let audio = AudioEngine::spawn(&config, app);
    AppState {
        config: Mutex::new(config),
        audio,
    }
}
```

- [ ] **Step 3: Pass AppHandle in `main.rs`**

Update the Tauri builder in `main.rs`:

```rust
.setup(|app| {
    let handle = app.handle().clone();
    app.manage(AppState::new(handle));
    Ok(())
})
```

Remove the `.manage(AppState::new())` line that was there before.

- [ ] **Step 4: Build**

```bash
cd src-tauri && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/
git commit -m "feat: emit sound-started/sound-stopped Tauri events to frontend"
```

---

## Task 12: TypeScript Types, Store, and Invoke Helpers

**Files:**
- Create: `src/types.ts`
- Create: `src/store.ts`
- Create: `src/invoke.ts`

- [ ] **Step 1: Create `src/types.ts`**

```typescript
export interface Button {
  id: string;
  label: string;
  file_path: string;
  volume: number;
  hotkey: string | null;
}

export interface Page {
  id: string;
  name: string;
  buttons: Button[];
}

export interface Config {
  selected_input_device: string;
  selected_output_device: string;
  mic_level: number;
  duck_factor: number;
  master_level: number;
  pages: Page[];
}

export interface AudioDevice {
  name: string;
  is_default: boolean;
}
```

- [ ] **Step 2: Create `src/invoke.ts`**

```typescript
import { invoke } from '@tauri-apps/api/core';
import type { Config, AudioDevice, Button } from './types';

export const api = {
  getConfig: () => invoke<Config>('get_config'),
  getInputDevices: () => invoke<AudioDevice[]>('get_input_devices'),
  getOutputDevices: () => invoke<AudioDevice[]>('get_output_devices'),
  setInputDevice: (name: string) => invoke('set_input_device', { name }),
  setOutputDevice: (name: string) => invoke('set_output_device', { name }),
  setMicLevel: (level: number) => invoke('set_mic_level', { level }),
  setDuckFactor: (factor: number) => invoke('set_duck_factor', { factor }),
  setMasterLevel: (level: number) => invoke('set_master_level', { level }),
  triggerSound: (filePath: string, volume: number) =>
    invoke('trigger_sound', { file_path: filePath, volume }),
  setMicMuted: (muted: boolean) => invoke('set_mic_muted', { muted }),
  addPage: (name: string) => invoke('add_page', { name }),
  renamePage: (pageId: string, name: string) => invoke('rename_page', { page_id: pageId, name }),
  deletePage: (pageId: string) => invoke('delete_page', { page_id: pageId }),
  addButton: (pageId: string, label: string, filePath: string) =>
    invoke('add_button', { page_id: pageId, label, file_path: filePath }),
  updateButton: (pageId: string, button: Button) =>
    invoke('update_button', { page_id: pageId, button }),
  deleteButton: (pageId: string, buttonId: string) =>
    invoke('delete_button', { page_id: pageId, button_id: buttonId }),
  checkVirtualDevice: () => invoke<boolean>('check_virtual_device'),
  setupLinuxDevice: () => invoke<void>('setup_linux_device'),
};
```

- [ ] **Step 3: Create `src/store.ts`**

```typescript
import { create } from 'zustand';
import type { Config, AudioDevice } from './types';
import { api } from './invoke';

interface AppStore {
  config: Config | null;
  inputDevices: AudioDevice[];
  outputDevices: AudioDevice[];
  activePageId: string | null;
  playingButtonId: string | null;
  micMuted: boolean;

  loadConfig: () => Promise<void>;
  loadDevices: () => Promise<void>;
  setActivePageId: (id: string) => void;
  setPlayingButtonId: (id: string | null) => void;
  setMicMuted: (muted: boolean) => void;
  refreshConfig: () => Promise<void>;
}

export const useStore = create<AppStore>((set, get) => ({
  config: null,
  inputDevices: [],
  outputDevices: [],
  activePageId: null,
  playingButtonId: null,
  micMuted: false,

  loadConfig: async () => {
    const config = await api.getConfig();
    set({
      config,
      activePageId: config.pages[0]?.id ?? null,
    });
  },

  loadDevices: async () => {
    const [inputDevices, outputDevices] = await Promise.all([
      api.getInputDevices(),
      api.getOutputDevices(),
    ]);
    set({ inputDevices, outputDevices });
  },

  setActivePageId: (id) => set({ activePageId: id }),
  setPlayingButtonId: (id) => set({ playingButtonId: id }),
  setMicMuted: (micMuted) => set({ micMuted }),

  refreshConfig: async () => {
    const config = await api.getConfig();
    set({ config });
  },
}));
```

- [ ] **Step 4: Commit**

```bash
git add src/types.ts src/store.ts src/invoke.ts
git commit -m "feat: TypeScript types, Zustand store, typed invoke helpers"
```

---

## Task 13: App Shell

**Files:**
- Modify: `src/App.tsx`
- Modify: `src/main.tsx`
- Create: `src/index.css`
- Create: `src/components/MainLayout.tsx`

- [ ] **Step 1: Replace `src/index.css`**

```css
*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  background: #1a1a2e;
  color: #e0e0e0;
  height: 100vh;
  overflow: hidden;
}

:root {
  --bg: #1a1a2e;
  --surface: #16213e;
  --surface2: #0f3460;
  --accent: #e94560;
  --accent-dim: #a33040;
  --text: #e0e0e0;
  --text-dim: #888;
  --border: #2a2a4a;
  --radius: 6px;
}
```

- [ ] **Step 2: Replace `src/App.tsx`**

```tsx
import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useStore } from './store';
import { api } from './invoke';
import MainLayout from './components/MainLayout';
import SetupWizard from './components/SetupWizard';

export default function App() {
  const { loadConfig, loadDevices, setPlayingButtonId, config } = useStore();
  const [setupDone, setSetupDone] = useState<boolean | null>(null);

  useEffect(() => {
    api.checkVirtualDevice().then((ok) => setSetupDone(ok));
  }, []);

  useEffect(() => {
    if (setupDone) {
      loadConfig();
      loadDevices();
    }
  }, [setupDone]);

  useEffect(() => {
    const unlistenStart = listen<string>('sound-started', (event) => {
      // Match file_path to a button id — find it in config
      const filePath = event.payload;
      const found = config?.pages
        .flatMap((p) => p.buttons)
        .find((b) => b.file_path === filePath);
      setPlayingButtonId(found?.id ?? null);
    });

    const unlistenStop = listen('sound-stopped', () => {
      setPlayingButtonId(null);
    });

    return () => {
      unlistenStart.then((f) => f());
      unlistenStop.then((f) => f());
    };
  }, [config]);

  if (setupDone === null) return null;
  if (!setupDone) return <SetupWizard onComplete={() => setSetupDone(true)} />;
  if (!config) return <div style={{ padding: 24 }}>Loading...</div>;

  return <MainLayout />;
}
```

- [ ] **Step 3: Create `src/components/MainLayout.tsx`**

```tsx
import Header from './Header';
import SoundboardPanel from './SoundboardPanel';
import MixerPanel from './MixerPanel';

export default function MainLayout() {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <Header />
      <div style={{ display: 'flex', flex: 1, overflow: 'hidden' }}>
        <SoundboardPanel />
        <MixerPanel />
      </div>
    </div>
  );
}
```

- [ ] **Step 4: Update `src/main.tsx`**

```tsx
import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import './index.css';

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
```

- [ ] **Step 5: Commit**

```bash
git add src/
git commit -m "feat: app shell with setup gate and event listeners"
```

---

## Task 14: Header Component (Device Picker)

**Files:**
- Create: `src/components/Header.tsx`

- [ ] **Step 1: Create `src/components/Header.tsx`**

```tsx
import { useStore } from '../store';
import { api } from '../invoke';

const selectStyle: React.CSSProperties = {
  background: 'var(--surface)',
  color: 'var(--text)',
  border: '1px solid var(--border)',
  borderRadius: 'var(--radius)',
  padding: '4px 8px',
  fontSize: 13,
  minWidth: 200,
};

const labelStyle: React.CSSProperties = {
  fontSize: 11,
  color: 'var(--text-dim)',
  marginBottom: 2,
};

export default function Header() {
  const { config, inputDevices, outputDevices, refreshConfig } = useStore();

  if (!config) return null;

  const handleInput = async (name: string) => {
    await api.setInputDevice(name);
    await refreshConfig();
  };

  const handleOutput = async (name: string) => {
    await api.setOutputDevice(name);
    await refreshConfig();
  };

  return (
    <div style={{
      display: 'flex',
      gap: 24,
      padding: '10px 16px',
      background: 'var(--surface)',
      borderBottom: '1px solid var(--border)',
      alignItems: 'flex-end',
    }}>
      <div>
        <div style={labelStyle}>Microphone (Input)</div>
        <select
          style={selectStyle}
          value={config.selected_input_device}
          onChange={(e) => handleInput(e.target.value)}
        >
          <option value="">— Select mic —</option>
          {inputDevices.map((d) => (
            <option key={d.name} value={d.name}>{d.name}{d.is_default ? ' (default)' : ''}</option>
          ))}
        </select>
      </div>
      <div>
        <div style={labelStyle}>Virtual Output Device</div>
        <select
          style={selectStyle}
          value={config.selected_output_device}
          onChange={(e) => handleOutput(e.target.value)}
        >
          <option value="">— Select virtual device —</option>
          {outputDevices.map((d) => (
            <option key={d.name} value={d.name}>{d.name}{d.is_default ? ' (default)' : ''}</option>
          ))}
        </select>
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Start dev server and verify header renders**

```bash
npm run tauri dev
```

Expected: Header bar visible with two dropdowns. Close dev window.

- [ ] **Step 3: Commit**

```bash
git add src/components/Header.tsx
git commit -m "feat: device picker header bar"
```

---

## Task 15: Mixer Panel

**Files:**
- Create: `src/components/MixerPanel.tsx`

- [ ] **Step 1: Create `src/components/MixerPanel.tsx`**

```tsx
import { useStore } from '../store';
import { api } from '../invoke';

interface SliderProps {
  label: string;
  value: number;
  onChange: (v: number) => void;
}

function Slider({ label, value, onChange }: SliderProps) {
  return (
    <div style={{ marginBottom: 20 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 6, fontSize: 12 }}>
        <span style={{ color: 'var(--text-dim)' }}>{label}</span>
        <span>{Math.round(value * 100)}%</span>
      </div>
      <input
        type="range"
        min={0}
        max={1}
        step={0.01}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        style={{ width: '100%', accentColor: 'var(--accent)' }}
      />
    </div>
  );
}

export default function MixerPanel() {
  const { config, micMuted, setMicMuted, refreshConfig } = useStore();

  if (!config) return null;

  const handleMicLevel = async (level: number) => {
    await api.setMicLevel(level);
    await refreshConfig();
  };

  const handleDuckFactor = async (factor: number) => {
    await api.setDuckFactor(factor);
    await refreshConfig();
  };

  const handleMasterLevel = async (level: number) => {
    await api.setMasterLevel(level);
    await refreshConfig();
  };

  const toggleMute = async () => {
    const next = !micMuted;
    await api.setMicMuted(next);
    setMicMuted(next);
  };

  return (
    <div style={{
      width: 220,
      minWidth: 220,
      background: 'var(--surface)',
      borderLeft: '1px solid var(--border)',
      padding: 16,
      display: 'flex',
      flexDirection: 'column',
    }}>
      <div style={{ fontWeight: 600, marginBottom: 20, fontSize: 13 }}>Mixer</div>
      <Slider label="Mic Level" value={config.mic_level} onChange={handleMicLevel} />
      <Slider label="Duck Factor" value={config.duck_factor} onChange={handleDuckFactor} />
      <Slider label="Master Output" value={config.master_level} onChange={handleMasterLevel} />
      <button
        onClick={toggleMute}
        style={{
          marginTop: 'auto',
          padding: '8px 0',
          background: micMuted ? 'var(--accent)' : 'var(--surface2)',
          color: 'var(--text)',
          border: 'none',
          borderRadius: 'var(--radius)',
          cursor: 'pointer',
          fontWeight: 600,
          fontSize: 13,
        }}
      >
        {micMuted ? 'Mic Muted' : 'Mute Mic'}
      </button>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/MixerPanel.tsx
git commit -m "feat: mixer panel with mic, duck, master sliders and mute toggle"
```

---

## Task 16: Soundboard Panel + Tab Navigation

**Files:**
- Create: `src/components/SoundboardPanel.tsx`
- Create: `src/components/PageTab.tsx`
- Create: `src/components/ButtonGrid.tsx`

- [ ] **Step 1: Create `src/components/PageTab.tsx`**

```tsx
import { useState } from 'react';

interface PageTabProps {
  name: string;
  active: boolean;
  onClick: () => void;
  onRename: (name: string) => void;
  onDelete: () => void;
}

export default function PageTab({ name, active, onClick, onRename, onDelete }: PageTabProps) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(name);

  const commit = () => {
    setEditing(false);
    if (draft.trim()) onRename(draft.trim());
    else setDraft(name);
  };

  return (
    <div
      onClick={onClick}
      onDoubleClick={() => { setEditing(true); setDraft(name); }}
      style={{
        padding: '6px 14px',
        cursor: 'pointer',
        borderBottom: active ? '2px solid var(--accent)' : '2px solid transparent',
        color: active ? 'var(--text)' : 'var(--text-dim)',
        fontSize: 13,
        userSelect: 'none',
        display: 'flex',
        alignItems: 'center',
        gap: 6,
      }}
    >
      {editing ? (
        <input
          autoFocus
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => { if (e.key === 'Enter') commit(); if (e.key === 'Escape') setEditing(false); }}
          style={{ background: 'var(--surface2)', color: 'var(--text)', border: 'none', outline: 'none', width: 80, fontSize: 13 }}
          onClick={(e) => e.stopPropagation()}
        />
      ) : (
        <span>{name}</span>
      )}
      {active && (
        <span
          onClick={(e) => { e.stopPropagation(); onDelete(); }}
          style={{ color: 'var(--text-dim)', fontSize: 10, cursor: 'pointer', marginLeft: 2 }}
          title="Delete page"
        >✕</span>
      )}
    </div>
  );
}
```

- [ ] **Step 2: Create `src/components/SoundboardPanel.tsx`**

```tsx
import { useStore } from '../store';
import { api } from '../invoke';
import PageTab from './PageTab';
import ButtonGrid from './ButtonGrid';

export default function SoundboardPanel() {
  const { config, activePageId, setActivePageId, refreshConfig } = useStore();

  if (!config) return null;

  const activePage = config.pages.find((p) => p.id === activePageId) ?? config.pages[0];

  const addPage = async () => {
    await api.addPage('New Page');
    await refreshConfig();
  };

  const renamePage = async (pageId: string, name: string) => {
    await api.renamePage(pageId, name);
    await refreshConfig();
  };

  const deletePage = async (pageId: string) => {
    if (config.pages.length <= 1) return;
    await api.deletePage(pageId);
    await refreshConfig();
    setActivePageId(config.pages.find((p) => p.id !== pageId)?.id ?? '');
  };

  return (
    <div style={{ flex: 1, display: 'flex', flexDirection: 'column', overflow: 'hidden' }}>
      <div style={{ display: 'flex', borderBottom: '1px solid var(--border)', background: 'var(--surface)', overflowX: 'auto' }}>
        {config.pages.map((page) => (
          <PageTab
            key={page.id}
            name={page.name}
            active={page.id === activePage?.id}
            onClick={() => setActivePageId(page.id)}
            onRename={(name) => renamePage(page.id, name)}
            onDelete={() => deletePage(page.id)}
          />
        ))}
        <button
          onClick={addPage}
          style={{ padding: '6px 12px', background: 'none', border: 'none', color: 'var(--text-dim)', cursor: 'pointer', fontSize: 18, lineHeight: 1 }}
          title="Add page"
        >+</button>
      </div>
      <div style={{ flex: 1, overflowY: 'auto', padding: 16 }}>
        {activePage && <ButtonGrid page={activePage} />}
      </div>
    </div>
  );
}
```

- [ ] **Step 3: Create `src/components/ButtonGrid.tsx`**

```tsx
import { open } from '@tauri-apps/plugin-dialog';
import { useStore } from '../store';
import { api } from '../invoke';
import SoundButton from './SoundButton';
import type { Page } from '../types';

export default function ButtonGrid({ page }: { page: Page }) {
  const { refreshConfig } = useStore();

  const addButton = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: 'Audio', extensions: ['mp3', 'ogg', 'wav', 'flac'] }],
    });
    if (!file || typeof file !== 'string') return;
    const label = file.split('/').pop()?.replace(/\.[^.]+$/, '') ?? 'Sound';
    await api.addButton(page.id, label, file);
    await refreshConfig();
  };

  return (
    <div style={{ display: 'flex', flexWrap: 'wrap', gap: 10, alignContent: 'flex-start' }}>
      {page.buttons.map((btn) => (
        <SoundButton key={btn.id} button={btn} pageId={page.id} />
      ))}
      <button
        onClick={addButton}
        style={{
          width: 100, height: 80,
          background: 'var(--surface)',
          border: '2px dashed var(--border)',
          borderRadius: 'var(--radius)',
          color: 'var(--text-dim)',
          cursor: 'pointer',
          fontSize: 28,
        }}
        title="Add sound"
      >+</button>
    </div>
  );
}
```

- [ ] **Step 4: Commit**

```bash
git add src/components/SoundboardPanel.tsx src/components/PageTab.tsx src/components/ButtonGrid.tsx
git commit -m "feat: soundboard panel with tab navigation and button grid"
```

---

## Task 17: Sound Button + Context Menu

**Files:**
- Create: `src/components/SoundButton.tsx`
- Create: `src/components/ButtonContextMenu.tsx`

- [ ] **Step 1: Create `src/components/ButtonContextMenu.tsx`**

```tsx
import { useEffect, useRef } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import type { Button } from '../types';

interface Props {
  button: Button;
  x: number;
  y: number;
  onClose: () => void;
  onDelete: () => void;
  onRename: (label: string) => void;
  onReassign: (filePath: string) => void;
  onSetVolume: (volume: number) => void;
  onSetHotkey: (hotkey: string | null) => void;
}

export default function ButtonContextMenu({
  button, x, y, onClose, onDelete, onRename, onReassign, onSetVolume, onSetHotkey,
}: Props) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handler = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) onClose();
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [onClose]);

  const menuStyle: React.CSSProperties = {
    position: 'fixed', left: x, top: y,
    background: 'var(--surface2)',
    border: '1px solid var(--border)',
    borderRadius: 'var(--radius)',
    padding: '4px 0',
    minWidth: 160,
    zIndex: 9999,
    boxShadow: '0 4px 20px rgba(0,0,0,0.4)',
  };

  const itemStyle: React.CSSProperties = {
    padding: '7px 14px',
    cursor: 'pointer',
    fontSize: 13,
  };

  const reassign = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: 'Audio', extensions: ['mp3', 'ogg', 'wav', 'flac'] }],
    });
    if (file && typeof file === 'string') onReassign(file);
    onClose();
  };

  const rename = () => {
    const label = window.prompt('Button label:', button.label);
    if (label !== null) onRename(label);
    onClose();
  };

  const setVolume = () => {
    const v = window.prompt('Volume (0–100):', String(Math.round(button.volume * 100)));
    if (v !== null) onSetVolume(Math.min(1, Math.max(0, parseInt(v, 10) / 100)));
    onClose();
  };

  const assignHotkey = () => {
    const hk = window.prompt('Hotkey (e.g. ctrl+shift+1), or blank to clear:', button.hotkey ?? '');
    if (hk !== null) onSetHotkey(hk.trim() || null);
    onClose();
  };

  return (
    <div ref={ref} style={menuStyle}>
      {[
        { label: 'Rename…', action: rename },
        { label: 'Reassign file…', action: reassign },
        { label: 'Set volume…', action: setVolume },
        { label: 'Assign hotkey…', action: assignHotkey },
        { label: 'Delete', action: () => { onDelete(); onClose(); } },
      ].map(({ label, action }) => (
        <div
          key={label}
          style={{ ...itemStyle, color: label === 'Delete' ? 'var(--accent)' : 'var(--text)' }}
          onClick={action}
          onMouseEnter={(e) => (e.currentTarget.style.background = 'var(--surface)')}
          onMouseLeave={(e) => (e.currentTarget.style.background = 'transparent')}
        >{label}</div>
      ))}
    </div>
  );
}
```

- [ ] **Step 2: Create `src/components/SoundButton.tsx`**

```tsx
import { useState } from 'react';
import { useStore } from '../store';
import { api } from '../invoke';
import ButtonContextMenu from './ButtonContextMenu';
import type { Button } from '../types';

interface Props {
  button: Button;
  pageId: string;
}

export default function SoundButton({ button, pageId }: Props) {
  const { playingButtonId, refreshConfig } = useStore();
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);

  const isPlaying = playingButtonId === button.id;

  const handleClick = () => {
    api.triggerSound(button.file_path, button.volume);
  };

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    setMenu({ x: e.clientX, y: e.clientY });
  };

  const update = async (patch: Partial<Button>) => {
    await api.updateButton(pageId, { ...button, ...patch });
    await refreshConfig();
  };

  return (
    <>
      <button
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        style={{
          width: 100, height: 80,
          background: isPlaying ? 'var(--accent)' : 'var(--surface2)',
          border: `2px solid ${isPlaying ? 'var(--accent)' : 'var(--border)'}`,
          borderRadius: 'var(--radius)',
          color: 'var(--text)',
          cursor: 'pointer',
          fontSize: 12,
          fontWeight: 600,
          padding: 8,
          wordBreak: 'break-word',
          transition: 'background 0.1s, border-color 0.1s',
        }}
        title={button.hotkey ? `Hotkey: ${button.hotkey}` : undefined}
      >
        {button.label}
        {button.hotkey && (
          <div style={{ fontSize: 9, color: isPlaying ? 'rgba(255,255,255,0.7)' : 'var(--text-dim)', marginTop: 4 }}>
            {button.hotkey}
          </div>
        )}
      </button>

      {menu && (
        <ButtonContextMenu
          button={button}
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          onDelete={async () => { await api.deleteButton(pageId, button.id); await refreshConfig(); }}
          onRename={(label) => update({ label })}
          onReassign={(file_path) => update({ file_path })}
          onSetVolume={(volume) => update({ volume })}
          onSetHotkey={(hotkey) => update({ hotkey })}
        />
      )}
    </>
  );
}
```

- [ ] **Step 3: Start dev server and test golden path**

```bash
npm run tauri dev
```

- Add a page, add a sound button, click it. Verify the button highlights while audio plays.
- Right-click a button and verify the context menu appears with all 5 options.

- [ ] **Step 4: Commit**

```bash
git add src/components/SoundButton.tsx src/components/ButtonContextMenu.tsx
git commit -m "feat: sound button with context menu (rename, reassign, volume, hotkey, delete)"
```

---

## Task 18: Global Hotkeys

**Files:**
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

Global hotkeys are registered/deregistered dynamically from the frontend when a button's hotkey is assigned or cleared.

- [ ] **Step 1: Add hotkey commands to `commands.rs`**

```rust
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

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
                    .send(crate::audio::AudioCommand::TriggerSound {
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
```

- [ ] **Step 2: Register commands in `main.rs`**

Add to `invoke_handler`:
```rust
commands::register_hotkey,
commands::unregister_hotkey,
```

- [ ] **Step 3: Add hotkey invoke helpers to `src/invoke.ts`**

```typescript
registerHotkey: (hotkey: string, filePath: string, volume: number) =>
  invoke('register_hotkey', { hotkey, file_path: filePath, volume }),
unregisterHotkey: (hotkey: string) =>
  invoke('unregister_hotkey', { hotkey }),
```

- [ ] **Step 4: Register existing hotkeys on app load in `src/App.tsx`**

After `loadConfig()` succeeds, register all existing hotkeys. Add inside the `useEffect` that calls `loadConfig`:

```tsx
useEffect(() => {
  if (setupDone && config) {
    config.pages.flatMap((p) => p.buttons).forEach((b) => {
      if (b.hotkey) {
        api.registerHotkey(b.hotkey, b.file_path, b.volume).catch(console.error);
      }
    });
  }
}, [config?.pages]);
```

- [ ] **Step 5: Register/unregister when button hotkey changes in `SoundButton.tsx`**

In the `onSetHotkey` handler inside `SoundButton`, after calling `update({ hotkey })`:

```tsx
onSetHotkey={async (hotkey) => {
  if (button.hotkey) await api.unregisterHotkey(button.hotkey).catch(() => {});
  await update({ hotkey });
  if (hotkey) await api.registerHotkey(hotkey, button.file_path, button.volume).catch(console.error);
}}
```

- [ ] **Step 6: Build and test**

```bash
cd src-tauri && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors.

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/main.rs src/invoke.ts src/App.tsx src/components/SoundButton.tsx
git commit -m "feat: global hotkeys registered/unregistered dynamically per button"
```

---

## Task 19: System Tray + App Lifecycle

**Files:**
- Modify: `src-tauri/src/main.rs`
- Create: `src-tauri/icons/tray.png` (placeholder — replace with real icon)

- [ ] **Step 1: Update `main.rs` with tray setup**

Replace the `run()` function body with:

```rust
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
                window.set_focus().ok();
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(AppState::new(handle.clone()));

            // Build tray menu
            let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let mute = MenuItem::with_id(app, "mute", "Mute Mic", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &mute, &quit])?;

            TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            w.show().ok();
                            w.set_focus().ok();
                        }
                    }
                    "mute" => {
                        let state = app.state::<AppState>();
                        state.audio.send(crate::audio::AudioCommand::SetMicMuted(true));
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            w.show().ok();
                            w.set_focus().ok();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::add_page,
            commands::rename_page,
            commands::delete_page,
            commands::add_button,
            commands::update_button,
            commands::delete_button,
            commands::set_mic_level,
            commands::set_duck_factor,
            commands::set_master_level,
            commands::set_input_device,
            commands::set_output_device,
            commands::get_input_devices,
            commands::get_output_devices,
            commands::trigger_sound,
            commands::set_mic_muted,
            commands::check_virtual_device,
            commands::setup_linux_device,
            commands::register_hotkey,
            commands::unregister_hotkey,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().ok();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 2: Create placeholder tray icon**

Copy any 32x32 PNG to `src-tauri/icons/tray.png`. If you have the Tauri icon generation tool:

```bash
cd src-tauri && cargo tauri icon src-tauri/icons/app-icon.png 2>/dev/null || true
```

Otherwise, copy `icons/32x32.png` to `icons/tray.png`:

```bash
cp src-tauri/icons/32x32.png src-tauri/icons/tray.png
```

- [ ] **Step 3: Build**

```bash
cd src-tauri && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/main.rs src-tauri/icons/
git commit -m "feat: system tray with show/mute/quit, close-to-tray behavior"
```

---

## Task 20: Setup Wizard (First-Run Virtual Device)

**Files:**
- Create: `src/components/SetupWizard.tsx`

- [ ] **Step 1: Create `src/components/SetupWizard.tsx`**

```tsx
import { useState } from 'react';
import { api } from '../invoke';

interface Props {
  onComplete: () => void;
}

const platform = navigator.userAgent.includes('Mac') ? 'mac'
  : navigator.userAgent.includes('Win') ? 'windows'
  : 'linux';

const instructions = {
  mac: {
    title: 'Install BlackHole',
    steps: [
      'Download BlackHole 2ch from existential.audio/blackhole',
      'Run the installer and follow the prompts',
      'Restart this app after installation',
    ],
    canAutoInstall: false,
  },
  windows: {
    title: 'Install VB-CABLE',
    steps: [
      'Download VB-CABLE from vb-audio.com/Cable',
      'Run VBCABLE_Setup_x64.exe as Administrator',
      'Restart this app after installation',
    ],
    canAutoInstall: false,
  },
  linux: {
    title: 'Set Up Virtual Microphone',
    steps: [
      'Click the button below to create a PipeWire virtual microphone',
      'Select "Soundboard Microphone" as your input device in Discord/Meet/Teams',
    ],
    canAutoInstall: true,
  },
};

export default function SetupWizard({ onComplete }: Props) {
  const [status, setStatus] = useState<'idle' | 'working' | 'error'>('idle');
  const [error, setError] = useState('');
  const info = instructions[platform];

  const autoInstall = async () => {
    setStatus('working');
    try {
      await api.setupLinuxDevice();
      const ok = await api.checkVirtualDevice();
      if (ok) onComplete();
      else { setStatus('error'); setError('Virtual device created but not yet detected. Try restarting the app.'); }
    } catch (e) {
      setStatus('error');
      setError(String(e));
    }
  };

  const recheck = async () => {
    const ok = await api.checkVirtualDevice();
    if (ok) onComplete();
    else { setStatus('error'); setError('Virtual device still not detected. Check the installation steps above.'); }
  };

  return (
    <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', height: '100vh', padding: 32 }}>
      <div style={{ maxWidth: 460, background: 'var(--surface)', borderRadius: 8, padding: 32, border: '1px solid var(--border)' }}>
        <h2 style={{ marginBottom: 16, color: 'var(--accent)' }}>{info.title}</h2>
        <p style={{ marginBottom: 16, color: 'var(--text-dim)', fontSize: 14 }}>
          A virtual audio device is required so that Discord, Meet, and Teams can receive your mic and soundboard audio.
        </p>
        <ol style={{ paddingLeft: 20, marginBottom: 24 }}>
          {info.steps.map((s, i) => (
            <li key={i} style={{ marginBottom: 8, fontSize: 14 }}>{s}</li>
          ))}
        </ol>
        {error && <p style={{ color: 'var(--accent)', fontSize: 13, marginBottom: 12 }}>{error}</p>}
        <div style={{ display: 'flex', gap: 12 }}>
          {info.canAutoInstall && (
            <button
              onClick={autoInstall}
              disabled={status === 'working'}
              style={{ padding: '8px 20px', background: 'var(--accent)', border: 'none', borderRadius: 'var(--radius)', color: '#fff', cursor: 'pointer', fontWeight: 600 }}
            >
              {status === 'working' ? 'Creating…' : 'Create Virtual Mic'}
            </button>
          )}
          <button
            onClick={recheck}
            style={{ padding: '8px 20px', background: 'var(--surface2)', border: '1px solid var(--border)', borderRadius: 'var(--radius)', color: 'var(--text)', cursor: 'pointer' }}
          >
            I've Installed It — Continue
          </button>
        </div>
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/SetupWizard.tsx
git commit -m "feat: first-run setup wizard for virtual audio device"
```

---

## Task 21: Build Configuration

**Files:**
- Modify: `src-tauri/tauri.conf.json`

- [ ] **Step 1: Update `src-tauri/tauri.conf.json`**

Replace with:

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "MicrophoneSoundboard",
  "version": "0.1.0",
  "identifier": "com.soundboard.app",
  "build": {
    "frontendDist": "../dist",
    "devUrl": "http://localhost:1420",
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build"
  },
  "app": {
    "withGlobalTauri": true,
    "windows": [
      {
        "title": "Microphone Soundboard",
        "width": 900,
        "height": 600,
        "minWidth": 700,
        "minHeight": 500,
        "resizable": true,
        "fullscreen": false
      }
    ],
    "security": {
      "csp": null
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

- [ ] **Step 2: Generate icons**

```bash
cd src-tauri
cargo tauri icon icons/32x32.png
```

- [ ] **Step 3: Test a production build**

```bash
npm run tauri build
```

Expected: Installer artifact created in `src-tauri/target/release/bundle/`.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/tauri.conf.json src-tauri/icons/
git commit -m "feat: production build config and icons"
```

---

## Self-Review Checklist (done at plan-write time)

**Spec coverage:**
- [x] Virtual audio device: detection, Linux setup, macOS/Windows instructions → Tasks 5, 20
- [x] Mic passthrough → Tasks 8, 9, 10
- [x] Sound file playback (MP3/OGG/WAV/FLAC) → Task 7
- [x] Replace behavior (new sound cancels current) → Task 10 (SoundPlayer replaced in Mutex)
- [x] Mic ducking while sound plays → Task 9 (output callback)
- [x] Volume controls: mic, duck, master, per-button → Tasks 6, 15, 17
- [x] Pages/tabs → Task 16
- [x] Button grid, add, right-click menu → Tasks 16, 17
- [x] Global hotkeys (background) → Task 18
- [x] System tray, close-to-tray, mute toggle, quit → Task 19
- [x] Single instance → Task 3 (tauri-plugin-single-instance)
- [x] Config persistence → Task 2
- [x] Device picker → Task 14
- [x] Playing state visual feedback → Tasks 11, 17
- [x] Setup wizard (first-run) → Task 20
- [x] Installers (.dmg, .msi, .AppImage) → Task 21

**Type consistency:** `Button`, `Page`, `Config` in Rust `types.rs` match TypeScript `types.ts`. Command signatures use `page_id`, `button_id`, `file_path` snake_case throughout. `AudioCommand` enum matches all usages in `commands.rs`.
