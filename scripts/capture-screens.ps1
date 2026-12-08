# Capture every monitor, as it is on screen right now, to PNG files: one of
# the whole desktop and one for each monitor.
#
# Used to look at a screensaver actually running (the offscreen examples
# show what the code draws, not what reaches the glass).
#
# Usage:  powershell -ExecutionPolicy Bypass -File scripts\capture-screens.ps1 -Prefix <folder>\live-1
#
# Working captures do not belong in the repository: pass a prefix outside
# it, or under docs\screenshots, which git ignores.
param([Parameter(Mandatory = $true)][string]$Prefix)

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
# Without this, Windows tells an ordinary program a scaled-down screen
# size on a monitor set above 100%, and the capture comes out cropped.
#
# It has to be the PER-MONITOR kind (-4). The older SetProcessDPIAware
# measures every monitor in the scaling of the main one, so on a desk
# where the monitors are set to different percentages the others are
# reported at the wrong size and place, and their captures come out as
# blank white rectangles. (That happened the first time this was used.)
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class Dpi {
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr context);
}
'@
[Dpi]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null

$all = [System.Windows.Forms.SystemInformation]::VirtualScreen
$picture = New-Object System.Drawing.Bitmap $all.Width, $all.Height
$graphics = [System.Drawing.Graphics]::FromImage($picture)
$graphics.CopyFromScreen($all.Left, $all.Top, 0, 0, $picture.Size)
$picture.Save("$Prefix-all.png", [System.Drawing.Imaging.ImageFormat]::Png)

$n = 0
foreach ($screen in [System.Windows.Forms.Screen]::AllScreens) {
    $n++
    $b = $screen.Bounds
    $area = New-Object System.Drawing.Rectangle ($b.Left - $all.Left), ($b.Top - $all.Top), $b.Width, $b.Height
    $one = $picture.Clone($area, $picture.PixelFormat)
    $one.Save("$Prefix-monitor$n.png", [System.Drawing.Imaging.ImageFormat]::Png)
    "$Prefix-monitor$n.png  $($b.Width)x$($b.Height) at $($b.Left),$($b.Top)"
    $one.Dispose()
}
$graphics.Dispose()
$picture.Dispose()
