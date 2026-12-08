# Check Lunar Orbit for real, with screenshots, in every mode Windows uses,
# with all its data, with the photo missing, and with nothing.
#
#   preview      /p in a 152 x 112 host window standing in for the monitor
#                picture in Screen Saver Settings; checks it exits with its
#                host
#   window       /w, an ordinary 1280 x 760 window
#   crossfade    /w with the crossfade set (for the run only) to hold 2 s and
#                fade 2 s, captured on the contours, partway through the fade, and on the
#                photo
#   settings     /c: moves every slider one step by keyboard messages,
#                ticks the toggle, presses OK, and reads the values back
#                from the registry
#   -FullScreen  /s on every monitor, one screenshot per monitor, then a
#                key press must end it. BLACKS OUT EVERY MONITOR for about
#                four seconds per run (three runs: all data, no photo,
#                nothing).
#
# "No photo" runs a copy of the .scr from target\lunar-nophoto\, with only
# the heights beside it; "no data" one from target\lunar-nodata\, with
# nothing. Those only test the missing cases if C:\ProgramData\RetroSaver
# has no copy of the files either (it does once installed), so the script
# checks and says.
#
# Usage:
#   powershell -File scripts\test-lunar.ps1
#   powershell -File scripts\test-lunar.ps1 -FullScreen
#
# Screenshots go to docs\screenshots\lunar-*.png. The settings check leaves
# the saver's registry key as it found it.

param([switch]$FullScreen)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$saver = Get-Saver 'lunar'
$withData = Join-Path $root "dist\$($saver.Scr)"
$dataName = Split-Path -Leaf $saver.Extras[0]
$photoName = Split-Path -Leaf $saver.Extras[1]
foreach ($n in $dataName, $photoName) {
    if (-not (Test-Path (Join-Path $root "dist\$n"))) { throw "dist\$n is missing. Run scripts\build.ps1 first." }
}
$outDir = Join-Path $root 'docs\screenshots'
New-Item -ItemType Directory -Force $outDir | Out-Null

# The copies with files missing: one with nothing beside it, one with the
# heights only.
$noDataDir = Join-Path $root 'target\lunar-nodata'
$noPhotoDir = Join-Path $root 'target\lunar-nophoto'
New-Item -ItemType Directory -Force $noDataDir, $noPhotoDir | Out-Null
$withoutData = Join-Path $noDataDir $saver.Scr
$withoutPhoto = Join-Path $noPhotoDir $saver.Scr
Copy-Item $withData $withoutData -Force
Copy-Item $withData $withoutPhoto -Force
Copy-Item (Join-Path $root "dist\$dataName") $noPhotoDir -Force
Remove-Item (Join-Path $noPhotoDir $photoName), (Join-Path $noDataDir $dataName), (Join-Path $noDataDir $photoName) -ErrorAction SilentlyContinue
$canTestMissing = -not (Test-Path (Join-Path $env:ProgramData "RetroSaver\$dataName"))
$canTestNoPhoto = -not (Test-Path (Join-Path $env:ProgramData "RetroSaver\$photoName"))
if (-not $canTestMissing) { Write-Warning "C:\ProgramData\RetroSaver\$dataName exists, so the 'no data' runs would find it: that case is NOT tested." }
if (-not $canTestNoPhoto) { Write-Warning "C:\ProgramData\RetroSaver\$photoName exists, so the 'no photo' runs would find it: that case is NOT tested." }

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text;
public class LT {
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
  public delegate bool MonitorProc(IntPtr h, IntPtr dc, ref R r, IntPtr d);
  [DllImport("user32.dll")] public static extern bool EnumDisplayMonitors(IntPtr dc, IntPtr clip, MonitorProc cb, IntPtr d);
  // Every monitor's rectangle in real pixels. Needs per-monitor DPI
  // awareness: with only "system" awareness (SetProcessDPIAware) Windows
  // scales the rectangles of monitors whose scaling differs from the main
  // one, and the screenshots land in the wrong places.
  public static System.Collections.Generic.List<R> Monitors() {
    var list = new System.Collections.Generic.List<R>();
    EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, (IntPtr h, IntPtr dc, ref R r, IntPtr d) => { list.Add(r); return true; }, IntPtr.Zero);
    return list;
  }
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h, int id);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
  public struct R { public int L, T, Rt, B; }
  public static string Text(IntPtr h) { var s = new StringBuilder(256); GetWindowText(h, s, 256); return s.ToString(); }
}
'@
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
# -4 = DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: real pixels everywhere.
[LT]::SetProcessDpiAwarenessContext([IntPtr]::new(-4)) | Out-Null

