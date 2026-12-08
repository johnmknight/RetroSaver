# Check that Storm's lightning really is in step with its soundtrack.
#
# Runs Storm in a window with sound on (quietly), photographs the window
# several times a second, and writes out how bright each photograph is. The
# bright moments are flashes; scripts\make-storm-cues.py lists when the
# thunder is. A flash should appear shortly before each roll.
#
# The first rolls in the recording are at 0:06.3, 0:31.8 and 0:36.2 (run
# scripts\make-storm-cues.py for the full list), so the default 12 seconds
# is enough to catch the first one.
#
# Temporarily switches Storm's sound on at 5% volume and Gentle flashes off
# (so the flash is easy to measure), then puts those settings back.
#
# Usage:
#   powershell -File scripts\test-sync.ps1
#   powershell -File scripts\test-sync.ps1 -Seconds 40

param([double]$Seconds = 12)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'dist\RetroSaverStorm.scr'
$key = 'HKCU:\Software\RetroSaver\Storm'
$names = 'Sound', 'Volume', 'GentleFlashes'

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public class Sync {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
  public struct R { public int L, T, Rt, B; }
}
'@
Add-Type -AssemblyName System.Drawing
[Sync]::SetProcessDPIAware() | Out-Null

# Remember the current settings so they can be restored exactly.
$existed = Test-Path $key
$before = @{}
if ($existed) {
    $props = Get-ItemProperty $key
    foreach ($n in $names) { $before[$n] = $props.$n }
}
else { New-Item $key | Out-Null }
Set-ItemProperty $key -Name Sound -Value 1 -Type DWord
Set-ItemProperty $key -Name Volume -Value 5 -Type DWord
Set-ItemProperty $key -Name GentleFlashes -Value 0 -Type DWord

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $exe
$psi.Arguments = '/w'
$psi.UseShellExecute = $false
$p = [System.Diagnostics.Process]::Start($psi)
$clock = [System.Diagnostics.Stopwatch]::StartNew()

try {
    Start-Sleep -Milliseconds 1500
    $p.Refresh()
    $h = $p.MainWindowHandle
    Write-Host "Title: $($p.MainWindowTitle)"
    [Sync]::SetWindowPos($h, [IntPtr]::new(-1), 0, 0, 0, 0, 0x0003) | Out-Null
    $r = New-Object Sync+R
    [Sync]::GetWindowRect($h, [ref]$r) | Out-Null

    # Photograph only the top third of the window, where the clouds are, and
    # shrink it: all that matters is how bright it is.
    $w = $r.Rt - $r.L - 40; $hgt = [int](($r.B - $r.T) / 3)
    $bmp = New-Object System.Drawing.Bitmap $w, $hgt
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $small = New-Object System.Drawing.Bitmap 32, 8
    $gs = [System.Drawing.Graphics]::FromImage($small)

    Write-Host "seconds  brightness"
    while ($clock.Elapsed.TotalSeconds -lt $Seconds) {
        $t = $clock.Elapsed.TotalSeconds
        $g.CopyFromScreen($r.L + 20, $r.T + 60, 0, 0, $bmp.Size)
        $gs.DrawImage($bmp, 0, 0, 32, 8)
        $sum = 0
        for ($y = 0; $y -lt 8; $y++) { for ($x = 0; $x -lt 32; $x++) { $c = $small.GetPixel($x, $y); $sum += $c.R + $c.G + $c.B } }
        $level = [math]::Round($sum / (32 * 8 * 3), 1)
        Write-Host ("{0,6:N2}   {1,5:N1} {2}" -f $t, $level, ('#' * [int]($level / 2)))
        Start-Sleep -Milliseconds 60
    }
}
finally {
    if (-not $p.HasExited) { $p.Kill() }
    if ($existed) {
        foreach ($n in $names) {
            if ($null -ne $before[$n]) { Set-ItemProperty $key -Name $n -Value $before[$n] -Type DWord }
            else { Remove-ItemProperty $key -Name $n -ErrorAction SilentlyContinue }
        }
    }
    else { Remove-Item $key -Recurse -Force }
    Write-Host "Storm settings restored."
}
