# uninstall.ps1 — Remove Microphone Soundboard data from Windows
# Does NOT uninstall Rust, Node.js, build tools, or VB-Cable.
# Run from a PowerShell prompt (admin not required):
#   Set-ExecutionPolicy RemoteSigned -Scope Process; .\scripts\uninstall.ps1

$ErrorActionPreference = 'Stop'

function Info    { param($msg) Write-Host "[info] $msg"  -ForegroundColor Green }
function Warn    { param($msg) Write-Host "[warn] $msg"  -ForegroundColor Yellow }
function Heading { param($msg) Write-Host "`n=== $msg ===" -ForegroundColor Cyan }

Heading "Microphone Soundboard — Windows Uninstaller"

# ── Remove app config ─────────────────────────────────────────────────────────
Heading "Application config"
$configDir = Join-Path $env:APPDATA "MicrophoneSoundboard"

if (Test-Path $configDir) {
    $confirm = Read-Host "Delete config directory '$configDir'? [y/N]"
    if ($confirm -match '^[Yy]') {
        Remove-Item -Recurse -Force $configDir
        Info "Removed $configDir"
    } else {
        Info "Skipped config removal"
    }
} else {
    Info "Config directory not found — nothing to remove"
}

# ── Remove installed app bundle (if installed via .msi / .exe) ────────────────
Heading "Application bundle"
$appName = "MicrophoneSoundboard"
$installed = Get-Package -Name "*$appName*" -ErrorAction SilentlyContinue
if ($installed) {
    $confirm = Read-Host "Uninstall application '$($installed.Name)'? [y/N]"
    if ($confirm -match '^[Yy]') {
        Uninstall-Package -Name $installed.Name -Force
        Info "Application uninstalled"
    } else {
        Info "Skipped application uninstall"
    }
} else {
    Info "No installed application bundle found (dev build — nothing to uninstall)"
}

# ── Note about VB-Cable ───────────────────────────────────────────────────────
Heading "Virtual audio device (VB-Cable)"
Warn "VB-Cable is shared software — this script does not remove it automatically."
Warn "To uninstall VB-Cable, run its uninstaller from:"
Warn "  Control Panel > Programs > VB-Audio Virtual Cable > Uninstall"

# ── Done ──────────────────────────────────────────────────────────────────────
Heading "Done"
Info "Microphone Soundboard data has been removed."
