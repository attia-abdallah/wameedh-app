# Runs the app on this PC and opens it in the browser, with no Claude session needed.
# It rebuilds and reloads the page by itself whenever a file changes.
# Use: right-click > Run with PowerShell, or `powershell -File tools\run-app.ps1`.
# If Claude's session is already serving it, just open http://localhost:1420 instead.

$ui = Join-Path $PSScriptRoot "..\crates\ui"
Set-Location $ui
trunk serve --port 1420 --open
