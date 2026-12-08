r"""Cut Lunar Orbit's elevation strip from NASA's LDEM_16.

Lunar Orbit reads assets\lunar\lola_strip_2240x5760_i16.bin, which is
committed, so this only needs running to rebuild that file from the source.
It is a port of OrbitalRust's spikes/fxlab/fetch_lola.py (the background
this saver recreates), minus the download: it does NOT fetch anything.

SOURCE
  NASA Lunar Reconnaissance Orbiter, Lunar Orbiter Laser Altimeter (LOLA),
  gridded data record LDEM_16, from the PDS Geosciences Node:
  https://pds-geosciences.wustl.edu/lro/lro-l-lola-3-rdr-v1/lrolol_1xxx/data/lola_gdr/cylindrical/img/ldem_16.img
  33 MB, public data. 5760 x 2880 samples, 16-bit little-endian signed
  integers, no header. Height in metres = value x 0.5, above a 1737.4 km
  sphere. Line 0 is 90 N; sample 0 is 0 E, longitude increasing east. 16
  samples per degree, about 1.895 km a sample at the equator.

WHAT IT WRITES
  The band 70 S to 70 N, all 360 degrees of longitude, turned so that the
  strip's long axis is the direction of travel:

    x (2240) = latitude, 70 N at x = 0    (north on the left)
    y (5760) = longitude, running WEST as y grows

  It wraps seamlessly in y. Drawn with y down and scrolled toward smaller y,
  that is flying east with north on the left: a true, unmirrored view.

  Why 70 degrees: the strip must be wide enough to cover the 4096-point-wide
  main screen with the ground moving up or down at the default zoom of 1.9
  (2240 texels x 1.9 = 4256 points). The cost is the map's own stretch away
  from the equator (it is an equal-angle grid): 2x at 60 degrees, 2.9x at 70.

THE PHOTO (optional second argument)
  NASA LRO Wide Angle Camera global mosaic (LROC, Arizona State University),
  WAC_GLOBAL_E000N0000_016P.IMG, 643 nm:
  https://pds.lroc.asu.edu/data/LRO-L-LROC-5-RDR-V1.0/LROLRC_2001/DATA/BDR/WAC_GLOBAL/WAC_GLOBAL_E000N0000_016P.IMG
  66 MB: a 23,040-byte label, then 5760 x 2880 32-bit little-endian floats
  (reflectance, I/F). The same 16 samples per degree and the same grid as
  the heights, and line 0 is 90 N like theirs, but sample 0 is 180 W where
  theirs is 0 E: a height sample s is photo sample (s + 2880) mod 5760.

  Writes assets\lunar\wac_strip_2240x5760_u8.bin in the heights' layout
  exactly, one byte a texel: reflectance stretched between its 0.5th and
  99.5th percentiles in this band, with a 0.7 gamma so the dark maria keep
  detail. So the same strip position is the same ground in both files.

USAGE
  python scripts\make-lunar-strip.py <path to ldem_16.img> [<path to WAC_GLOBAL_E000N0000_016P.IMG>]
"""
import array
import os
import sys

W, H = 5760, 2880
BAND = 1120  # lines either side of the equator: 70 degrees at 16 a degree

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "..", "assets", "lunar", "lola_strip_2240x5760_i16.bin")

if len(sys.argv) not in (2, 3):
    sys.exit(__doc__)
img = sys.argv[1]
if not os.path.exists(img) or os.path.getsize(img) != W * H * 2:
    sys.exit(f"{img} is missing or not {W * H * 2} bytes; download ldem_16.img first (URL above)")

dn = array.array("h")
with open(img, "rb") as f:
    dn.frombytes(f.read())
if sys.byteorder != "little":
    dn.byteswap()

top = H // 2 - BAND
# band[c] = one line of latitude, west to east
band = [dn[(top + c) * W:(top + c + 1) * W] for c in range(2 * BAND)]
strip = array.array("h", bytes(2 * (2 * BAND) * W))
for r in range(W):
    # Row r of the strip is one meridian. Row 0 is the file's last sample
    # (about 359.97 E, just short of where it started); as r grows the
    # longitude falls, i.e. the rows run west.
    s = W - 1 - r
    base = r * 2 * BAND
    for c in range(2 * BAND):
        strip[base + c] = band[c][s]
if sys.byteorder != "little":
    strip.byteswap()
os.makedirs(os.path.dirname(out), exist_ok=True)
with open(out, "wb") as f:
    f.write(strip.tobytes())
lo, hi = min(strip), max(strip)
print(f"wrote {os.path.abspath(out)}: {2 * BAND} x {W}, heights {lo * 0.5:.0f} m to {hi * 0.5:.0f} m")

# ---- the photo ----------------------------------------------------------------
if len(sys.argv) < 3:
    sys.exit(0)
WAC_LABEL = 23040
wac = sys.argv[2]
wac_out = os.path.join(here, "..", "assets", "lunar", "wac_strip_2240x5760_u8.bin")
if not os.path.exists(wac) or os.path.getsize(wac) != WAC_LABEL + W * H * 4:
    sys.exit(f"{wac} is missing or not {WAC_LABEL + W * H * 4} bytes; download the WAC mosaic first (URL above)")

px = array.array("f")
with open(wac, "rb") as f:
    f.seek(WAC_LABEL + top * W * 4)
    px.frombytes(f.read(2 * BAND * W * 4))
if sys.byteorder != "little":
    px.byteswap()

# Percentiles from every 101st texel, ignoring no-data (far outside 0..2).
sample = sorted(v for v in px[::101] if 0.0 <= v <= 2.0)
p_lo = sample[int(len(sample) * 0.005)]
p_hi = sample[int(len(sample) * 0.995)]
span = max(p_hi - p_lo, 1e-9)
tone = bytearray(2 * BAND * W)
for i, v in enumerate(px):
    x = (v - p_lo) / span
    x = 0.0 if x < 0.0 else (1.0 if x > 1.0 else x)
    tone[i] = int(255.0 * x ** 0.7 + 0.5)
del px

photo = bytearray(2 * BAND * W)
for r in range(W):
    # The heights' row r is their sample W - 1 - r; the photo's grid starts
    # half way round, so add 2880.
    s = (W - 1 - r + W // 2) % W
    base = r * 2 * BAND
    photo[base:base + 2 * BAND] = tone[s::W][:2 * BAND]
with open(wac_out, "wb") as f:
    f.write(photo)
print(f"wrote {os.path.abspath(wac_out)}: {2 * BAND} x {W}, reflectance {p_lo:.4f} to {p_hi:.4f} stretched to 0..255")
