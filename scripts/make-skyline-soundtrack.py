"""Make Skyline's soundtrack, assets/skyline/NYC-Soundscape-5min.mp3, from
two public-domain (CC0) recordings (see assets/skyline/SOURCES.md):

  bed    "New York City night evening rooftop ambience traffic, Bushwick,
         Brooklyn, above-ground subway M train" by SpliceSound
         https://freesound.org/people/SpliceSound/sounds/369891/
  siren  "siren police north american distant city echo changes behind
         buildings..." by kyles
         https://freesound.org/people/kyles/sounds/635741/

What it does:
  1. Takes the calmest five minutes of the bed (from 9:10, found by
     measuring its loudness every 0.1 s: steady near -39 LUFS, nothing
     above -34, clear of the subway passes and horns elsewhere in it).
  2. Makes it loop without a seam: five seconds more are taken and
     crossfaded into its start, so its end runs on into its beginning.
  3. Mixes the distant siren in three times, at 0:35, 2:20 and 3:55, each
     faded in and out: once from the left, once in the middle a little
     lower in pitch, once from the right, so it never sounds like the
     same clip. Its highs and lows are trimmed a little so it sits far
     off, and its loudest moment is set 2 dB under the bed's average:
     heard clearly, but across the city.
  4. Sets the whole to -24 LUFS integrated (EBU R128), the level of the
     recording it replaced, so the saver's volume setting means what it
     did, and encodes it as 48 kHz stereo MP3.

    python scripts/make-skyline-soundtrack.py <bed.wav> <siren.flac> assets/skyline/NYC-Soundscape-5min.mp3
"""
import json
import subprocess
import sys

import numpy as np

RATE = 48000
BED_START = 9 * 60 + 10
LENGTH = 300
JOIN = 5
TARGET_LUFS = -24.0
# Each siren: where it starts (s), its pan (-1 left .. 1 right), speed.
SIRENS = [(35.0, -0.45, 1.0), (140.0, 0.0, 0.97), (235.0, 0.45, 1.02)]
SIREN_FADE = 1.5


def decode(path, start=None, seconds=None, filters=None):
    cmd = ["ffmpeg", "-v", "error"]
    if start is not None:
        cmd += ["-ss", str(start)]
    if seconds is not None:
        cmd += ["-t", str(seconds)]
    cmd += ["-i", path]
    af = ["aresample=%d" % RATE] + (filters or [])
    cmd += ["-af", ",".join(af), "-ac", "2", "-f", "f32le", "-"]
    raw = subprocess.run(cmd, check=True, capture_output=True).stdout
    return np.frombuffer(raw, dtype="<f4").reshape(-1, 2).astype(np.float64)


def loudness(samples):
    """EBU R128 integrated loudness and the loudest short-term (3 s)
    value, measured by ffmpeg."""
    proc = subprocess.run(
        ["ffmpeg", "-v", "info", "-nostats", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-",
         "-af", "ebur128", "-f", "null", "-"],
        input=samples.astype("<f4").tobytes(), capture_output=True, check=True)
    text = proc.stderr.decode("utf-8", "replace")
    integrated = float(text.split("Summary:")[1].split("I:")[1].split("LUFS")[0])
    shorts = [float(line.split(" S:")[1].split()[0]) for line in text.splitlines() if " S:" in line and "t:" in line]
    shorts = [v for v in shorts if v > -70]
    return integrated, max(shorts)


def db(x):
    return 10 ** (x / 20)


def main():
    bed_path, siren_path, out = sys.argv[1:4]
    bed = decode(bed_path, BED_START, LENGTH + JOIN)
    # Seamless loop: the last JOIN seconds fade into the first.
    n = JOIN * RATE
    body, tail = bed[:LENGTH * RATE].copy(), bed[LENGTH * RATE:LENGTH * RATE + n]
    ramp = np.linspace(0.0, 1.0, n)[:, None]
    body[:n] = body[:n] * ramp + tail * (1.0 - ramp)
    bed_lufs, _ = loudness(body)

    siren = decode(siren_path, filters=["highpass=f=180", "lowpass=f=5000"])
    _, siren_peak = loudness(siren)
    siren *= db((bed_lufs - 2.0) - siren_peak)

    mix = body.copy()
    for start, pan, speed in SIRENS:
        clip = siren
        if speed != 1.0:
            # A little faster or slower, by resampling: pitch moves with it.
            idx = np.arange(0, len(siren) - 1, speed)
            clip = np.stack([np.interp(idx, np.arange(len(siren)), siren[:, c]) for c in range(2)], axis=1)
        f = int(SIREN_FADE * RATE)
        env = np.ones(len(clip))
        env[:f] = np.linspace(0, 1, f)
        env[-f:] = np.linspace(1, 0, f)
        left, right = np.sqrt((1 - pan) / 2), np.sqrt((1 + pan) / 2)
        clip = clip * env[:, None] * np.array([left, right]) * np.sqrt(2)
        at = int(start * RATE)
        assert at + len(clip) <= len(mix), "a siren runs past the loop's end"
        mix[at:at + len(clip)] += clip

    mix_lufs, _ = loudness(mix)
    mix *= db(TARGET_LUFS - mix_lufs)
    peak = np.abs(mix).max()
    assert peak < db(-1.0), f"peak {20 * np.log10(peak):.1f} dBFS"
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-",
         "-c:a", "libmp3lame", "-b:a", "224k", out],
        input=mix.astype("<f4").tobytes(), check=True)
    final, loudest = loudness(decode(out))
    print(json.dumps({"bed_lufs": round(bed_lufs, 1), "siren_peak_short_term": round(siren_peak, 1),
                      "result_lufs": round(final, 1), "result_loudest_short_term": round(loudest, 1),
                      "sample_peak_dbfs": round(20 * np.log10(peak), 1)}))


if __name__ == "__main__":
    main()
