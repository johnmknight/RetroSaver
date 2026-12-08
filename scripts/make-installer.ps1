# Build RetroSaver's Windows installer: installer\Output\RetroSaver-Setup-<version>.exe
#
# Builds the screensavers first (scripts\build.ps1), then compiles
# installer\RetroSaver.iss with Inno Setup 6, passing the version from
# Cargo.toml. Needs Inno Setup 6 (https://jrsoftware.org/isinfo.php;
# `winget install JRSoftware.InnoSetup`).
#
# Usage:
#   powershell -File scripts\make-installer.ps1

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

$iscc = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 not found. Install it: winget install JRSoftware.InnoSetup" }

$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
Write-Host "RetroSaver $version"

& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) { throw "build.ps1 failed" }

& $iscc "/DAppVersion=$version" (Join-Path $root 'installer\RetroSaver.iss')
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed" }

$out = Join-Path $root "installer\Output\RetroSaver-Setup-$version.exe"
Write-Host ("Built {0} ({1:N1} MB)" -f $out, ((Get-Item $out).Length / 1MB))
