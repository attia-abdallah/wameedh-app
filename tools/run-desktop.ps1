# Opens the app in its real desktop window (Tauri, as it ships on Windows and Linux),
# with no Claude session needed. It shows the current code and reloads by itself when
# a file changes. Each opening starts as a first install (language, terms, sign-in). Use: right-click > Run with PowerShell, or
# `powershell -File tools\run-desktop.ps1`. The first run compiles for a few minutes.

$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$ui = Join-Path $root "crates\ui"

# The window loads the page from the dev server on port 1420; start it unless it runs.
$busy = Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue
if (-not $busy) {
    Start-Process powershell -ArgumentList "-NoExit", "-Command", "Set-Location '$ui'; trunk serve --port 1420" -WindowStyle Minimized
    Write-Host "Starting the dev server..."
    while (-not (Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue)) { Start-Sleep -Seconds 2 }
}

# Every opening starts as a first install: language, terms, theme and sign-in forgotten.
$env:WAMEEDH_FRESH = "1"
Set-Location $root
cargo run -p wameedh
