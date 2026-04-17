# MicrophoneSoundboard — Design Spec

**Date:** 2026-04-17  
**Status:** Approved

---

## Overview

A cross-platform desktop app (Tauri + Rust) that creates a virtual audio input channel usable in Discord, Google Meet, Teams, and any other app that accepts a microphone input. The user's real microphone passes through to the virtual channel, and a soundboard allows playing local audio files (MP3, OGG, WAV, FLAC) that also route through the virtual channel. Voice and sounds are mixed together with user-configurable levels.

Targets: **macOS, Windows, Linux**. Distributed as self-contained installers (`.dmg`, `.msi`/`.exe`, `.AppImage`/`.deb`).

---

## Virtual Audio Device Strategy

The virtual audio device is a prerequisite for the app's core function. The approach differs per platform, but the Rust audio engine always addresses it as a standard cpal output device.

| Platform | Virtual Device | Install Method |
|----------|---------------|----------------|
| macOS | BlackHole (open source) | Guided first-run installer prompt |
| Windows | VB-CABLE (free) | Guided first-run installer prompt |
| Linux | PipeWire virtual source | Created programmatically at runtime via shell command — no install needed |

On first launch, the app checks whether the required virtual device is present. If not, a setup screen is shown with platform-specific instructions and a one-click install trigger. After install, the user selects the virtual device from the output device dropdown in settings.

---

## Architecture

The app is a Tauri desktop application. The React frontend handles all UI. All audio work runs in a Rust backend thread. The two communicate via Tauri's IPC command system.

```
┌─────────────────────────────────────────────────────┐
│  Tauri App                                          │
│                                                     │
│  ┌─────────────────┐     ┌───────────────────────┐ │
│  │  React UI        │────▶│  Tauri Commands (IPC) │ │
│  │  - Soundboard   │◀────│                       │ │
│  │  - Pages/tabs   │     └──────────┬────────────┘ │
│  │  - Mixer sliders│                │              │
│  │  - Device picker│                ▼              │
│  └─────────────────┘     ┌───────────────────────┐ │
│                           │  Audio Engine (Rust)  │ │
│                           │  - cpal mic capture   │ │
│                           │  - rodio sound decode │ │
│                           │  - Mixer thread       │ │
│                           │  - Virtual device out │ │
│                           └───────────────────────┘ │
│                                                     │
│  ┌─────────────────────────────────────────────────┐│
│  │  Global Hotkey Listener (background thread)     ││
│  └─────────────────────────────────────────────────┘│
│                                                     │
│  ┌─────────────────────────────────────────────────┐│
│  │  System Tray                                    ││
│  └─────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────┘
```

**Key crates:**
- `tauri` + `tauri-plugin-global-shortcut` — app shell, IPC, hotkeys, tray
- `tauri-plugin-single-instance` — enforce single app instance
- `cpal` — cross-platform mic capture and virtual device output
- `rodio` — audio file decoding (MP3, OGG, WAV, FLAC)
- `serde` / `serde_json` — config serialization and persistence

---

## Audio Engine

The audio engine runs on a dedicated Rust thread and owns all audio I/O. The Tauri command layer communicates with it via `std::sync::mpsc` channels (commands in, events out).

### Audio Graph

```
[Mic Input (cpal)]  ──── [Mic Volume Scale] ──────────────────┐
                          (ducked when sound plays)             ▼
[Sound File (rodio)] ──── [Sound Volume Scale] ──────► [Mixer] ──► [Master Scale] ──► [Virtual Device Out (cpal)]
```

### Mixing Rules

- The mic signal runs continuously, scaled by the user's mic level setting (0.0–1.0).
- When a soundboard button is triggered, `rodio` decodes the audio file and feeds it into the mixer at the button's individual volume level.
- If a sound is already playing when a new one is triggered, the current sound is stopped immediately and the new one starts.
- While any sound is playing, the mic volume is ducked: `effective_mic_level = mic_level * duck_factor`. When the sound ends, the mic returns to full mic level.
- A master output volume slider scales the final mixed signal before writing to the virtual device.

### Volume Controls

| Control | Range | Default | Description |
|---------|-------|---------|-------------|
| Mic level | 0.0–1.0 | 0.8 | Real mic input gain |
| Duck factor | 0.0–1.0 | 0.2 | Mic multiplier while sound plays |
| Per-button volume | 0.0–1.0 | 0.8 | Individual sound file gain |
| Master output | 0.0–1.0 | 1.0 | Final output gain to virtual device |

### Device Selection

- On startup, enumerate all available cpal input and output devices.
- User selects their real microphone as input and the virtual device as output.
- Selections are persisted in config and restored on next launch.

---

## Data Model & Config Persistence

Config is stored as JSON in the platform standard app data directory:
- **Windows:** `%APPDATA%\MicrophoneSoundboard\config.json`
- **macOS:** `~/Library/Application Support/MicrophoneSoundboard/config.json`
- **Linux:** `~/.config/MicrophoneSoundboard/config.json`

Config is loaded on startup and saved on every change.

```
Config
├── selected_input_device: String
├── selected_output_device: String
├── mic_level: f32
├── duck_factor: f32
├── master_level: f32
└── pages: Vec<Page>
    ├── id: String (UUID)
    ├── name: String
    └── buttons: Vec<Button>
        ├── id: String (UUID)
        ├── label: String
        ├── file_path: String  (absolute path to audio file)
        ├── volume: f32
        └── hotkey: Option<String>  (e.g. "ctrl+shift+1")
```

---

## Soundboard UI

**Layout:**
- Pages displayed as tabs at the top of the soundboard panel.
- Each page contains a grid of fixed-size buttons that wrap to new rows.
- A "+" tab creates a new page; pages can be renamed by double-clicking the tab name.

**Button interactions:**
- Left-click: trigger the sound immediately.
- Right-click: context menu with options — Edit label, Reassign file, Set volume, Assign hotkey, Delete.
- A "+" button within each page opens a file picker (filters: MP3, OGG, WAV, FLAC) to add a new sound.

**Visual feedback:**
- The currently playing button is highlighted while its sound plays.

**Mixer panel:**
- Always visible alongside (or below) the soundboard.
- Sliders for: Mic level, Duck factor, Master output.
- Per-button volume is set via the right-click edit flow, not the main mixer panel.

**Device picker:**
- Dropdown for input device (real mic) and output device (virtual device).
- Available in a Settings section or persistent header bar.

---

## Global Hotkeys

- Implemented via `tauri-plugin-global-shortcut`.
- Each button supports one optional hotkey combination.
- Hotkeys are registered/deregistered dynamically as buttons are added, edited, or deleted.
- Hotkeys fire even when the app is minimized to tray.
- Duplicate hotkey assignments are rejected at assignment time with a UI error message.

---

## System Tray & App Lifecycle

- Closing the window minimizes to tray; it does not quit the app.
- The audio engine continues running in the background.
- Quit is only available from the tray right-click menu.
- Single instance enforced via `tauri-plugin-single-instance` — launching a second instance focuses the existing window.

**Tray right-click menu:**
- Show window
- Mute mic (toggle)
- Quit

**Tray icon states:**
- Default: static mic/soundboard icon
- Sound playing: visual indicator (e.g. colored dot or badge)

---

## Supported Audio Formats

MP3, OGG Vorbis, WAV, FLAC — all handled by `rodio`.

---

## Out of Scope

- Recording audio
- Streaming or network audio
- VST/audio plugin support
- Voice effects or pitch shifting
- Cloud sync of soundboard config