# Where the saver writes its own timing when asked (RETROSAVER_LUNAR_TIMING,
# see src\savers\lunar\gpu.rs): one file per window, `lunar-timing-WxH.txt`.
$timingDir = Join-Path $root 'docs\timing'

function Start-Saver([string]$exe, [string]$arguments, [string]$timingTag = '') {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe
    $psi.Arguments = $arguments
    $psi.UseShellExecute = $false
    if ($timingTag) {
        $folder = Join-Path $timingDir $timingTag
        if (Test-Path $folder) { Remove-Item (Join-Path $folder 'lunar-timing-*.txt') -ErrorAction SilentlyContinue }
        New-Item -ItemType Directory -Force $folder | Out-Null
        $psi.EnvironmentVariables['RETROSAVER_LUNAR_TIMING'] = $folder
    }
    [System.Diagnostics.Process]::Start($psi)
}

# Print what each window of a timed run measured.
function Show-Timing([string]$timingTag) {
    $files = Get-ChildItem (Join-Path $timingDir $timingTag) -Filter 'lunar-timing-*.txt' -ErrorAction SilentlyContinue
    if (-not $files) { Write-Host "  timing: nothing written"; return }
    foreach ($f in $files) { Get-Content $f.FullName | ForEach-Object { Write-Host "  timing  $_" } }
}

# The window of a just-started process, waiting up to 8 s for it to appear
# (a fixed pause was not always long enough for the settings dialog).
function Wait-Window($process) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed.TotalSeconds -lt 8) {
        $process.Refresh()
        if ($process.MainWindowHandle -ne [IntPtr]::Zero) { Start-Sleep -Milliseconds 300; return $process.MainWindowHandle }
        Start-Sleep -Milliseconds 100
    }
    throw "no window appeared for process $($process.Id)"
}

function Save-Region($x, $y, $w, $h, $name) {
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
    $out = Join-Path $outDir "$name.png"
    $bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Write-Host "  saved $out"
}

function Save-Window($process, $name) {
    $process.Refresh()
    $h = $process.MainWindowHandle
    if ($h -eq [IntPtr]::Zero) { throw "no window for $name" }
    [LT]::SetWindowPos($h, [IntPtr]::new(-1), 0, 0, 0, 0, 0x0003) | Out-Null
    Start-Sleep -Milliseconds 400
    $r = New-Object LT+R
    [LT]::GetWindowRect($h, [ref]$r) | Out-Null
    Save-Region $r.L $r.T ($r.Rt - $r.L) ($r.B - $r.T) $name
}

$cases = @(@{ Exe = $withData; Tag = 'data' })
if ($canTestNoPhoto) { $cases += @{ Exe = $withoutPhoto; Tag = 'nophoto' } }
if ($canTestMissing) { $cases += @{ Exe = $withoutData; Tag = 'nodata' } }

$gpuLog = Join-Path $env:ProgramData 'RetroSaver\lunar-gpu.log'
$logBefore = if (Test-Path $gpuLog) { (Get-Item $gpuLog).Length } else { 0 }

# The saver's registry key, kept so every check that changes it can put it
# back exactly as it was.
$key = 'HKCU:\Software\RetroSaver\LunarOrbit'
$names = 'Speed', 'Zoom', 'Direction', 'Brightness', 'PhotoMix', 'Crossfade', 'HoldSeconds', 'FadeSeconds'
$hadKey = Test-Path $key
$saved = if ($hadKey) { Get-ItemProperty $key } else { $null }
function Restore-Key {
    if ($hadKey) {
        foreach ($name in $names) {
            if ($null -ne $saved.$name) { Set-ItemProperty $key $name $saved.$name }
            else { Remove-ItemProperty $key $name -ErrorAction SilentlyContinue }
        }
    } elseif (Test-Path $key) {
        Remove-Item $key
    }
}

