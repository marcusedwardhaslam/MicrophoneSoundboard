#!/usr/bin/env bash
# install.sh — Install system dependencies for Microphone Soundboard
# Supports: macOS, Ubuntu/Debian, Arch Linux, Fedora/RHEL

set -euo pipefail

BOLD='\033[1m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

info()    { echo -e "${GREEN}[info]${NC} $*"; }
warn()    { echo -e "${YELLOW}[warn]${NC} $*"; }
error()   { echo -e "${RED}[error]${NC} $*" >&2; exit 1; }
heading() { echo -e "\n${BOLD}=== $* ===${NC}"; }

# ── Detect OS ────────────────────────────────────────────────────────────────
OS="$(uname -s)"

heading "Microphone Soundboard — Installer"
echo "Detected OS: $OS"

# ── Rust ─────────────────────────────────────────────────────────────────────
heading "Rust toolchain"
if command -v rustup &>/dev/null; then
    info "rustup already installed — updating"
    rustup update stable
else
    info "Installing Rust via rustup"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    # shellcheck source=/dev/null
    source "$HOME/.cargo/env"
fi
info "Rust version: $(rustc --version)"

# ── Node.js ───────────────────────────────────────────────────────────────────
heading "Node.js"
if command -v node &>/dev/null; then
    NODE_MAJOR=$(node -e 'process.stdout.write(process.version.slice(1).split(".")[0])')
    if [ "$NODE_MAJOR" -lt 20 ]; then
        warn "Node.js $NODE_MAJOR found — Node 20+ is required. Please upgrade manually."
    else
        info "Node.js $(node --version) already installed"
    fi
else
    warn "Node.js not found. Install Node.js 20+ from https://nodejs.org/ and re-run this script."
    exit 1
fi

# ── macOS ─────────────────────────────────────────────────────────────────────
if [ "$OS" = "Darwin" ]; then
    heading "macOS dependencies"

    # Xcode Command Line Tools
    if ! xcode-select -p &>/dev/null; then
        info "Installing Xcode Command Line Tools"
        xcode-select --install
        echo "  -> Follow the dialog to complete installation, then re-run this script."
        exit 0
    else
        info "Xcode CLT already installed"
    fi

    # Homebrew
    if ! command -v brew &>/dev/null; then
        info "Installing Homebrew"
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    else
        info "Homebrew already installed"
    fi

    # BlackHole virtual audio device
    heading "Virtual audio device (BlackHole)"
    if system_profiler SPAudioDataType 2>/dev/null | grep -qi "blackhole"; then
        info "BlackHole already installed"
    else
        info "Installing BlackHole 2ch via Homebrew"
        brew install blackhole-2ch
        echo ""
        warn "ACTION REQUIRED: Open 'Audio MIDI Setup' and create a Multi-Output Device"
        warn "that includes both your speakers/headphones AND BlackHole 2ch."
        warn "Set that Multi-Output Device as your system output."
        warn "Then select BlackHole 2ch as the output device in Microphone Soundboard."
    fi

# ── Ubuntu / Debian ───────────────────────────────────────────────────────────
elif [ -f /etc/debian_version ]; then
    heading "Ubuntu/Debian system dependencies"
    sudo apt-get update -qq
    sudo apt-get install -y \
        build-essential \
        libasound2-dev \
        libwebkit2gtk-4.1-dev \
        libgtk-3-dev \
        libayatana-appindicator3-dev \
        librsvg2-dev \
        curl \
        wget \
        file \
        libssl-dev \
        libxdo-dev \
        pkg-config
    info "System dependencies installed"

    heading "Virtual audio device (PipeWire/PulseAudio)"
    warn "A virtual audio source will be created automatically by the app's Setup Wizard."
    warn "If PulseAudio is not running, install it: sudo apt-get install pulseaudio"

# ── Arch Linux ────────────────────────────────────────────────────────────────
elif [ -f /etc/arch-release ]; then
    heading "Arch Linux system dependencies"
    sudo pacman -Sy --needed --noconfirm \
        base-devel \
        alsa-lib \
        webkit2gtk-4.1 \
        gtk3 \
        libayatana-appindicator \
        librsvg \
        curl \
        wget \
        openssl \
        pkg-config
    info "System dependencies installed"

    heading "Virtual audio device (PipeWire/PulseAudio)"
    warn "A virtual audio source will be created automatically by the app's Setup Wizard."

# ── Fedora / RHEL ─────────────────────────────────────────────────────────────
elif [ -f /etc/fedora-release ] || [ -f /etc/redhat-release ]; then
    heading "Fedora/RHEL system dependencies"
    sudo dnf install -y \
        @development-tools \
        alsa-lib-devel \
        webkit2gtk4.1-devel \
        gtk3-devel \
        libayatana-appindicator-devel \
        librsvg2-devel \
        curl \
        wget \
        openssl-devel \
        pkg-config
    info "System dependencies installed"

    heading "Virtual audio device (PipeWire/PulseAudio)"
    warn "A virtual audio source will be created automatically by the app's Setup Wizard."

else
    warn "Unrecognised Linux distribution. Install the following packages manually:"
    warn "  alsa/ALSA dev headers, WebKitGTK 4.1, GTK3, libayatana-appindicator, librsvg"
fi

# ── npm dependencies ──────────────────────────────────────────────────────────
heading "npm dependencies"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
cd "$PROJECT_ROOT"
npm install
info "npm dependencies installed"

# ── Done ──────────────────────────────────────────────────────────────────────
heading "Done"
info "Run the app in development mode:"
echo "  npm run tauri dev"
echo ""
info "Build a production bundle:"
echo "  npm run tauri build"
