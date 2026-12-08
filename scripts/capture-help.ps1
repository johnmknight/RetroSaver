# Capture every screensaver's settings dialog and its Help page, in one or
# more languages, as PNG files: docs\screenshots\help\<saver>-<code>-dialog.png
# and <saver>-<code>-help.png (docs\screenshots is ignored by git).
#
# Each dialog opens with /c, its Help button is pressed by message, both
# windows are captured from the screen, and the process is closed. Nothing
# takes over the screen; a dialog and its Help page appear for a moment each.
#
# Usage:
#   powershell -File scripts\capture-help.ps1                 English
#   powershell -File scripts\capture-help.ps1 -Languages en,de,ja

param([string[]]$Languages = @('en'), [string[]]$Only)

# "-Languages en,de" through powershell -File arrives as one string.
$Languages = $Languages | ForEach-Object { $_ -split ',' } | Where-Object { $_ }

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$outDir = Join-Path $root 'docs\screenshots\help'
New-Item -ItemType Directory -Force $outDir | Out-Null

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text; using System.Collections.Generic;
public class Hc {
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h, int id);
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  public delegate bool P(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(P cb, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  public static List<IntPtr> OfClass(uint want, string cls) { var o = new List<IntPtr>(); EnumWindows((h, l) => { uint pid; GetWindowThreadProcessId(h, out pid); var c = new StringBuilder(128); GetClassName(h, c, 128); if (pid == want && c.ToString() == cls) o.Add(h); return true; }, IntPtr.Zero); return o; }
  public struct R { public int L, T, Rt, B; }
}
'@
Add-Type -AssemblyName System.Drawing
[Hc]::SetProcessDpiAwarenessContext([IntPtr]::new(-4)) | Out-Null

function Save-Window([IntPtr]$h, $path) {
    if ($h -eq [IntPtr]::Zero) { throw "no window to capture for $path" }
    # Topmost at the top left of the main monitor, so nothing covers it.
    [Hc]::SetWindowPos($h, [IntPtr]::new(-1), 40, 40, 0, 0, 0x0001) | Out-Null
    Start-Sleep -Milliseconds 500
    $r = New-Object Hc+R
    [Hc]::GetWindowRect($h, [ref]$r) | Out-Null
    $b = New-Object System.Drawing.Bitmap ($r.Rt - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($b)
    $g.CopyFromScreen($r.L, $r.T, 0, 0, $b.Size)
    $b.Save($path)
    $g.Dispose(); $b.Dispose()
}

foreach ($key in @($Savers.Keys)) {
    if ($Only -and $Only -notcontains $key) { continue }
    $exe = Join-Path $root "dist\$($Savers[$key].Scr)"
    if (-not (Test-Path $exe)) { throw "Not built yet. Run scripts\build.ps1 first." }
    foreach ($code in $Languages) {
        $psi = New-Object System.Diagnostics.ProcessStartInfo $exe, '/c'
        $psi.UseShellExecute = $false
        $psi.EnvironmentVariables['RETROSAVER_LANGUAGE'] = $code
        $p = [System.Diagnostics.Process]::Start($psi)
        try {
            $clock = [Diagnostics.Stopwatch]::StartNew()
            do { Start-Sleep -Milliseconds 100; $p.Refresh() } while ($p.MainWindowHandle -eq [IntPtr]::Zero -and $clock.Elapsed.TotalSeconds -lt 8)
            $dlg = $p.MainWindowHandle
            if ($dlg -eq [IntPtr]::Zero) { Write-Warning "$key ${code}: no dialog appeared"; continue }
            Start-Sleep -Milliseconds 300
            Save-Window $dlg (Join-Path $outDir "$key-$code-dialog.png")
            [Hc]::SendMessage([Hc]::GetDlgItem($dlg, 4), 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # BM_CLICK on Help
            Start-Sleep -Milliseconds 800
            $help = @([Hc]::OfClass([uint32]$p.Id, 'RetroSaverHelp'))
            if ($help.Count -eq 1) {
                Save-Window $help[0] (Join-Path $outDir "$key-$code-help.png")
                Write-Host "$key ${code}: dialog and help saved"
            } else { Write-Warning "$key ${code}: no help page appeared" }
        }
        finally {
            # Closed outright: nothing to save, and a dialog waiting on its
            # own Help window can be slow to answer a polite close.
            if (-not $p.HasExited) { $p.Kill(); $p.WaitForExit(3000) | Out-Null }
        }
    }
}
Write-Host "Pictures in $outDir"
