#Requires -Version 5.1
<#
  Apex Polaris VI (RX 580 Edition) - Lanzador Portable Multi-PC
  Creado por Victor de Jesus (BVX LAB)
  Aplica el preset dorado optimizado para AMD RX 580 (Polaris GCN4) + Ryzen 6C/12T + 16 GB RAM
  conservando la carpeta del juego que el usuario elija en su propia PC.
#>
$ErrorActionPreference = 'Stop'

$root      = $PSScriptRoot
$appDir    = Join-Path $root 'runtime'
if (-not (Test-Path -LiteralPath (Join-Path $appDir 'OldWolf.exe'))) {
    $appDir = $root
}
$exePath   = Join-Path $appDir 'OldWolf.exe'
$presetDir = Join-Path $root 'preset'

if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
    throw "No se encontro OldWolf.exe en: $exePath"
}

$owDir = Join-Path $env:LOCALAPPDATA 'OldWolf'
$rxDir = Join-Path $env:LOCALAPPDATA 'victory-rx580'
New-Item -ItemType Directory -Force -Path $owDir, $rxDir | Out-Null

# Preservar GameFolder si el usuario ya lo eligio antes en su PC
$existingGameFolder = ""
$targetSettings = Join-Path $owDir 'settings.json'
if (Test-Path -LiteralPath $targetSettings -PathType Leaf) {
    try {
        $old = Get-Content -LiteralPath $targetSettings -Raw | ConvertFrom-Json
        if ($old.GameFolder -and (Test-Path -LiteralPath $old.GameFolder)) {
            $existingGameFolder = $old.GameFolder
        }
    } catch {}
}

# Aplicar preset dorado Apex Polaris VI
$presetSettings = Get-Content -LiteralPath (Join-Path $presetDir 'settings.json') -Raw | ConvertFrom-Json
if ($existingGameFolder) {
    $presetSettings.GameFolder = $existingGameFolder
}
$presetSettings | ConvertTo-Json -Depth 5 | Set-Content -Path $targetSettings -Encoding UTF8

Copy-Item -LiteralPath (Join-Path $presetDir 'modmenu.json')    -Destination (Join-Path $rxDir 'modmenu.json')    -Force
Copy-Item -LiteralPath (Join-Path $presetDir 'skip.txt')        -Destination (Join-Path $rxDir 'skip.txt')        -Force
Copy-Item -LiteralPath (Join-Path $presetDir 'write-sites.txt') -Destination (Join-Path $rxDir 'write-sites.txt') -Force

Write-Host "==================================================================" -ForegroundColor Cyan
Write-Host "  APEX POLARIS VI (RX 580 Edition) - Preset Dorado Aplicado" -ForegroundColor Green
Write-Host "  - Same-Card Frame Gen 2x desbloqueado (~2.1 ms en RX 580)" -ForegroundColor Green
Write-Host "  - 30+ flags de rendimiento (RELAY=2, MESH_BATCH=16, RECOMP=1)" -ForegroundColor Green
Write-Host "  - Skips invisibles (cableshadow, bvhskin, sptrace) + Audio ON" -ForegroundColor Green
Write-Host "==================================================================" -ForegroundColor Cyan

Start-Process -FilePath $exePath -WorkingDirectory $appDir