# ---- /p ---------------------------------------------------------------------
foreach ($case in $cases) {
    Write-Host "Preview, $($case.Tag):"
    $form = New-Object System.Windows.Forms.Form
    $form.FormBorderStyle = 'None'
    $form.StartPosition = 'Manual'
    $form.Location = New-Object System.Drawing.Point 100, 100
    $form.ClientSize = New-Object System.Drawing.Size 152, 112
    $form.TopMost = $true
    $form.Show()
    [System.Windows.Forms.Application]::DoEvents()
    $p = Start-Saver $case.Exe "/p $($form.Handle)"
    Start-Sleep -Seconds 2
    [System.Windows.Forms.Application]::DoEvents()
    Save-Region $form.Left $form.Top $form.Width $form.Height "lunar-preview-$($case.Tag)"
    $form.Close()
    [System.Windows.Forms.Application]::DoEvents()
    $exited = $p.WaitForExit(3000)
    Write-Host "  exits when its host closes: $exited"
    if (-not $exited) { $p.Kill() }
}

# ---- /w ---------------------------------------------------------------------
# At the default settings the crossfade holds the contours for its first
# 40 seconds, so these are the contours (or the grid alone).
foreach ($case in $cases) {
    Write-Host "Window, $($case.Tag):"
    # With all the data, the window times itself; it runs a little longer
    # so the timing (written every 50 frames) has several reports in it.
    $timed = $case.Tag -eq 'data'
    $p = Start-Saver $case.Exe '/w' $(if ($timed) { 'window' } else { '' })
    Start-Sleep -Seconds 3
    Save-Window $p "lunar-window-$($case.Tag)"
    $p.Refresh()
    Write-Host "  title: $($p.MainWindowTitle)"
    if ($timed) { Start-Sleep -Seconds 6 }
    if (-not $p.HasExited) { $p.Kill() }
    if ($timed) { Show-Timing 'window' }
}

