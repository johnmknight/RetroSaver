# Lunar Orbit data sources

**Thank you, NASA!** Both files below come from NASA's Lunar Reconnaissance
Orbiter, free to everyone. Thanks to the LOLA Science Team (NASA Goddard
Space Flight Center), the LROC team (Arizona State University), and NASA's
Planetary Data System for measuring the Moon, photographing it, and keeping
it all open to the world.

Both files are cut from NASA public data by `scripts/make-lunar-strip.py`,
which documents their layout and rebuilds them from the originals. They
share one layout exactly (2240 across the track, latitude 70 N to 70 S;
5760 along it, longitude running west), so the same position in each is the
same ground.

## Heights: `lola_strip_2240x5760_i16.bin` (25,804,800 bytes)

- **Mission and instrument:** NASA Lunar Reconnaissance Orbiter (LRO), Lunar
  Orbiter Laser Altimeter (LOLA).
- **Product:** LOLA gridded data record LDEM_16 (16 samples per degree,
  equirectangular), from the PDS Geosciences Node, Washington University in
  St. Louis:
  https://pds-geosciences.wustl.edu/lro/lro-l-lola-3-rdr-v1/lrolol_1xxx/data/lola_gdr/cylindrical/img/ldem_16.img
- **Credit:** NASA / GSFC / LOLA Science Team; distributed by the NASA
  Planetary Data System.
- SHA-256 `C576C42F9399299A9520CE020AF07F1DBBBB57E8273C84ACAFBBA7290248A4A1`.

## Photo: `wac_strip_2240x5760_u8.bin` (12,902,400 bytes)

- **Mission and instrument:** NASA Lunar Reconnaissance Orbiter (LRO), Lunar
  Reconnaissance Orbiter Camera (LROC), Wide Angle Camera.
- **Product:** WAC global mosaic, 643 nm, 16 samples per degree,
  `WAC_GLOBAL_E000N0000_016P.IMG`, from the LROC data node at Arizona State
  University:
  https://pds.lroc.asu.edu/data/LRO-L-LROC-5-RDR-V1.0/LROLRC_2001/DATA/BDR/WAC_GLOBAL/WAC_GLOBAL_E000N0000_016P.IMG
- **Credit:** NASA / GSFC / Arizona State University.
- One byte a texel: reflectance stretched between its 0.5th and 99.5th
  percentiles in the band, with a 0.7 gamma.
- SHA-256 `F15E5CFA40119BEBCF657EF111A2B384EEF64D830E6137CD9268F3D32F250F50`.

## Lander: `lander_frames.bin` and `lander_mesh.bin`

Not NASA data. The lander that flies over Lunar Orbit, rendered twice (textured, and as a blueprint drawing), packed by
`scripts/render-lander.py`, which also documents the file's layout.

- **Model:** John M. Knight's own lander model, made with Meshy
  (image-to-3D) on 8 Dec 2026. The model file (a 353 MB .blend) is kept
  outside the repository; only the rendered frames are here.
- **Rendered:** in Blender 5.2 (EEVEE), 512 x 512, one three-quarter view:
  the coloured picture and the blueprint drawing.
- **Live model:** `lander_mesh.bin`, the model simplified to 80,000
  triangles with its colour texture at 1024 x 1024 and the render's camera
  and Sun, for the saver to draw in 3D.

Both NASA copies were taken on 6 Dec 2026 from the data folder of
another of the author's projects (OrbitalRust's `spikes/fxlab/data/`),
where its `fetch_lola.py` made them the same day from the sources above.
