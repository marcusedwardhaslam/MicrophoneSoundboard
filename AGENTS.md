# Agent Guide — Microphone Soundboard

This file describes the codebase conventions and important facts for AI coding agents working on this project.

---

## Stack

| Layer | Technology |
|---|---|
| Frontend | React 19, TypeScript, Vite 7, Zustand 5 |
| Desktop runtime | Tauri 2 |
| Backend | Rust (stable), cpal, rodio, ringbuf |

---

## Architecture

### Frontend → Backend communication

All Tauri commands are wrapped in `src/invoke.ts` as typed functions. Always add new commands there rather than calling `invoke()` directly in components.

**Tauri v2 key naming**: `invoke()` arguments must use **camelCase** keys. Tauri's macro converts them to snake_case on the Rust side automatically. Never pass snake_case keys from TypeScript.

```ts
// Correct
invoke('add_button', { pageId, label, filePath })

// Wrong — will fail with "missing required key pageId"
invoke('add_button', { page_id: pageId, file_path: filePath })
```

### Global state

`src/store.ts` uses Zustand. The store holds:
- `config` — the full `Config` struct mirrored from Rust
- `activePageId` — which page tab is selected
- `refreshConfig()` — re-fetches config from Rust after any mutation

After any command that mutates config (add/delete button, add/delete page, etc.) always call `refreshConfig()`.

### Audio pipeline

```
Microphone (cpal input stream)
  → ring buffer (ringbuf HeapRb<f32>)
    → output callback (cpal output stream)
      → mixed with SoundPlayer samples
        → virtual audio device
```

Key files:
- `src-tauri/src/audio/engine.rs` — spawns the audio thread, dispatches `AudioCommand`
- `src-tauri/src/audio/capture.rs` — microphone input stream
- `src-tauri/src/audio/output.rs` — output stream, per-frame mixing
- `src-tauri/src/audio/mixer.rs` — `MixerState`, `SoundPlayer`, `AtomicF32`
- `src-tauri/src/audio/decode.rs` — decodes audio files to `Vec<f32>` via rodio

**Channel handling**: The output callback iterates per *frame* (chunk of `out_channels` samples). It reads exactly `in_channels` mic samples per frame and averages them to mono before spreading across output channels. This avoids the ring buffer starvation that causes robotic audio.

### Config persistence

Config is stored as JSON at:
- macOS: `~/Library/Application Support/MicrophoneSoundboard/config.json`
- Linux: `~/.config/MicrophoneSoundboard/config.json`
- Windows: `%APPDATA%\MicrophoneSoundboard\config.json`

`src-tauri/src/config/mod.rs` handles load/save. `src-tauri/src/state.rs` holds the `Mutex<Config>` and calls `save_config()` after every mutation.

---

## Adding a New Tauri Command

1. Add the handler function in `src-tauri/src/commands.rs` with `#[tauri::command]`
2. Register it in the `.invoke_handler(tauri::generate_handler![...])` list in `src-tauri/src/lib.rs`
3. Add a typed wrapper in `src/invoke.ts` using camelCase argument keys
4. Use `api.yourCommand(...)` from frontend components

---

## Capabilities / Permissions

Tauri v2 permissions are declared in `src-tauri/capabilities/default.json`. If a plugin command fails with a permission error, add the appropriate `plugin:allow-xyz` entry there.

Current permissions: `core:default`, `dialog:default`, `global-shortcut:default`.

---

## Virtual Audio Device

The app routes output through a virtual audio device so voice chat software receives both mic and soundboard audio.

| Platform | Supported device | Setup |
|---|---|---|
| macOS | BlackHole | Install via Homebrew, select in app |
| Windows | VB-Cable, CABLE Input | Install manually, select in app |
| Linux | PipeWire / PulseAudio | App creates a virtual source via `pactl` |

Detection is in `src-tauri/src/audio/virtual_device.rs`. The Setup Wizard (`src/components/SetupWizard.tsx`) guides users through selection.

---

## Running Tests

```bash
# Rust unit tests
cd src-tauri && cargo test

# TypeScript type-check
npm run build
```

---

## Common Pitfalls

- **Robotic mic audio**: caused by consuming one ring buffer sample per output sample instead of one per output frame. See `output.rs` — always iterate `data.chunks_mut(out_channels)`.
- **"missing required key"**: camelCase vs snake_case in `invoke()` args (see above).
- **Silent addButton failure**: `ButtonGrid.tsx` wraps `addButton` in try/catch and shows `alert()` on error — check the alert message first.
- **Device change**: changing input/output devices currently requires an app restart (`engine.rs` logs this). The audio thread does not hot-swap devices.
