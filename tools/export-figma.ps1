<#
Exports the Wameedh design from Figma into design/screens/ as images, with an index.

You run it yourself; the token never goes into any file.
  1. Figma (browser) > your avatar > Settings > Security > Personal access tokens >
     Generate new token, scope "File content: Read-only". Copy it.
  2. In PowerShell, in the wameedh folder:
       $env:FIGMA_TOKEN = Read-Host "Figma token"      (paste, Enter)
       powershell -ExecutionPolicy Bypass -File tools\export-figma.ps1
  3. When it ends, close the window (the token goes with it), and you can delete the token in Figma.

Options:
  -Scope NightEn   Night, English, every screen and state, phone and PC (default, about 1,900 images)
  -Scope Night     Night in English, Arabic and French (about 5,600 images)
  -Scope All       everything (about 9,300 images, roughly 1 GB: too big for the repo)
  -Format jpg|png  jpg by default (much smaller; the screens are flat dark UI)
  -Scale 1         1 = real size (393 wide on phone, 1440 on PC)
Running it again only downloads what is missing, so it can be stopped and restarted.
#>
param(
  [ValidateSet('NightEn','Night','All')] [string]$Scope = 'NightEn',
  [ValidateSet('jpg','png')] [string]$Format = 'jpg',
  [double]$Scale = 1,
  [string]$FileKey = '3uarixcxdouE5SGY4vUOf7'
)
$ErrorActionPreference = 'Stop'
if (-not $env:FIGMA_TOKEN) { Write-Host 'Set $env:FIGMA_TOKEN first (see the top of this file).'; exit 1 }
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'design\screens'
New-Item -ItemType Directory -Force $out | Out-Null
$headers = @{ 'X-Figma-Token' = $env:FIGMA_TOKEN }

function Invoke-Figma($url) {
  for ($try = 0; $try -lt 6; $try++) {
    try { return Invoke-RestMethod -Uri $url -Headers $headers -TimeoutSec 300 }
    catch {
      $code = $_.Exception.Response.StatusCode.value__
      if ($code -eq 429 -or $code -ge 500) { $wait = [math]::Pow(2, $try) * 10; Write-Host "  Figma said $code, waiting $wait s"; Start-Sleep -Seconds $wait }
      else { throw }
    }
  }
  throw "Figma kept failing on $url"
}
function Get-SafeName($s) { ($s -replace '[\\/:*?"<>|]', '-' -replace '\s+', ' ').Trim() }

Write-Host 'Reading the file structure from Figma...'
$file = Invoke-Figma "https://api.figma.com/v1/files/$FileKey`?depth=3"
$pattern = switch ($Scope) {
  'NightEn' { ' / night / en / ' }
  'Night'   { ' / night / (en|ar|fr) / ' }
  'All'     { ' / (night|frostlight) / (en|ar|fr) / ' }
}
$items = New-Object System.Collections.Generic.List[object]
foreach ($page in $file.document.children) {
  if ($page.name -notmatch '^(P\d|2 Patterns|4 Directions)') { continue }
  $nodes = @()
  foreach ($c in $page.children) { if ($c.type -eq 'SECTION') { $nodes += $c.children } else { $nodes += $c } }
  foreach ($f in $nodes) {
    if ($f.type -ne 'FRAME') { continue }
    if ($page.name -notmatch '^4 Directions' -and $f.name -notmatch $pattern) { continue }
    $parts = $f.name -split ' / '
    $dir = Join-Path $out (Get-SafeName $page.name)
    $fileName = (Get-SafeName (($parts | ForEach-Object { $_.Trim() }) -join ' -- ')) + ".$Format"
    $items.Add([pscustomobject]@{
      id = $f.id; page = $page.name; screen = $parts[0].Trim()
      device = if ($parts.Count -gt 1) { $parts[1].Trim() } else { '' }
      theme  = if ($parts.Count -gt 2) { $parts[2].Trim() } else { '' }
      lang   = if ($parts.Count -gt 3) { $parts[3].Trim() } else { '' }
      state  = if ($parts.Count -gt 4) { ($parts[4..($parts.Count-1)] -join ' / ').Trim() } else { '' }
      dir = $dir; path = (Join-Path $dir $fileName)
      file = ((Get-SafeName $page.name) + '/' + $fileName)
      link = "https://www.figma.com/design/$FileKey/?node-id=" + ($f.id -replace ':', '-')
    })
  }
}
Write-Host "$($items.Count) frames in scope '$Scope'."

$todo = @($items | Where-Object { -not (Test-Path $_.path) })
Write-Host "$($todo.Count) still to download."
$wc = New-Object System.Net.WebClient
$batch = 40
for ($i = 0; $i -lt $todo.Count; $i += $batch) {
  $chunk = $todo[$i..([math]::Min($i + $batch, $todo.Count) - 1)]
  $ids = ($chunk | ForEach-Object { $_.id }) -join ','
  $res = Invoke-Figma "https://api.figma.com/v1/images/$FileKey`?ids=$([uri]::EscapeDataString($ids))&format=$Format&scale=$Scale"
  foreach ($it in $chunk) {
    $url = $res.images.($it.id)
    if (-not $url) { Write-Host "  no image for $($it.file)"; continue }
    New-Item -ItemType Directory -Force $it.dir | Out-Null
    $wc.DownloadFile($url, $it.path)
  }
  Write-Host ("  {0} of {1}" -f [math]::Min($i + $batch, $todo.Count), $todo.Count)
}

$items | Select-Object page, screen, device, theme, lang, state, file, link |
  Export-Csv -NoTypeInformation -Encoding UTF8 (Join-Path $out 'index.csv')
Write-Host "Done. Images in design\screens, list in design\screens\index.csv"
