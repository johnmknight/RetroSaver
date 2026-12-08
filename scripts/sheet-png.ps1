# Render the Gotham Skyline contact sheet and a finished city OFFSCREEN (no
# window is opened), and save both as PNGs: the sheet under docs\screenshots
# and the city check in a folder for working pictures beside this
# repository (RetroSaverReference\gotham by default; -Reference points
# elsewhere). Neither is kept in the repository.
#
# The examples write BMP, because a BMP can be written with no image
# library at all. This converts them to PNG, which is what the README and
# an image viewer want, and deletes the BMPs.
#
# Usage:  powershell -ExecutionPolicy Bypass -File scripts\sheet-png.ps1 [-Seed 1]
param([int]$Seed = 1, [string]$Reference = '')

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
if (-not $Reference) { $Reference = Join-Path (Split-Path -Parent $root) 'RetroSaverReference\gotham' }
New-Item -ItemType Directory -Force $Reference | Out-Null
Add-Type -AssemblyName System.Drawing

function Convert-BmpToPng([string]$Bmp, [string]$Png) {
    $image = [System.Drawing.Bitmap]::FromFile($Bmp)
    $image.Save($Png, [System.Drawing.Imaging.ImageFormat]::Png)
    $image.Dispose()
    Remove-Item $Bmp
}

cargo run --release --example sheet -- "$root\docs\screenshots\gotham-buildings.bmp" 480 270 $Seed
Convert-BmpToPng "$root\docs\screenshots\gotham-buildings.bmp" "$root\docs\screenshots\gotham-buildings.png"

cargo run --release --example cities -- "$Reference\gotham-city-check.bmp" 1 1 1920 1080 $Seed
Convert-BmpToPng "$Reference\gotham-city-check.bmp" "$Reference\gotham-city-check.png"
