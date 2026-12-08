"""Make Flying Orions' thruster sound from nothing but shaped noise.

A small attitude thruster heard close by is a short, sharp hiss: a burst
of broadband noise that starts at once and dies away within a tenth of a
second, with a little low "chuff" as the valve opens. Made here from
random numbers, so the sound is entirely this project's own (it replaced
a clip whose source was not recorded).

    python scripts/make-thruster-sound.py target/rcs-thruster.wav
    ffmpeg -y -i target/rcs-thruster.wav -c:a libmp3lame -b:a 160k assets/orion/rcs-thruster.mp3

The same seed always gives the same sound.
"""
import struct
import sys
import wave

import numpy as np

RATE = 48000
SECONDS = 0.1
# Loudness to match the clip it replaced: peaks near -5 dBFS.
PEAK = 10 ** (-5.0 / 20)


def one_pole_low(x, cutoff):
    a = np.exp(-2 * np.pi * cutoff / RATE)
    y = np.empty_like(x)
    acc = 0.0
    for i, v in enumerate(x):
        acc = (1 - a) * v + a * acc
        y[i] = acc
    return y


def band(x, low, high):
    # High-pass by subtracting a low-passed copy, then low-pass; twice
    # each, for a gentler hiss without the harshness of raw white noise.
    for _ in range(2):
        x = x - one_pole_low(x, low)
    for _ in range(2):
        x = one_pole_low(x, high)
    return x


def channel(rng):
    n = int(RATE * SECONDS)
    t = np.arange(n) / RATE
    # The hiss: a 3 ms rise, then a fast decay, gone by the end.
    envelope = np.minimum(t / 0.003, 1.0) * np.exp(-t / 0.05) * (1 - t / SECONDS) ** 1.5
    hiss = band(rng.standard_normal(n), 900.0, 9000.0) * envelope
    # The valve's chuff: a low, very short burst under the hiss.
    chuff = band(rng.standard_normal(n), 120.0, 600.0) * np.minimum(t / 0.002, 1.0) * np.exp(-t / 0.012)
    return hiss + 0.6 * chuff


def main():
    out = sys.argv[1]
    rng = np.random.default_rng(1969)
    # Two channels from different noise: a little width, as a real hiss has.
    left, right = channel(rng), channel(rng)
    scale = PEAK / max(np.abs(left).max(), np.abs(right).max())
    frames = np.stack([left, right], axis=1) * scale
    with wave.open(out, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<hh", int(a * 32767), int(b * 32767)) for a, b in frames))


if __name__ == "__main__":
    main()
