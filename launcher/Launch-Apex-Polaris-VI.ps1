#Requires -Version 5.1
<#
  Apex Polaris VI (RX 580 Edition) - Portable Launcher
  Author: Victor de Jesus (BVX LAB / @Wwb-Daniel)
  Launches ApexPolarisVI.exe with the verified Zero-Freeze RX 580 Driving Profile
  for AMD Radeon RX 580 / 2048SP (8 GB Polaris GCN4) + 16 GB RAM.
#>
$ErrorActionPreference = 'Stop'

$root      = $PSScriptRoot
$launcher  = Join-Path $root 'ApexPolarisVI.exe'
if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    $parent = Split-Path -Parent $root
    $launcher = Join-Path $parent 'ApexPolarisVI.exe'
}

if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    throw "ApexPolarisVI.exe not found next to this script."
}

Write-Host "==================================================================" -ForegroundColor Cyan
Write-Host "  APEX POLARIS VI (v2.0.0 - RX 580 Zero-Freeze Edition)" -ForegroundColor Green
Write-Host "  - 1024-shard texture_layout CPU cache + VICTORY_LEGACY_MUL_ADD_ZERO=1" -ForegroundColor Green
Write-Host "  - Anti-freeze driving profile (16 GB RAM / 8 GB Polaris VRAM)" -ForegroundColor Green
Write-Host "==================================================================" -ForegroundColor Cyan

Start-Process -FilePath $launcher -WorkingDirectory (Split-Path -Parent $launcher)
