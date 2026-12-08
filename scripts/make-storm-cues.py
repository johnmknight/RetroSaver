"""Prepare the Storm screensaver's soundtrack and find the thunder in it.

THE IDEA
--------
Storm plays one long recording of a real thunderstorm and fires its lightning
in time with the thunder in that recording. For that the screensaver needs to
know, ahead of time, when each roll of thunder happens. This script listens
to the recording once and writes that down.

INPUT
    assets/storm/source/thunderstorm-17min-01.ogg ... -04.ogg
        "Thunderstorm after hot summer day", a 17-minute recording by
        stephan, public domain, from Wikimedia Commons, where it is published
        in four consecutive parts. They are joined end to end here.
        See assets/storm/SOURCES.md.

OUTPUTS
    assets/storm/storm.mp3
        The recording as MP3 (the format the screensaver's player reads),
        with a short fade at each end so the loop point does not click.

    assets/storm/cues.txt
        Compiled into the screensaver. Two kinds of line:

          T <start> <strength> <length>   one roll of thunder
                start     seconds from the start of the recording
                strength  0..1, how far it stands out above the rain
                length    seconds

          R <level> <level> ...           how heavy the rain sounds, 0..1,
                                          one value for every RAIN_STEP
                                          seconds of the recording

HOW THUNDER IS FOUND
--------------------
Rain is a steady hiss spread across all frequencies. Thunder is a burst of
LOW frequencies. So:

  1. keep only the part of the sound below 180 Hz;
  2. measure its loudness 20 times a second;
  3. compare each moment with the typical level around it (the median over
     the surrounding 30 seconds - the median ignores the thunder itself);
  4. anywhere the low rumble rises well above that typical level is thunder.

Needs ffmpeg on the PATH and numpy.

    python scripts/make-storm-cues.py
"""

import subprocess
from pathlib import Path

import numpy as np

RATE = 8000            # samples per second to analyse at; plenty for < 180 Hz
HOP = 0.05             # seconds between loudness measurements
LOW_CUTOFF = 180       # Hz; thunder lives below this, most rain above it
WINDOW = 30.0          # seconds of surroundings that define "typical"
ON_DB = 7.0            # thunder starts when the rumble is this far above typical
OFF_DB = 3.0           # ...and ends when it falls back to within this
MIN_LENGTH = 0.35      # ignore blips shorter than this (a door, a knock)
MERGE_GAP = 1.2        # rolls closer together than this count as one
RAIN_STEP = 2.0        # seconds per rain-level value
FADE = 1.5             # seconds of fade in and out on the MP3

root = Path(__file__).resolve().parent.parent
parts = sorted((root / "assets" / "storm" / "source").glob("thunderstorm-17min-*.ogg"))
assert len(parts) == 4, f"expected the four parts of the recording, found {len(parts)}"
mp3 = root / "assets" / "storm" / "storm.mp3"
cues = root / "assets" / "storm" / "cues.txt"


def joined(extra_filter=None):
    """ffmpeg arguments that read every part and play them as one recording.

    The "concat" filter plays its inputs one after another; `extra_filter`,
    if given, is applied to the joined result. Returns the argument list up
    to and including the choice of which stream to output.
    """
    inputs = []
    for part in parts:
        inputs += ["-i", str(part)]
    labels = "".join(f"[{i}:a]" for i in range(len(parts)))
    chain = f"{labels}concat=n={len(parts)}:v=0:a=1"
    if extra_filter:
        chain += "," + extra_filter
    return inputs + ["-filter_complex", chain + "[out]", "-map", "[out]"]


def decode(extra_filter=None):
    """Decode the recording to mono floats at RATE, optionally filtered."""
    command = ["ffmpeg", "-v", "error"] + joined(extra_filter) + ["-ac", "1", "-ar", str(RATE)]
    command += ["-f", "s16le", "-"]
    raw = subprocess.run(command, check=True, capture_output=True).stdout
    return np.frombuffer(raw, dtype=np.int16).astype(np.float64) / 32768.0


