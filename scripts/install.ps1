# install.ps1 — Install system dependencies for Microphone Soundboard (Windows)
# Run from an elevated (Administrator) PowerShell prompt:
#   Set-ExecutionPolicy RemoteSigned -Scope Process; .\scripts\install.ps1

#Requires -RunAsAdministrator

$ErrorActionPreference = 'Stop'

function Info    { param($msg) Write-Host "[info] $msg"  -ForegroundColor Green }
function Warn    { param($msg) Write-Host "[warn] $msg"  -ForegroundColor Yellow }
function Heading { param($msg) Write-Host "`n=== $msg ===" -ForegroundColor Cyan }

Heading "Microphone Soundboard — Windows Installer"

# ── Winget ────────────────────────────────────────────────────────────────────
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
    Warn "winget not found. Install the App Installer from the Microsoft Store, then re-run."
    exit 1
}

# ── Rust ──────────────────────────────────────────────────────────────────────
Heading "Rust toolchain"
if (Get-Command rustup -ErrorAction SilentlyContinue) {
    Info "rustup already installed — updating"
    rustup update stable
} else {
    Info "Installing Rust via rustup-init"
    winget install --id Rustlang.Rustup -e --silent
    $env:Path += ";$env:USERPROFILE\.cargo\bin"
    Info "Rust installed. You may need to restart your terminal."
}
Info "Rust version: $(rustc --version)"

# ── Node.js ───────────────────────────────────────────────────────────────────
Heading "Node.js"
if (Get-Command node -ErrorAction SilentlyContinue) {
    $nodeVersion = (node --version).TrimStart('v').Split('.')[0]
    if ([int]$nodeVersion -lt 20) {
        Warn "Node.js $nodeVersion found — Node 20+ is required."
        Info "Installing Node.js 20 LTS"
        winget install --id OpenJS.NodeJS.LTS -e --silent
        $env:Path += ";$env:ProgramFiles\nodejs"
    } else {
        Info "Node.js $(node --version) already installed"
    }
} else {
    Info "Installing Node.js 20 LTS"
    winget install --id OpenJS.NodeJS.LTS -e --silent
    $env:Path += ";$env:ProgramFiles\nodejs"
}

# ── WebView2 ──────────────────────────────────────────────────────────────────
Heading "WebView2 Runtime"
$wv2Key = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
if (Test-Path $wv2Key) {
    Info "WebView2 already installed"
} else {
    Info "Installing WebView2 Runtime"
    winget install --id Microsoft.EdgeWebView2Runtime -e --silent
}

# ── Microsoft C++ Build Tools ─────────────────────────────────────────────────
Heading "Microsoft C++ Build Tools"
$vsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$hasCpp = $false
if (Test-Path $vsWhere) {
    $installs = & $vsWhere -products * -requires Microsoft.VisualCpp.Tools.HostX64.TargetX64 -format json 2>$null
    if ($installs -and $installs -ne '[]') { $hasCpp = $true }
}
if ($hasCpp) {
    Info "C++ Build Tools already installed"
} else {
    Info "Installing Microsoft C++ Build Tools (this may take a few minutes)"
    winget install --id Microsoft.VisualStudio.2022.BuildTools -e --silent `
        --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
    Warn "A system restart may be required before building."
}

# ── VB-Cable (virtual audio device) ──────────────────────────────────────────
Heading "Virtual audio device (VB-Cable)"
$vbAudio = Get-WmiObject Win32_SoundDevice 2>$null | Where-Object { $_.Name -like "*VB-Audio*" -or $_.Name -like "*CABLE*" }
if ($vbAudio) {
    Info "VB-Cable already installed"
} else {
    Warn "VB-Cable is not detected."
    Warn "Download and install it manually from: https://vb-audio.com/Cable/"
    Warn "After installing, REBOOT your PC, then select 'CABLE Input' as the"
    Warn "output device in Microphone Soundboard."
    $open = Read-Host "Open the VB-Cable download page now? [y/N]"
    if ($open -match '^[Yy]') {
        Start-Process "https://vb-audio.com/Cable/"
    }
}

# ── npm dependencies ──────────────────────────────────────────────────────────
Heading "npm dependencies"
$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot
npm install
Info "npm dependencies installed"

# ── Done ──────────────────────────────────────────────────────────────────────
Heading "Done"
Info "Run the app in development mode:"
Write-Host "  npm run tauri dev"
Write-Host ""
Info "Build a production bundle:"
Write-Host "  npm run tauri build"