try {
# ---- the crossfade ------------------------------------------------------------
# Hold 2 s and fade 2 s for this run only: contours for 0-2 s, fading to the
# photo over 2-4 s, the photo for 4-6 s. The clock starts with the first
# frame, about half a second after launch, so the captures land at about
# 1.5, 3 and 5 seconds of the cycle.
Write-Host "Crossfade (hold 2 s, fade 2 s, for this run only):"
# (-Force here only makes missing parent keys; it is never used on a key
# that exists, where it would wipe its values.)
if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
Set-ItemProperty $key HoldSeconds 2 -Type DWord
Set-ItemProperty $key FadeSeconds 2 -Type DWord
Set-ItemProperty $key Crossfade 1 -Type DWord
$p = Start-Saver $withData '/w'
$launched = [Diagnostics.Stopwatch]::StartNew()
foreach ($at in @(@{ S = 2.0; Name = 'contours' }, @{ S = 3.5; Name = 'fading' }, @{ S = 5.5; Name = 'photo' })) {
    while ($launched.Elapsed.TotalSeconds -lt $at.S) { Start-Sleep -Milliseconds 20 }
    Save-Window $p "lunar-crossfade-$($at.Name)"
}
if (-not $p.HasExited) { $p.Kill() }
Restore-Key

# ---- /c ---------------------------------------------------------------------
Write-Host "Settings:"
$p = Start-Saver $withData '/c'
$dlg = Wait-Window $p
if ($dlg -eq [IntPtr]::Zero) { throw "no settings dialog" }
# Each slider (control ID 100 + its row) gets one Right-arrow key press,
# which a trackbar takes as "one step up" and reports to the dialog like a
# drag. The one toggle (row 5, "Timed crossfade") gets a click.
$sliders = 0, 1, 2, 3, 4, 6, 7
$before = @{}
foreach ($i in $sliders) {
    $before[$i] = [LT]::Text([LT]::GetDlgItem($dlg, 200 + $i))
    $slider = [LT]::GetDlgItem($dlg, 100 + $i)
    [LT]::SendMessage($slider, 0x0100, [IntPtr]0x27, [IntPtr]::Zero) | Out-Null  # WM_KEYDOWN, VK_RIGHT
    [LT]::SendMessage($slider, 0x0101, [IntPtr]0x27, [IntPtr]::Zero) | Out-Null  # WM_KEYUP
}
[LT]::SendMessage([LT]::GetDlgItem($dlg, 105), 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # BM_CLICK
Start-Sleep -Milliseconds 300
foreach ($i in $sliders) {
    Write-Host ("  readout {0}: '{1}' -> '{2}'" -f $i, $before[$i], [LT]::Text([LT]::GetDlgItem($dlg, 200 + $i)))
}
Save-Window $p 'lunar-settings-test'
# OK (control ID 1), as a click.
[LT]::SendMessage([LT]::GetDlgItem($dlg, 1), 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # BM_CLICK
$closed = $p.WaitForExit(3000)
Write-Host "  dialog closed on OK: $closed"
$stored = Get-ItemProperty $key
Write-Host ("  stored: " + (($names | ForEach-Object { "$_=$($stored.$_)" }) -join ' '))
# Opening the dialog again must show what was stored.
$p = Start-Saver $withData '/c'
$dlg = Wait-Window $p
$again = ($sliders | ForEach-Object { [LT]::Text([LT]::GetDlgItem($dlg, 200 + $_)) }) -join ' | '
$ticked = [LT]::SendMessage([LT]::GetDlgItem($dlg, 105), 0x00F0, [IntPtr]::Zero, [IntPtr]::Zero)  # BM_GETCHECK
Write-Host "  reopened, readouts: $again; crossfade ticked: $ticked"
[LT]::SendMessage([LT]::GetDlgItem($dlg, 2), 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # Cancel
$p.WaitForExit(3000) | Out-Null
Restore-Key
Write-Host "  registry key restored ($(if ($hadKey) { 'values put back' } else { 'removed: it did not exist before' }))"

} finally { Restore-Key }

# ---- /s ---------------------------------------------------------------------
# With all the data, the crossfade is shortened for the run (hold 2 s, fade
# 1 s: contours until about 2 s, the photo from about 3 s to 5 s) so both
# views can be captured on every monitor; the key is put back afterwards.
function Save-Monitors($tag) {
    $n = 0
    foreach ($m in [LT]::Monitors()) {
        $n++
        $w = $m.Rt - $m.L; $h = $m.B - $m.T
        Save-Region $m.L $m.T $w $h "lunar-fullscreen-$tag-monitor$n"
        Write-Host "    monitor $n is ${w}x${h} at ($($m.L),$($m.T))"
    }
}
if ($FullScreen) {
    try {
        foreach ($case in $cases) {
            Write-Host "Full screen, $($case.Tag):"
            if ($case.Tag -eq 'data') {
                if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
                Set-ItemProperty $key HoldSeconds 2 -Type DWord
                Set-ItemProperty $key FadeSeconds 1 -Type DWord
                Set-ItemProperty $key Crossfade 1 -Type DWord
            }
            $p = Start-Saver $case.Exe '/s' $(if ($case.Tag -eq 'data') { 'fullscreen' } else { '' })
            $launched = [Diagnostics.Stopwatch]::StartNew()
            if ($case.Tag -eq 'data') {
                while ($launched.Elapsed.TotalSeconds -lt 1.5) { Start-Sleep -Milliseconds 20 }
                Save-Monitors 'data'
                while ($launched.Elapsed.TotalSeconds -lt 4.2) { Start-Sleep -Milliseconds 20 }
                Save-Monitors 'photo'
            } else {
                Start-Sleep -Milliseconds 3500
                Save-Monitors $case.Tag
            }
            $p.Refresh()
            Write-Host "  still running with no input: $(-not $p.HasExited)"
            [LT]::PostMessage($p.MainWindowHandle, 0x0100, [IntPtr]0x20, [IntPtr]::Zero) | Out-Null
            $exited = $p.WaitForExit(3000)
            Write-Host "  exits on a key press: $exited"
            if (-not $exited) { $p.Kill() }
            if ($case.Tag -eq 'data') { Show-Timing 'fullscreen' }
            Restore-Key
        }
    } finally { Restore-Key }
}

$logAfter = if (Test-Path $gpuLog) { (Get-Item $gpuLog).Length } else { 0 }
if ($logAfter -gt $logBefore) {
    Write-Warning "The graphics card was given up on during these runs; see $gpuLog"
} else {
    Write-Host "Graphics card: no failure noted in $gpuLog"
}
