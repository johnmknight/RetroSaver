# Exercise the two modes Windows itself uses, and save screenshots:
#
#   /p   preview - drawn inside a small host window we create here, standing
#        in for the monitor picture in Screen Saver Settings
#   /s   the real thing - full screen on every monitor. Checks that it
#        covers the screen, then that a key press makes it exit.
#
# NOTE: the /s test blacks out every monitor for about three seconds.
#
# Usage:
#   powershell -File scripts\test-modes.ps1 -Saver skyline
#   powershell -File scripts\test-modes.ps1 -Saver orions
#
# Screenshots are saved as <saver>-preview.png and <saver>-fullscreen.png.

param([string]$Saver = 'skyline')

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$exe = Join-Path $root "dist\$((Get-Saver $Saver).Scr)"
$outDir = Join-Path $root 'docs\screenshots'
New-Item -ItemType Directory -Force $outDir | Out-Null

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public class T {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
}
'@
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
[T]::SetProcessDPIAware() | Out-Null

function Start-Saver([string]$arguments) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe
    $psi.Arguments = $arguments
    $psi.UseShellExecute = $false
    [System.Diagnostics.Process]::Start($psi)
}

function Save-Region($x, $y, $w, $h, $name) {
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
    $out = Join-Path $outDir "$name.png"
    $bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Write-Host "Saved $out"
}

# ---- /p ---------------------------------------------------------------------
# The real preview pane is about 152 x 112 pixels.
$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'
$form.StartPosition = 'Manual'
$form.Location = New-Object System.Drawing.Point 100, 100
$form.ClientSize = New-Object System.Drawing.Size 152, 112
$form.TopMost = $true
$form.Show()
[System.Windows.Forms.Application]::DoEvents()

$p = Start-Saver "/p $($form.Handle)"
Start-Sleep -Seconds 2
[System.Windows.Forms.Application]::DoEvents()
Save-Region $form.Left $form.Top $form.Width $form.Height "$Saver-preview"

# Closing the host must end the preview process, as it does when the
# Screen Saver Settings dialog closes.
$form.Close()
[System.Windows.Forms.Application]::DoEvents()
$exited = $p.WaitForExit(3000)
Write-Host "Preview process exits when its host closes: $exited"
if (-not $exited) { $p.Kill() }

# ---- /s ---------------------------------------------------------------------
$p = Start-Saver '/s'
Start-Sleep -Milliseconds 2500
$v = [System.Windows.Forms.SystemInformation]::VirtualScreen
Save-Region $v.X $v.Y $v.Width $v.Height "$Saver-fullscreen"
Write-Host "Monitors: $([System.Windows.Forms.Screen]::AllScreens.Count)  virtual screen: $($v.Width)x$($v.Height)"

$p.Refresh()
$stillRunning = -not $p.HasExited
Write-Host "Still running after 2.5s with no input: $stillRunning"

# 0x0100 = WM_KEYDOWN, 0x20 = space bar.
[T]::PostMessage($p.MainWindowHandle, 0x0100, [IntPtr]0x20, [IntPtr]::Zero) | Out-Null
$exited = $p.WaitForExit(3000)
Write-Host "Exits on a key press: $exited"
if (-not $exited) { $p.Kill() }
