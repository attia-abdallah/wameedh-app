# Opens the app in its real desktop window (Tauri, as it ships on Windows and Linux),
# with no Claude session needed. It opens the last build that worked, kept in
# target\desktop-site, so code being changed can't stop it from opening. With no kept build,
# it makes one first (a few minutes). To open the code as it is now: run-desktop.ps1 -Fresh.
# Each opening starts as a first install (language, terms, sign-in).
# Use: the Wameedh shortcut, or right-click > Run with PowerShell.

param([switch]$Fresh)

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$site = Join-Path $root "target\desktop-site"
$exe = Join-Path $root "target\debug\wameedh.exe"

# The shortcut hides this window: what goes wrong is said in a message.
function Show-Problem($text) {
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show($text, "Wameedh") | Out-Null
}

if ($Fresh -or -not (Test-Path (Join-Path $site "index.html"))) {
    # A build that fails leaves the kept one as it was.
    Push-Location (Join-Path $root "crates\ui")
    trunk build --dist $site
    Pop-Location
    if (-not (Test-Path (Join-Path $site "index.html"))) {
        Show-Problem "The app didn't build, and there is no earlier build to open."
        exit 1
    }
}
if ($Fresh -or -not (Test-Path $exe)) {
    Push-Location $root
    cargo build -p wameedh
    Pop-Location
    if (-not (Test-Path $exe)) {
        Show-Problem "The app's window didn't build."
        exit 1
    }
}

# The window loads the page from port 1420; serve the kept build unless something already does.
if (-not (Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue)) {
    $serve = Join-Path $PSScriptRoot "serve-site.py"
    Start-Process python -ArgumentList "`"$serve`"", "`"$site`"", "1420" -WindowStyle Hidden
    for ($i = 0; $i -lt 40; $i++) {
        if (Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue) { break }
        Start-Sleep -Milliseconds 250
    }
}

# Every opening starts as a first install: language, terms, theme and sign-in forgotten.
$env:WAMEEDH_FRESH = "1"
& $exe
