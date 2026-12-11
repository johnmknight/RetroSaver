# Third-party licences

RetroSaver's own code is under the MIT licence (`LICENSE`). This file holds
the notices for other people's work that is shipped with it.

## Libraries compiled into the screensavers

Each `.scr` contains Microsoft's Rust bindings for Windows, from
<https://github.com/microsoft/windows-rs>, which are offered under the MIT
or Apache-2.0 licence. RetroSaver uses them under the MIT licence:

- windows 0.62, windows-core, windows-collections, windows-future,
  windows-link, windows-numerics, windows-result, windows-strings,
  windows-threading
- windows-sys 0.61

Other crates are used only while building and are not part of what ships
(windows-implement, windows-interface, proc-macro2, quote, syn,
unicode-ident, all MIT or Apache-2.0; embed-manifest, MIT).

```
MIT License

Copyright (c) Microsoft Corporation.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE
```

## Data and media shipped beside the screensavers

These are not covered by RetroSaver's MIT licence:

- **Lunar Orbit heights:** NASA / GSFC / LOLA Science Team (LRO LOLA
  LDEM_16). NASA data; see `assets/lunar/SOURCES.md`.
- **Lunar Orbit photographs:** NASA / GSFC / Arizona State University (LROC
  Wide Angle Camera mosaic). See `assets/lunar/SOURCES.md`.
- **Storm recordings:** public domain, from Wikimedia Commons. See
  `assets/storm/SOURCES.md`.
- **Skyline soundtrack:** made from two CC0 recordings from Freesound, a
  Brooklyn night rooftop by SpliceSound and a distant police siren by
  kyles. See `assets/skyline/SOURCES.md`.

## Music compiled into Retro PC Christmas

Nothing is shipped beside this screensaver. Its seven carols are compiled
in as tables of notes (`src/savers/xmas/carols.rs`), which
`scripts/make-xmas-carols.py` reduces from MIDI files kept in
`assets/xmas/carols/source/`. Every tune is in the public domain. Each
MIDI file was offered by its source (the Mutopia Project, Wikimedia Commons
or the Open Hymnal Project) as Public Domain or CC0, as read from the
source's page when it was fetched. See `assets/xmas/SOURCES.md` for each
file's source, stated licence and checksum.

RetroSaver is not affiliated with or endorsed by NASA, DC Comics or Warner
Bros., or by the makers of the Christmas demos and cards that Retro PC
Christmas pays tribute to, or by the owners of anything else its scenes may
call to mind.
