"""Convert the Orion artwork into the raw pixel file the screensaver embeds.

WHY THIS EXISTS
---------------
The screensaver has no image-decoding library - keeping the .scr free of
dependencies is the point - so it cannot read a PNG at run time. This script
does the decoding once, ahead of time, and writes the pixels out in exactly
the layout the Rust code wants. The result is compiled into the .scr with
include_bytes!.

INPUTS
    assets/orion/Orion-fold-sprite-sheet.png
        A 512x512 sheet of 16 frames, each 128x128, in reading order. Frame 1
        has the solar arrays fully folded; frame 16 has them fully deployed.

    assets/orion/rcs-frames/Orion-RCS-NN.png  and  timing.json
        A 40-frame animation of a stowed Orion sidestepping with its RCS
        thrusters firing. Only five of those frames are used here (see
        "THE THRUSTER FRAMES" below).

OUTPUT
    assets/orion/frames.bin
        20 frames x 128 rows x 128 pixels, 4 bytes per pixel, no header.
        Bytes are B, G, R, A - which a little-endian machine reads back as
        the 32-bit value 0xAARRGGBB, the same layout Windows bitmaps use.

        frames  0..15   solar arrays, folded -> deployed
        frame   16      thrusters pushing the craft UP-LEFT,    flicker A
        frame   17      thrusters pushing the craft UP-LEFT,    flicker B
        frame   18      thrusters pushing the craft DOWN-RIGHT, flicker A
        frame   19      thrusters pushing the craft DOWN-RIGHT, flicker B

    docs/screenshots/orion-thruster-frames.png
        The four thruster frames enlarged, to check by eye.

THE THRUSTER FRAMES
-------------------
The RCS animation cannot be used as delivered, for two reasons:

  1. It was rendered about 22% larger than the fold animation. Switching
     between the two sets would make the spacecraft visibly jump in size.
  2. The sideways movement is baked into each frame as a pixel offset, but
     the screensaver moves the craft itself, by however far it needs to go.

So instead of using its frames whole, this script lifts out just the thruster
plumes and puts them onto the folded-arrays frame from the fold animation:

  - undo each frame's baked-in offset (timing.json records it);
  - the plume is whatever differs from the animation's own idle frame;
  - shrink the plume to the fold animation's scale and position;
  - draw it over fold frame 1 (arrays folded).

The 40 frames only ever show four distinct plume pictures - two thrust
directions, each with two alternating flicker frames - so four is all we keep.

Re-run this whenever the artwork changes:

    python scripts/pack-sprites.py
"""

import json
from pathlib import Path

import numpy as np
from PIL import Image

FRAME = 128
COLUMNS = 4
FOLD_FRAMES = 16

# How the RCS animation's picture maps onto the fold animation's: shrink it
# by SCALE, then place its top-left corner at OFFSET. Found by trying every
# combination and keeping the one where the two idle spacecraft overlap best;
# the assertion below fails loudly if new artwork no longer fits.
RCS_SCALE = 0.82
RCS_OFFSET = (3, 12)

# (frame number in the RCS animation, meaning). Frames 5/6 and 13/14 are the
# two flicker frames of each thrust direction.
THRUSTER_FRAMES = [
    (5, "up-left, flicker A"),
    (6, "up-left, flicker B"),
    (13, "down-right, flicker A"),
    (14, "down-right, flicker B"),
]

root = Path(__file__).resolve().parent.parent
orion = root / "assets" / "orion"
out_path = orion / "frames.bin"
check_path = root / "docs" / "screenshots" / "orion-thruster-frames.png"

# ---- fold frames ------------------------------------------------------------