def loudness_db(samples):
    """Loudness in decibels, measured every HOP seconds."""
    hop = int(RATE * HOP)
    frames = len(samples) // hop
    blocks = samples[:frames * hop].reshape(frames, hop)
    rms = np.sqrt((blocks ** 2).mean(axis=1))
    return 20 * np.log10(np.maximum(rms, 1e-6))


def rolling_median(values, width):
    half = width // 2
    out = np.empty_like(values)
    for i in range(len(values)):
        out[i] = np.median(values[max(0, i - half):i + half + 1])
    return out


# ---- find the thunder --------------------------------------------------------

low = loudness_db(decode(f"lowpass=f={LOW_CUTOFF}"))
typical = rolling_median(low, int(WINDOW / HOP))
above = low - typical

events = []
start = None
for i, value in enumerate(above):
    if start is None and value >= ON_DB:
        start = i
    elif start is not None and value < OFF_DB:
        events.append([start, i])
        start = None
if start is not None:
    events.append([start, len(above)])

# Join rolls separated by only a brief dip: one long peal, not two.
merged = []
for event in events:
    if merged and (event[0] - merged[-1][1]) * HOP < MERGE_GAP:
        merged[-1][1] = event[1]
    else:
        merged.append(event)

rolls = [(first, last, above[first:last].max()) for first, last in merged
         if (last - first) * HOP >= MIN_LENGTH]
# Strength is relative to the loudest roll in this recording: that one is
# 1.0, and one only just over the threshold is close to 0.
loudest = max(peak for _, _, peak in rolls)
thunder = [
    (first * HOP,
     float(np.clip((peak - ON_DB) / max(loudest - ON_DB, 1e-6), 0.05, 1.0)),
     (last - first) * HOP)
    for first, last, peak in rolls
]

# ---- measure the rain --------------------------------------------------------
# Everything ABOVE the thunder band, averaged over RAIN_STEP seconds. The
# 20th percentile of each stretch is used rather than the mean so that a
# crack of thunder (which has high frequencies too) does not read as rain.

high = loudness_db(decode("highpass=f=1000"))
step = int(RAIN_STEP / HOP)
levels = np.array([np.percentile(high[i:i + step], 20) for i in range(0, len(high), step)])
quiet, loud = np.percentile(levels, 5), np.percentile(levels, 95)
rain = np.clip((levels - quiet) / max(loud - quiet, 1e-6), 0.0, 1.0)

# ---- write -------------------------------------------------------------------

duration = len(low) * HOP
lines = [
    "# Thunder and rain in assets/storm/storm.mp3.",
    "# Generated by scripts/make-storm-cues.py - do not edit by hand.",
    f"# Recording length: {duration:.2f} s. Rain step: {RAIN_STEP} s.",
    "# T <start seconds> <strength 0..1> <length seconds>",
]
lines += [f"T {t:.2f} {s:.2f} {n:.2f}" for t, s, n in thunder]
lines.append("# R <rain level 0..1> ... one per rain step")
lines.append("R " + " ".join(f"{v:.2f}" for v in rain))
cues.write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")

subprocess.run([
    "ffmpeg", "-v", "error", "-y",
    *joined(f"afade=t=in:d={FADE},afade=t=out:st={duration - FADE:.2f}:d={FADE}"),
    "-ac", "1", "-codec:a", "libmp3lame", "-b:a", "96k", str(mp3),
], check=True)

print(f"recording: {duration:.1f} s")
print(f"thunder:   {len(thunder)} rolls")
for t, s, n in thunder:
    print(f"   {int(t // 60)}:{t % 60:05.2f}  strength {s:.2f}  {n:.1f} s")
print(f"rain:      {len(rain)} levels, min {rain.min():.2f} max {rain.max():.2f} mean {rain.mean():.2f}")
print(f"wrote {cues}")
print(f"wrote {mp3} ({mp3.stat().st_size // 1024} KB)")
