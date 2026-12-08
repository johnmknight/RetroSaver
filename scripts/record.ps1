# Record a few seconds of a screensaver running full screen, as an MP4.
#
# Starts the screensaver for real (/s), records one monitor with ffmpeg,
# then stops it. Needs ffmpeg on the PATH.
#
# NOTE: this blacks out every monitor while it records, and because it is the
# real screensaver, touching the mouse or keyboard ends it early. The script
# reports whether that happened.
#
# Usage:
#   powershell -File scripts\record.ps1 -Saver orions
#   powershell -File scripts\record.ps1 -Saver skyline -Seconds 10 -Monitor widest
#
# -Saver    which screensaver (see scripts\savers.ps1)
# -Seconds  length of the recording
# -Monitor  'widest' (default), 'primary', or a device name such as \\.\DISPLAY3
# -Name     output file name without extension; default <saver>-<monitor size>
#
# Output goes to docs\video\.

param(
    [string]$Saver = 'orions',
    [double]$Seconds = 5,
    [string]$Monitor = 'widest',
    [string]$Name = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$exe = Join-Path $root "dist\$((Get-Saver $Saver).Scr)"
$outDir = Join-Path $root 'docs\video'
New-Item -ItemType Directory -Force $outDir | Out-Null

Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public class Dpi { [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }
'@
Add-Type -AssemblyName System.Windows.Forms
# Without this, monitor sizes come back in scaled units, not real pixels,
# and the recording would cover the wrong area.
[Dpi]::SetProcessDPIAware() | Out-Null

$screens = [System.Windows.Forms.Screen]::AllScreens
$screen = switch ($Monitor) {
    'widest'  { $screens | Sort-Object { $_.Bounds.Width } -Descending | Select-Object -First 1 }
    'primary' { $screens | Where-Object Primary | Select-Object -First 1 }
    default   { $screens | Where-Object DeviceName -eq $Monitor | Select-Object -First 1 }
}
if (-not $screen) { throw "No monitor matches '$Monitor'." }
$b = $screen.Bounds
if (-not $Name) { $Name = "$Saver-$($b.Width)x$($b.Height)" }
$out = Join-Path $outDir "$Name.mp4"

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $exe
$psi.Arguments = '/s'
$psi.UseShellExecute = $false
$p = [System.Diagnostics.Process]::Start($psi)

try {
    # Let the screensaver get its windows up before the first frame.
    Start-Sleep -Milliseconds 1200

    # gdigrab copies the screen the same way a screenshot does. H.264 needs
    # even dimensions, which every monitor here already has; yuv420p makes
    # the file playable everywhere. The mouse pointer is left out.
    & ffmpeg -hide_banner -loglevel error -y `
        -f gdigrab -framerate 25 -draw_mouse 0 `
        -offset_x $b.X -offset_y $b.Y -video_size "$($b.Width)x$($b.Height)" `
        -i desktop -t $Seconds `
        -c:v libx264 -preset veryfast -crf 18 -pix_fmt yuv420p $out
    if ($LASTEXITCODE -ne 0) { throw "ffmpeg failed (exit code $LASTEXITCODE)" }

    $p.Refresh()
    $survived = -not $p.HasExited
    Write-Host "Screensaver still running at the end of the recording: $survived"
    if (-not $survived) {
        Write-Host "It exited early (mouse or keyboard input), so part of the video shows the desktop."
    }
    $size = [math]::Round((Get-Item $out).Length / 1KB)
    Write-Host "Saved $out ($size KB) - $($screen.DeviceName) $($b.Width)x$($b.Height)"
}
finally {
    if (-not $p.HasExited) { $p.Kill() }
}
