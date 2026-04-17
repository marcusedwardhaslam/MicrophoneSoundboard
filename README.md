# Microphone Soundboard

A desktop soundboard that routes both your microphone and sound effects to a **virtual audio device**, so anything you hear also goes to your voice chat. Built with Tauri 2, React, and Rust.

---

## Features

- Play audio files (MP3, OGG, WAV, FLAC) over your mic in real time
- Per-button volume control and global keyboard shortcuts (hotkeys)
- Ducking — mic volume automatically lowers while a sound plays
- Multi-page button grid
- System tray with mute shortcut
- Config persisted to disk (`~/Library/Application Support/MicrophoneSoundboard/config.json` on macOS)

---

## Requirements

### All platforms
- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/) (stable toolchain)
- [Tauri CLI v2](https://tauri.app/start/prerequisites/)

### macOS
- [BlackHole](https://existential.audio/blackhole/) — free virtual audio driver  
  Install via Homebrew: `brew install blackhole-2ch`
- Xcode Command Line Tools: `xcode-select --install`

### Windows
- [VB-Cable](https://vb-audio.com/Cable/) — free virtual audio cable (install then reboot)
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload
- [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (pre-installed on Windows 11)

### Linux
- PipeWire or PulseAudio (the app can create a virtual source automatically via the Setup Wizard)
- `libasound2-dev`, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`

---

## Quick Start

```bash
# 1. Install dependencies
npm install

# 2. Run in development mode (hot-reload)
npm run tauri dev

# 3. Build a production bundle
npm run tauri build
```

---

## Installation Scripts

Platform-specific scripts are provided to install system dependencies and set up the virtual audio device.

| Script | Platform | Purpose |
|---|---|---|
| `scripts/install.sh` | macOS / Linux | Install system deps + virtual audio device |
| `scripts/install.ps1` | Windows | Install system deps + VB-Cable |
| `scripts/uninstall.sh` | macOS / Linux | Remove virtual audio device + app config |
| `scripts/uninstall.ps1` | Windows | Remove app config |

---

## Project Structure

```
MicrophoneSoundboard/
├── src/                        # React frontend
│   ├── components/
│   │   ├── ButtonGrid.tsx      # Sound button grid + add-button UI
│   │   ├── SoundButton.tsx     # Individual sound button
│   │   ├── SoundboardPanel.tsx # Page tabs + grid layout
│   │   ├── MixerPanel.tsx      # Mic / duck / master level sliders
│   │   ├── Header.tsx          # Top bar
│   │   ├── MainLayout.tsx      # Root layout
│   │   ├── PageTab.tsx         # Tab component
│   │   ├── SetupWizard.tsx     # First-run virtual device setup
│   │   └── ButtonContextMenu.tsx
│   ├── invoke.ts               # Typed wrappers for all Tauri commands
│   ├── store.ts                # Zustand global state
│   └── types.ts                # Shared TypeScript types
└── src-tauri/                  # Rust backend
    └── src/
        ├── commands.rs         # All Tauri command handlers
        ├── state.rs            # AppState (config + audio engine handle)
        ├── config/
        │   ├── mod.rs          # Load / save config JSON
        │   └── types.rs        # Config, Page, Button structs
        └── audio/
            ├── engine.rs       # Audio thread, command dispatch
            ├── capture.rs      # Microphone input stream (cpal)
            ├── output.rs       # Output stream + mixer callback
            ├── mixer.rs        # MixerState, SoundPlayer, AtomicF32
            ├── decode.rs       # Decode audio files via rodio
            ├── devices.rs      # List input/output devices
            └── virtual_device.rs  # Detect / create virtual audio device
```

---

## Dependencies

### Frontend (`package.json`)

| Package | Version | Purpose |
|---|---|---|
| `@tauri-apps/api` | ^2.10 | Invoke Rust commands, listen to events |
| `@tauri-apps/plugin-dialog` | ^2.7 | Native file-open dialog |
| `@tauri-apps/plugin-opener` | ^2 | Open URLs / files |
| `react` / `react-dom` | ^19 | UI framework |
| `zustand` | ^5 | Lightweight global state |

### Backend (`Cargo.toml`)

| Crate | Purpose |
|---|---|
| `tauri` | Desktop app runtime |
| `tauri-plugin-global-shortcut` | System-wide hotkeys |
| `tauri-plugin-single-instance` | Prevent duplicate app windows |
| `tauri-plugin-dialog` | File picker |
| `cpal` | Cross-platform audio I/O |
| `rodio` | Audio file decoding (MP3, OGG, WAV, FLAC) |
| `ringbuf` | Lock-free ring buffer for mic → output |
| `crossbeam-channel` | Command channel to audio thread |
| `serde` / `serde_json` | Config serialisation |
| `uuid` | Generate unique IDs for pages and buttons |
| `dirs` | Locate OS config directory |

---

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) with:
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
- [ESLint](https://marketplace.visualstudio.com/items?itemName=dbaeumer.vscode-eslint)