sheet = Image.open(orion / "Orion-fold-sprite-sheet.png").convert("RGBA")
assert sheet.size == (FRAME * COLUMNS, FRAME * FOLD_FRAMES // COLUMNS), sheet.size

frames = []
for index in range(FOLD_FRAMES):
    left = (index % COLUMNS) * FRAME
    top = (index // COLUMNS) * FRAME
    frames.append(np.asarray(sheet.crop((left, top, left + FRAME, top + FRAME))).copy())
folded = frames[0]

# ---- thruster frames --------------------------------------------------------

timing = json.loads((orion / "rcs-frames" / "timing.json").read_text())["frames"]


def rcs_frame(number):
    """Load RCS frame `number` (1-based) with its baked-in offset undone."""
    image = np.asarray(Image.open(orion / "rcs-frames" / f"Orion-RCS-{number:02}.png").convert("RGBA"))
    dx, dy = timing[number - 1]["offset_px"]
    restored = np.zeros_like(image)
    # The art was pasted at (dx, dy); copy it back to (0, 0). The slices clip
    # whichever edge the shift pushed past.
    source = image[max(0, dy):FRAME + min(0, dy), max(0, dx):FRAME + min(0, dx)]
    y0, x0 = max(0, -dy), max(0, -dx)
    restored[y0:y0 + source.shape[0], x0:x0 + source.shape[1]] = source
    return restored


def shrink(image):
    """Scale a 128x128 RGBA array to the fold animation's scale and position."""
    size = round(FRAME * RCS_SCALE)
    small = np.asarray(Image.fromarray(image).resize((size, size), Image.Resampling.NEAREST))
    placed = np.zeros_like(image)
    ox, oy = RCS_OFFSET
    placed[oy:oy + size, ox:ox + size] = small
    return placed


idle = rcs_frame(1)

# Sanity check on the alignment constants: the shrunk RCS idle craft should
# sit almost exactly on the folded craft from the fold animation.
a = shrink(idle)[:, :, 3] > 0
b = folded[:, :, 3] > 0
overlap = (a & b).sum() / (a | b).sum()
assert overlap > 0.9, f"RCS frames no longer line up with the fold frames (overlap {overlap:.2f})"
print(f"RCS idle overlaps folded frame by {overlap:.0%}")

for number, meaning in THRUSTER_FRAMES:
    fired = rcs_frame(number)
    # The plume: every pixel that differs from the idle craft.
    plume = np.zeros_like(fired)
    differs = np.any(fired != idle, axis=2) & (fired[:, :, 3] > 0)
    plume[differs] = fired[differs]
    plume = shrink(plume)

    frame = folded.copy()
    lit = plume[:, :, 3] > 0
    frame[lit] = plume[lit]
    frames.append(frame)
    print(f"thruster frame from RCS {number:2} ({meaning}): {lit.sum()} plume pixels")

# ---- write ------------------------------------------------------------------

data = bytearray()
for index, frame in enumerate(frames):
    alpha = frame[:, :, 3]
    # The art uses hard edges: a pixel is either fully there or not. Anything
    # else would need blending, which the screensaver skips.
    assert np.isin(alpha, (0, 255)).all(), f"frame {index} has a semi-transparent pixel"
    # RGBA -> BGRA
    data += frame[:, :, [2, 1, 0, 3]].tobytes()

out_path.write_bytes(data)
print(f"wrote {out_path} ({len(frames)} frames, {len(data)} bytes)")

# ---- a picture to check by eye ----------------------------------------------

zoom = 4
check = Image.new("RGB", (FRAME * zoom * 4, FRAME * zoom), (0, 0, 0))
for i, frame in enumerate(frames[FOLD_FRAMES:]):
    tile = Image.new("RGBA", (FRAME, FRAME), (0, 0, 0, 255))
    tile.alpha_composite(Image.fromarray(frame))
    check.paste(tile.resize((FRAME * zoom, FRAME * zoom), Image.Resampling.NEAREST).convert("RGB"), (i * FRAME * zoom, 0))
check_path.parent.mkdir(parents=True, exist_ok=True)
check.save(check_path)
print(f"wrote {check_path}")
