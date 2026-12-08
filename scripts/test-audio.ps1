# Check that sound actually comes out, without using the screen.
#
# "Windows accepted the play command" and "sound reached the speakers" are
# different things. This script measures the second: it plays each audio
# file the same way the screensavers do (through MCI) and reads the peak
# level on the default playback device's meter - the same meter that moves
# in the Windows volume mixer.
#
# It plays quietly (-Volume, 0..100, default 15) but it is audible.
# Anything else playing on the PC at the same time will show up in the
# readings too; the "before" figure shows how much of that there is.
#
# Usage:
#   powershell -File scripts\test-audio.ps1
#   powershell -File scripts\test-audio.ps1 -Volume 40

param([int]$Volume = 15)

$ErrorActionPreference = 'Stop'

Add-Type @'
using System; using System.Text; using System.Threading; using System.Runtime.InteropServices;

[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumerator {}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator { int NotImpl1(); [PreserveSig] int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice device); }
[Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice { [PreserveSig] int Activate(ref Guid iid, int clsCtx, IntPtr activationParams, [MarshalAs(UnmanagedType.IUnknown)] out object instance); }
[Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioMeterInformation { [PreserveSig] int GetPeakValue(out float peak); }

public class AudioTest {
    [DllImport("winmm.dll", CharSet = CharSet.Unicode)] static extern int mciSendStringW(string c, StringBuilder r, int n, IntPtr h);
    [DllImport("winmm.dll", CharSet = CharSet.Unicode)] static extern bool mciGetErrorStringW(int e, StringBuilder r, int n);

    static IAudioMeterInformation meter;

    public static string Mci(string command) {
        var reply = new StringBuilder(256);
        int code = mciSendStringW(command, reply, 256, IntPtr.Zero);
        if (code == 0) return "ok " + reply;
        var message = new StringBuilder(256);
        mciGetErrorStringW(code, message, 256);
        return "ERROR " + code + ": " + message;
    }

    // Highest meter reading over the next `milliseconds`.
    public static float Peak(int milliseconds) {
        if (meter == null) {
            var enumerator = (IMMDeviceEnumerator)(new MMDeviceEnumerator());
            IMMDevice device;
            enumerator.GetDefaultAudioEndpoint(0, 1, out device);   // render, multimedia
            Guid iid = typeof(IAudioMeterInformation).GUID;
            object o;
            device.Activate(ref iid, 23, IntPtr.Zero, out o);        // CLSCTX_ALL
            meter = (IAudioMeterInformation)o;
        }
        float highest = 0;
        var until = DateTime.UtcNow.AddMilliseconds(milliseconds);
        while (DateTime.UtcNow < until) {
            float peak; meter.GetPeakValue(out peak);
            if (peak > highest) highest = peak;
            Thread.Sleep(5);
        }
        return highest;
    }
}
'@

$folder = Join-Path $env:ProgramData 'RetroSaver'
$mci = $Volume * 10   # MCI volume runs 0..1000

"Quiet level before anything plays: {0:N4}" -f [AudioTest]::Peak(600)
""

# ---- looping tracks: open, play, listen for one second ----------------------
foreach ($file in 'storm.mp3', 'NYC-Soundscape-5min.mp3') {
    $path = Join-Path $folder $file
    $open = [AudioTest]::Mci("open `"$path`" type mpegvideo alias track")
    [AudioTest]::Mci("setaudio track volume to $mci") | Out-Null
    $play = [AudioTest]::Mci("play track repeat")
    $peak = [AudioTest]::Peak(1500)
    [AudioTest]::Mci("close track") | Out-Null
    "{0,-26} open: {1,-6} play: {2,-4} peak level: {3:N4}" -f $file, $open, $play, $peak
}
""

# ---- the thruster effect, exactly as the screensaver plays it ---------------
# Four "voices" of the same file; each request goes to the next voice with
# "play ... from 0". Each voice is triggered twice, because the second time
# (replaying a voice that has already played) is the case that can fail.
$path = Join-Path $folder 'rcs-thruster.mp3'
foreach ($v in 0..3) {
    $open = [AudioTest]::Mci("open `"$path`" type mpegvideo alias fx$v")
    [AudioTest]::Mci("setaudio fx$v volume to $mci") | Out-Null
    "voice $v open: $open"
}
foreach ($round in 1..2) {
    foreach ($v in 0..3) {
        $play = [AudioTest]::Mci("play fx$v from 0")
        $peak = [AudioTest]::Peak(450)
        "thruster round $round voice $v   play: {0,-4} peak level: {1:N4}" -f $play, $peak
    }
}
foreach ($v in 0..3) { [AudioTest]::Mci("close fx$v") | Out-Null }
