# Launch the screensaver in one of its modes and save a screenshot of its
# window to docs\screenshots. Used to check a build with real pixels rather
# than by assumption.
#
# Usage:
#   powershell -File scripts\capture.ps1 -Saver skyline -Mode wf -Name skyline
#   powershell -File scripts\capture.ps1 -Saver orions  -Mode c  -Name orions-settings
#   powershell -File scripts\capture.ps1 -Saver skyline -Mode w -Wait 20 -Name early
#
# -Saver  which screensaver (see scripts\savers.ps1)
# -Mode   the switch to pass, without the slash (w, wf, c)
# -Wait   seconds to let it run before capturing
# -Name   output file name, without extension

param(
    [string]$Saver = 'skyline',
    [string]$Mode = 'wf',
    [double]$Wait = 2,
    [string]$Name = 'capture'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$exe = Join-Path $root "dist\$((Get-Saver $Saver).Scr)"
$outDir = Join-Path $root 'docs\screenshots'
New-Item -ItemType Directory -Force $outDir | Out-Null

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public class Cap {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
  public struct R { public int L, T, Rt, B; }
}
'@
Add-Type -AssemblyName System.Drawing

# Without this the window rectangle comes back in scaled units while the
# screen copy works in real pixels, and the wrong region is captured.
[Cap]::SetProcessDPIAware() | Out-Null

# A .scr is not directly startable by Start-Process's default shell verb
# (that would run it as a screensaver), so launch it as a plain executable.
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $exe
$psi.Arguments = "/$Mode"
$psi.UseShellExecute = $false
$p = [System.Diagnostics.Process]::Start($psi)

try {
    Start-Sleep -Seconds $Wait
    $p.Refresh()
    $h = $p.MainWindowHandle
    if ($h -eq [IntPtr]::Zero) { throw "No window appeared for mode /$Mode" }

    # Force it above other windows so nothing else is in the picture.
    [Cap]::SetWindowPos($h, [IntPtr]::new(-1), 0, 0, 0, 0, 0x0003) | Out-Null
    Start-Sleep -Milliseconds 400

    $r = New-Object Cap+R
    [Cap]::GetWindowRect($h, [ref]$r) | Out-Null
    $bmp = New-Object System.Drawing.Bitmap ($r.Rt - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size)
    $out = Join-Path $outDir "$Name.png"
    $bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Write-Host "Saved $out"
}
finally {
    if (-not $p.HasExited) { $p.Kill() }
}
