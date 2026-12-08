# Run a screensaver and measure whether IT makes sound.
#
# test-audio.ps1 proves the audio files can be played. This proves the
# screensaver actually plays them: it starts the real program in a window
# (so mouse movement does not end it), reads the sound status from its title
# bar, and watches the default playback device's meter while it runs.
#
# Usage:
#   powershell -File scripts\test-saver-audio.ps1 -Saver orions
#   powershell -File scripts\test-saver-audio.ps1 -Saver storm -Seconds 15
#   powershell -File scripts\test-saver-audio.ps1 -Saver orions -Installed
#
# -Installed  test the copy in C:\Windows\System32 instead of dist\

param(
    [string]$Saver = 'orions',
    [double]$Seconds = 30,
    [switch]$Installed,
    # Run as the real full-screen screensaver (/s) instead of in a window.
    # This blacks out every monitor, and any mouse or key input ends it.
    [switch]$FullScreen
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$scr = (Get-Saver $Saver).Scr
$exe = if ($Installed) { Join-Path $env:WINDIR "System32\$scr" } else { Join-Path $root "dist\$scr" }

Add-Type @'
using System; using System.Threading; using System.Runtime.InteropServices;
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumerator2 {}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator2 { int NotImpl1(); [PreserveSig] int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice2 device); }
[Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice2 { [PreserveSig] int Activate(ref Guid iid, int clsCtx, IntPtr activationParams, [MarshalAs(UnmanagedType.IUnknown)] out object instance); }
[Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioMeterInformation2 { [PreserveSig] int GetPeakValue(out float peak); }
public class Meter {
    static IAudioMeterInformation2 meter;
    public static float Peak(int milliseconds) {
        if (meter == null) {
            var enumerator = (IMMDeviceEnumerator2)(new MMDeviceEnumerator2());
            IMMDevice2 device; enumerator.GetDefaultAudioEndpoint(0, 1, out device);
            Guid iid = typeof(IAudioMeterInformation2).GUID; object o;
            device.Activate(ref iid, 23, IntPtr.Zero, out o);
            meter = (IAudioMeterInformation2)o;
        }
        float highest = 0; var until = DateTime.UtcNow.AddMilliseconds(milliseconds);
        while (DateTime.UtcNow < until) { float p; meter.GetPeakValue(out p); if (p > highest) highest = p; Thread.Sleep(5); }
        return highest;
    }
}
'@

"Testing $exe"
"Quiet level before it starts: {0:N4}" -f [Meter]::Peak(600)

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $exe
$psi.Arguments = if ($FullScreen) { '/s' } else { '/w' }
$psi.UseShellExecute = $false
$p = [System.Diagnostics.Process]::Start($psi)
try {
    Start-Sleep -Milliseconds 1200
    $p.Refresh()
    "Title: $($p.MainWindowTitle)"
    "second  peak level"
    $loudest = 0; $heard = 0
    for ($s = 1; $s -le $Seconds; $s++) {
        $peak = [Meter]::Peak(1000)
        if ($peak -gt 0.0005) { $heard++ }
        if ($peak -gt $loudest) { $loudest = $peak }
        "{0,5}   {1:N4} {2}" -f $s, $peak, ('#' * [math]::Min(60, [int]($peak * 300)))
    }
    "Seconds with sound: $heard of $Seconds; loudest peak {0:N4}" -f $loudest
    $p.Refresh()
    "Still running at the end: $(-not $p.HasExited)"
}
finally {
    if (-not $p.HasExited) { $p.Kill() }
}
