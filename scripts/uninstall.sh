#!/usr/bin/env bash
# uninstall.sh — Remove Microphone Soundboard data and virtual audio device
# Does NOT uninstall Rust, Node.js, or system build tools.

set -euo pipefail

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BOLD='\033[1m'
NC='\033[0m'

info()    { echo -e "${GREEN}[info]${NC} $*"; }
warn()    { echo -e "${YELLOW}[warn]${NC} $*"; }
heading() { echo -e "\n${BOLD}=== $* ===${NC}"; }

OS="$(uname -s)"

heading "Microphone Soundboard — Uninstaller"

# ── Remove app config ─────────────────────────────────────────────────────────
heading "Application config"
if [ "$OS" = "Darwin" ]; then
    CONFIG_DIR="$HOME/Library/Application Support/MicrophoneSoundboard"
else
    CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/MicrophoneSoundboard"
fi

if [ -d "$CONFIG_DIR" ]; then
    read -rp "Delete config directory '$CONFIG_DIR'? [y/N] " confirm
    if [[ "$confirm" =~ ^[Yy]$ ]]; then
        rm -rf "$CONFIG_DIR"
        info "Removed $CONFIG_DIR"
    else
        info "Skipped config removal"
    fi
else
    info "Config directory not found — nothing to remove"
fi

# ── macOS: remove BlackHole ───────────────────────────────────────────────────
if [ "$OS" = "Darwin" ]; then
    heading "Virtual audio device (BlackHole)"
    if system_profiler SPAudioDataType 2>/dev/null | grep -qi "blackhole"; then
        if command -v brew &>/dev/null && brew list blackhole-2ch &>/dev/null 2>&1; then
            read -rp "Uninstall BlackHole 2ch via Homebrew? [y/N] " confirm
            if [[ "$confirm" =~ ^[Yy]$ ]]; then
                brew uninstall blackhole-2ch
                info "BlackHole 2ch uninstalled"
            else
                info "Skipped BlackHole removal"
            fi
        else
            warn "BlackHole was not installed via Homebrew."
            warn "Uninstall it manually using the BlackHole uninstaller package."
        fi
    else
        info "BlackHole not detected — nothing to remove"
    fi
fi

# ── Linux: remove PulseAudio virtual source ───────────────────────────────────
if [ "$OS" = "Linux" ]; then
    heading "Virtual audio device (PulseAudio/PipeWire)"
    if command -v pactl &>/dev/null; then
        SINK_ID=$(pactl list short modules 2>/dev/null | awk '/soundboard_virtual_sink/{print $1}' | head -1)
        SRC_ID=$(pactl list short modules 2>/dev/null | awk '/soundboard_virtual/{print $1}' | grep -v "$SINK_ID" | head -1 || true)

        if [ -n "$SINK_ID" ] || [ -n "$SRC_ID" ]; then
            read -rp "Remove soundboard PulseAudio virtual modules? [y/N] " confirm
            if [[ "$confirm" =~ ^[Yy]$ ]]; then
                [ -n "$SRC_ID" ]  && pactl unload-module "$SRC_ID"  && info "Unloaded virtual source module $SRC_ID"
                [ -n "$SINK_ID" ] && pactl unload-module "$SINK_ID" && info "Unloaded virtual sink module $SINK_ID"
            else
                info "Skipped virtual module removal"
            fi
        else
            info "No soundboard virtual audio modules found"
        fi
    else
        warn "pactl not found — skipping virtual device removal"
    fi
fi

# ── Done ──────────────────────────────────────────────────────────────────────
heading "Done"
info "Microphone Soundboard data has been removed."
info "The application bundle itself must be deleted manually if installed."
