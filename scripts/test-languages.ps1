# Look at Lunar Orbit in every language it has, with real pixels.
#
# For each language in lang\ (chosen with RETROSAVER_LANGUAGE, so Windows'
# own language is left alone):
#   - the settings dialog (/c), captured as it opens;
#   - its Help page, opened with the Help button and captured at the top;
#   - the two "file missing" screens, drawn without a window by
#     examples\lunar_note.rs at 1280 x 400, the smallest monitor here.
# Nothing takes over the screen; the dialogs open and close by themselves.
#
# Usage:
#   powershell -File scripts\test-languages.ps1
#   powershell -File scripts\test-languages.ps1 -Only de,ja
#
# Pictures go to docs\screenshots\lang\<code>-dialog.png, -help.png,
# -noheights.png and -nophoto.png.

param([string[]]$Only)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$exe = Join-Path $root "dist\$((Get-Saver 'lunar').Scr)"
if (-not (Test-Path $exe)) { throw "Not built yet. Run scripts\build.ps1 first." }
$outDir = Join-Path $root 'docs\screenshots\lang'
New-Item -ItemType Directory -Force $outDir | Out-Null

# Every language there is a catalog for, from the file names.
$codes = Get-ChildItem (Join-Path $root 'lang') -Filter '*.txt' | ForEach-Object { $_.BaseName }
if ($Only) { $codes = $codes | Where-Object { $Only -contains $_ } }

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text; using System.Collections.Generic;
public class Lg {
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
[Lg]::SetProcessDpiAwarenessContext([IntPtr]::new(-4)) | Out-Null

function Save-Window($h, $name) {
    [Lg]::SetWindowPos($h, [IntPtr]::new(-1), 0, 0, 0, 0, 0x0003) | Out-Null
    Start-Sleep -Milliseconds 400
    $r = New-Object Lg+R
    [Lg]::GetWindowRect($h, [ref]$r) | Out-Null
    $b = New-Object System.Drawing.Bitmap ($r.Rt - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($b)
    $g.CopyFromScreen($r.L, $r.T, 0, 0, $b.Size)
    $b.Save((Join-Path $outDir "$name.png"))
    $g.Dispose(); $b.Dispose()
}

function Convert-Bmp($bmp, $png) {
    $b = [System.Drawing.Bitmap]::FromFile($bmp)
    $b.Save($png, [System.Drawing.Imaging.ImageFormat]::Png)
    $b.Dispose()
    Remove-Item $bmp
}

Push-Location $root
try {
    # Build the note tool once; each language is then a quick run of it.
    # (Cargo reports progress on stderr, which Windows PowerShell would take
    # for an error and stop on; only its exit code says whether it worked.)
    $ErrorActionPreference = 'Continue'
    cargo build --release --example lunar_note 2>&1 | Out-Null
    $ErrorActionPreference = 'Stop'
    if ($LASTEXITCODE -ne 0) { throw "building examples\lunar_note.rs failed" }
    $noteTool = Join-Path $root 'target\release\examples\lunar_note.exe'
    foreach ($code in $codes) {
        Write-Host "${code}:"
        $env:RETROSAVER_LANGUAGE = $code

        # The dialog and its Help page.
        $psi = New-Object System.Diagnostics.ProcessStartInfo $exe, '/c'
        $psi.UseShellExecute = $false
        $psi.EnvironmentVariables['RETROSAVER_LANGUAGE'] = $code
        $p = [System.Diagnostics.Process]::Start($psi)
        $clock = [Diagnostics.Stopwatch]::StartNew()
        do { Start-Sleep -Milliseconds 100; $p.Refresh() } while ($p.MainWindowHandle -eq [IntPtr]::Zero -and $clock.Elapsed.TotalSeconds -lt 8)
        $dlg = $p.MainWindowHandle
        if ($dlg -eq [IntPtr]::Zero) { Write-Warning "  no dialog appeared"; continue }
        Start-Sleep -Milliseconds 300
        Save-Window $dlg "$code-dialog"
        [Lg]::SendMessage([Lg]::GetDlgItem($dlg, 4), 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # Help
        Start-Sleep -Milliseconds 700
        $help = [Lg]::OfClass([uint32]$p.Id, 'RetroSaverHelp')
        if ($help.Count -eq 1) { Save-Window $help[0] "$code-help" } else { Write-Warning "  no help page appeared" }
        $p.CloseMainWindow() | Out-Null
        if (-not $p.WaitForExit(3000)) { $p.Kill() }

        # The two notes.
        $prefix = Join-Path $outDir $code
        & $noteTool $prefix | Out-Null
        foreach ($n in 'noheights', 'nophoto') { Convert-Bmp "$prefix-$n.bmp" "$prefix-$n.png" }
        Write-Host "  saved $code-dialog.png, $code-help.png, $code-noheights.png, $code-nophoto.png"
    }
}
finally {
    Remove-Item Env:\RETROSAVER_LANGUAGE -ErrorAction SilentlyContinue
    Pop-Location
}
Write-Host "Pictures in $outDir"
