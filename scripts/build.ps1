# Build every screensaver and produce dist\<Name>.scr for each.
#
# A .scr is just a renamed .exe, so "packaging" is one copy per screensaver.
#
# Usage, from anywhere:
#   powershell -File scripts\build.ps1

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')

Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    foreach ($saver in $Savers.Values) {
        $scr = Join-Path $dist $saver.Scr
        Copy-Item (Join-Path $root "target\release\$($saver.Bin).exe") $scr -Force
        $size = [math]::Round((Get-Item $scr).Length / 1KB)
        Write-Host "Built $scr ($size KB)"
        # Files the screensaver loads from its own folder at run time.
        foreach ($extra in $saver.Extras) {
            Copy-Item (Join-Path $root $extra) $dist -Force
            Write-Host "  with $(Split-Path -Leaf $extra)"
        }
    }
}
finally {
    Pop-Location
}
