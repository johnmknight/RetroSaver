# RetroSaver

Native Windows screensavers (`.scr`) in the spirit of the early-90s classics,
written from scratch in Rust. One small, dependency-free file each.

| Screensaver | File | What it is |
|---|---|---|
| **Skyline** | `RetroSaverSkyline.scr` | A black screen slowly becomes a city at night: window lights come on one at a time, stars gather above, a red light blinks on the tallest roof, and now and then a shooting star crosses. |
| **Flying Orions** | `RetroSaverFlyingOrions.scr` | The flying-objects format with a twist: a flock of Orion spacecraft drifts from the top right to the bottom left, each slowly folding and unfolding its four solar arrays. |
| **Storm** | `RetroSaverStorm.scr` | A modern take on the rain-and-lightning module: rain falling through the dark in depth, gusting wind, lightning that lights the clouds from inside and sometimes forks down the screen, and a storm that builds and eases. |
| **Gotham Skyline** | `RetroSaverGothamSkyline.scr` | A black art-deco city on a harbour under a red night sky, drawn in 3D in the style of 1990s animated backgrounds painted on black paper. It appears one tower at a time, from the waterfront back to the skyline, under clouds that drift slowly across the sky, while tiny police airships drift over it sweeping searchlights. |
| **Lunar Orbit** | `RetroSaverLunarOrbit.scr` | The Moon's real relief passing slowly underneath, as if in orbit tracking over it: contour lines of NASA laser-altimeter heights over a moving latitude/longitude grid, in ice blue on near-black, crossfading slowly to NASA photo imagery of the same ground and back. |
| **Retro PC Christmas** | `RetroSaverRetroPCChristmas.scr` | A show of Christmas scenes drawn the way a PC of the late 1980s drew them, 320 by 200 in 16 colours with dithered shading: a greeting card, a Victorian street at night, a cathedral's stained-glass window, a tree with blinking lights, a snowman, a fireplace with stockings, and a closing card, one after another like the Christmas demos that ran in shop windows then. |

<table>
  <tr>
    <td align="center"><img src="docs/images/skyline.png" width="260" alt="Skyline: a pixel-art city at night, its windows lit"><br><b>Skyline</b></td>
    <td align="center"><img src="docs/images/flying-orions.png" width="260" alt="Flying Orions: spacecraft with solar arrays drifting past the stars"><br><b>Flying Orions</b></td>
    <td align="center"><img src="docs/images/storm.png" width="260" alt="Storm: rain at night and a fork of lightning"><br><b>Storm</b></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/images/gotham-skyline.jpg" width="260" alt="Gotham Skyline: an art-deco city under a red sky, with a full moon, searchlight airships and a harbour"><br><b>Gotham Skyline</b></td>
    <td align="center"><img src="docs/images/lunar-orbit-lander.jpg" width="260" alt="Lunar Orbit: a lunar lander firing its engines over NASA photographs of the Moon"><br><b>Lunar Orbit</b>, the lander</td>
    <td align="center"><img src="docs/images/lunar-orbit-contours.jpg" width="260" alt="Lunar Orbit: the Moon as a glowing contour map from NASA heights"><br><b>Lunar Orbit</b>, contours</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/images/retro-pc-christmas-street.png" width="260" alt="Retro PC Christmas: a Victorian street at night in 16 colours, with gas lamps and carol singers"><br><b>Retro PC Christmas</b>, the street</td>
    <td align="center"><img src="docs/images/retro-pc-christmas-tree.png" width="260" alt="Retro PC Christmas: a Christmas tree with coloured lights, presents and a toy train"><br><b>Retro PC Christmas</b>, the tree</td>
    <td align="center"><img src="docs/images/retro-pc-christmas-window.png" width="260" alt="Retro PC Christmas: a cathedral's stained-glass window over an altar with candles"><br><b>Retro PC Christmas</b>, the window</td>
  </tr>
</table>

Lunar Orbit's pictures show NASA data: heights from NASA / GSFC / LOLA
Science Team, photographs from NASA / GSFC / Arizona State University.

**Download:** the installer for Windows 10 and 11 is on the
[Releases page](https://github.com/johnmknight/RetroSaver/releases/latest)
(see [Install](#install)).






*Lunar Orbit: heights from NASA's Lunar Reconnaissance Orbiter, Lunar
Orbiter Laser Altimeter (NASA / GSFC / LOLA Science Team).*

## Credits

Lunar Orbit is drawn from NASA public data:

- **Heights:** NASA Lunar Reconnaissance Orbiter, Lunar Orbiter Laser
  Altimeter (LOLA), gridded data record LDEM_16. Credit: NASA / GSFC / LOLA
  Science Team. Distributed by the NASA Planetary Data System, Geosciences
  Node, Washington University in St. Louis.
- **Photographs:** NASA Lunar Reconnaissance Orbiter Camera (LROC), Wide
  Angle Camera global mosaic. Credit: NASA / GSFC / Arizona State
  University.
- **The lander** that flies over is John M. Knight's own model (generated
  with Meshy from his prompt), rendered by `scripts/render-lander.py`; not
  NASA data.
- **The Flying Orions spacecraft** is rendered from a 3D model generated by
  AI for this project; its design is inspired by NASA's Orion spacecraft.

**Thank you, NASA!** Every height and every photograph in Lunar Orbit was
measured from lunar orbit by the Lunar Reconnaissance Orbiter, circling the
Moon since 2009, and NASA gives it all away free to anyone who wants it.
Thank you too to the LOLA Science Team at NASA's Goddard Space Flight Center,
who built the laser altimeter and mapped the heights; to the LROC team at
Arizona State University, who built the camera and assembled the
photographs; and to NASA's Planetary Data System (its Geosciences Node at
Washington University in St. Louis, and the LROC data node at Arizona State)
for keeping it open to the world. This screensaver could not exist without
them.

The same credits, and the same thanks, are on Lunar Orbit's settings dialog
and its Help page.
Source URLs and checksums: `assets/lunar/SOURCES.md`. Storm's recordings
have their own sources and licences in `assets/storm/SOURCES.md`, and
Skyline's city soundtrack (a Brooklyn night rooftop with a distant police
siren, both CC0 from Freesound, by SpliceSound and kyles) in
`assets/skyline/SOURCES.md`.

## Licence

RetroSaver's code is under the [MIT licence](LICENSE), copyright John M.
Knight. The licence covers the code only. It does not cover NASA's lunar
heights and photographs (credited above), the Storm recordings (public
domain, Wikimedia Commons), the Skyline soundtrack's recordings (CC0,
Freesound), the Retro PC Christmas carols (public-domain tunes, in settings
their typesetters gave to the public domain or released as CC0), or the
libraries listed in
[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md), which keep their own
terms.

RetroSaver is not affiliated with or endorsed by NASA, DC Comics or Warner
Bros. Gotham Skyline is a homage to a drawing style; Lunar Orbit uses NASA
data under NASA's media guidelines, which do not imply endorsement.

Retro PC Christmas is a tribute to the Christmas demos and electronic
Christmas cards of the 1980s and 1990s, which its Help page lists by name.
Every picture in it is drawn by its own code and every note is played by its
own code; nothing from those programs is included. RetroSaver is not
affiliated with or endorsed by their makers, or by the owners of anything
else its scenes may call to mind.

## Build

Needs the Rust toolchain (MSVC target). Nothing else: no Windows SDK
resource compiler, no GPU libraries.

```powershell
powershell -File scripts\build.ps1
```

This produces both `.scr` files in `dist\`.

## Install

**With the installer:** run `RetroSaver-Setup-<version>.exe` (from the
repository's Releases, or built as below). It asks for administrator rights,
installs all six screensavers so they appear in Screen Saver Settings, puts
their data and audio in `C:\ProgramData\RetroSaver`, and can set Lunar Orbit
as your screensaver. Uninstall it from Settings > Apps like any program; that
removes everything it installed. It is not code-signed, so Windows
SmartScreen may warn before running it ("More info", then "Run anyway").

To build the installer (needs [Inno Setup 6](https://jrsoftware.org/isinfo.php),
`winget install JRSoftware.InnoSetup`):

```powershell
powershell -File scripts\make-installer.ps1
```

It builds the screensavers, then writes
`installer\Output\RetroSaver-Setup-<version>.exe` from `installer\RetroSaver.iss`.

**From a build, without the installer** (for development):

```powershell
powershell -File scripts\install.ps1 -System -Saver skyline
```

Copies the `.scr` files into `C:\Windows\System32` (Windows shows a UAC
prompt), puts the audio in `C:\ProgramData\RetroSaver`, then selects the one
named and opens Screen Saver Settings so you can set the wait time.

**Why System32:** the drop-down in Screen Saver Settings lists only the
`.scr` files in `C:\Windows\System32`, plus whichever one is currently
selected. Installed anywhere else, a screensaver works while selected but
disappears from the list the moment you pick another.

Without `-System` the files go to `C:\ProgramData\RetroSaver` instead: no
administrator rights needed, but only the selected one is listed. Add
`-CopyOnly` to update files without changing the selection.

After copying, the script compares every installed file with the built one
(by SHA-256) and lists each with its full path, marked `ok`, `MISSING` or
`OUT OF DATE`. It stops with an error if any is wrong.

**Why ProgramData and not `%LOCALAPPDATA%`:** when a script runs inside a
packaged (Microsoft Store style) app, Windows silently redirects its writes
under `AppData` into that app's private folder. The script sees the files;
the real screensaver does not, and runs silent.

To uninstall, pick another screensaver, delete `RetroSaver*.scr` from where
they were installed, and delete `C:\ProgramData\RetroSaver`.

## Settings

Screen Saver Settings -> **Settings...**, or run a `.scr` with `/c`.
Every screensaver's settings dialog has a **Help** button, which opens a
page explaining each setting, its range and its default, in the dialog's
language. Settings are stored in the registry under
`HKEY_CURRENT_USER\Software\RetroSaver\<Saver>`.

## Languages

The settings dialogs, their readouts and Help pages, and Lunar Orbit's
on-screen notes come in eleven languages: English, Simplified Chinese, Spanish, Russian,
Brazilian Portuguese, German, French, Japanese, Korean, Polish and Italian.


- **Which one:** the language Windows is displayed in, if there is a
  translation for it, and English otherwise. Spanish covers every Spanish
  locale and Brazilian Portuguese covers Portugal too. Traditional Chinese
  (Taiwan, Hong Kong) gets English for now rather than Simplified script.
  To force a language, set the environment variable `RETROSAVER_LANGUAGE`
  to its code (`de`, `ja`, `pt-BR`...); that is how the screenshots are
  made.
- **What is translated:** every screensaver's dialog (buttons, title,
  setting names, readouts with the language's decimal mark and units) and
  Help page, and Lunar Orbit's credit line and missing-data notes.
- **Where the words are:** one plain-text file per language in `lang/`,
  compiled into every `.scr`, so nothing extra is installed.
  `lang/en.txt` is the source and explains the format. A missing word falls
  back to English rather than leaving a gap.
- **Checked by tests:** every translation has every key and no others, the
  same `{placeholders}`; for every screensaver, a Help page of the same
  shape as English whose headings match that language's own setting names,
  with the same ranges and defaults as the settings themselves; and the NASA
  credits word for word.
- **Seen, not just tested:** `scripts/test-languages.ps1` opens the dialog
  and Help page in every language and draws both missing-data screens
  (`examples/lunar_note.rs`), into `docs/screenshots/lang/` (working
  pictures, not kept in the repository).
- **Layout follows the words:** the dialog's label and readout columns and
  its buttons widen to fit the longest text in the language in use. The
  on-screen note is set in a Windows font (Consolas, or the system's
  Chinese, Japanese or Korean face) on a dark panel, so it reads in any
  script and over any part of the map. (In Japanese and Korean the folder
  path shows `¥` or `₩` for `\`, as those fonts always draw it.)
- **The translations are machine-made** and have not yet been reviewed by
  native speakers. Corrections are a matter of editing the language's text
  file.

### Skyline


| Setting | Default | Meaning |
|---|---|---|
| Speed | 100% | How fast the scene evolves. At 100% a city takes about three minutes to come up from black. Does not change how full it ends up. |
| Building height | 35% | Tallest possible building, as a share of the screen. |
| Buildings | 70 | How many buildings, per 1920 cells of picture width. |
| Window lights | 100% | How fully lit the city ends up. |
| Stars | 100% | How full the sky ends up. |
| Shooting stars | 5 / min | Average rate. |
| Rooftop flasher | On | Blinking red light on the tallest building. |
| Pixel size | Auto | Screen pixels per drawn pixel. Auto gives 2 at 1080p, 4 at 4K. |
| New city every | 20 min | Fade out and lay out a fresh skyline. |
| City sound | Off | Loop a five-minute recording of city ambience while the screensaver is up. |
| Volume | 40% | Loudness of the city sound. |

The sound is `NYC-Soundscape-5min.mp3`, looked for beside the `.scr` and then
in `C:\ProgramData\RetroSaver`; the build and install scripts put it there. It plays in full
screen only (never in the preview pane), once for the whole program however
many monitors there are, and if the file is missing the screensaver simply
runs silent.

### Flying Orions


| Setting | Default | Meaning |
|---|---|---|
| Spacecraft | 10 | How many are in flight, per monitor. |
| Speed | 100% | Flight speed. Each craft has its own speed within a range, so faster ones overtake slower ones. |
| Array folding | 100% | How often the solar arrays fold and unfold; about every seven seconds at 100%. Off keeps them deployed. |
| Stars | 100% | Density of the background star field. |
| Pixel size | Auto | Screen pixels per sprite pixel. Auto gives 1 at 1080p, 2 at 1440p and 4K. |
| Avoid each other | On | A craft about to run into another folds its arrays, sidesteps with a burst of thrusters, and unfolds again in its new lane. Off lets them fly through one another. |
| Thruster sound | On | A short hiss for each thruster burn (two per sidestep: one to start moving, one to stop). Never plays in the preview pane. |
| Volume | 40% | Loudness of the thruster sound. |

How avoidance works: all craft fly the same heading, so two can only collide
if they are in the same "lane" and the one behind is faster. Every tenth of a
second each pair is checked; when a faster craft will reach a slower one in
its lane within five seconds, the faster one changes lane, away from the
other, by just enough to clear it.

### Storm


| Setting | Default | Meaning |
|---|---|---|
| Rain | 100% | How many drops are falling at the height of the storm. |
| Wind | 100% | How far the rain slants, and how much it gusts. Calm falls straight down. |
| Lightning | 100% | How often; about every six seconds at 100% at the height of the storm. None turns it off. |
| Storm builds and eases | On | Rain, gusts and lightning rise and fall together over about five minutes. Off holds the storm at full strength. |
| Gentle flashes | On | Limits each flash to two pulses at least a fifth of a second apart, under half brightness, with flashes at least a second apart. Off allows up to four rapid full-brightness pulses. |
| Pixel size | Auto | Screen pixels per drawn pixel. Auto gives 2 at 1080p and 1440p, 4 at 4K. |

Gentle flashes is on by default because full-screen strobing is unpleasant
for anyone and a real hazard for people with photosensitive epilepsy. The
bolt itself stays crisp either way; it is the cloud glow that is held back.

| Storm sound | On | Play a 17-minute recording of a real thunderstorm, and time the lightning to its thunder. |
| Volume | 40% | Loudness of the storm sound. |

**In step with the sound.** The soundtrack is one long field recording, not
a rain loop with thunder effects on top. `scripts/make-storm-cues.py` scans
it once for thunder (bursts of low-frequency sound standing out above the
rain) and writes `assets/storm/cues.txt`, which is compiled in. While the
recording plays, the screensaver asks Windows how far through it playback
is, and:

- starts each flash a little *before* its thunder, as in life. Loud thunder
  means a close strike: a short gap (0.15 s) and probably a bolt. Faint
  thunder gets a longer gap (up to 1.6 s) and usually just a glow.
- makes the rain on screen as heavy as the rain sounds, when "Storm builds
  and eases" is on.

With sound off, lightning and the storm's rise and fall are random.
The Lightning setting only sets how often random lightning comes; with the
sound on, the recording decides (None still switches lightning off).

`scripts\test-sync.ps1` checks this for real: it runs Storm with the sound
on and prints the sky's brightness several times a second, so the flash can
be seen landing at the thunder. Audio sources and licences are listed in
`assets/storm/SOURCES.md`.

### Gotham Skyline

| Setting | Default | What it does |
|---|---|---|
| Building speed | 100% | How fast the city fills in. At 100% a whole city takes about three and a half minutes (211 seconds on a 1080p screen, 212 on a 5120x1440 one). |
| Building height | 100% | Scales every tower. |
| Buildings | 100% | How closely the towers stand in each row. |
| Airships | 3 | How many are in the air. None removes them. |
| Airship speed | 100% | How fast they fly. At 100% one crosses the picture in two to nearly five minutes. |
| Searchlights | On | Whether the airships' beams come on. |
| Rooftop flashers | On | Blinking red lights on the tops of the taller towers. |
| Pixel size | Auto | Screen pixels per picture cell. Auto gives 1 at 1080p and 1440p (the full detail of the screen, no visible blocks) and 2 at 4K. A larger size gives a blocky look and costs less to draw. |
| Keep finished city | 5 min | How long a finished city stays before it fades and a new one begins. Forever keeps it. |
| Cloud drift | 100% | How fast the clouds slide across the sky, left to right. At 100% a cloud takes about five minutes to cross a 1080p screen. Still stops them. |
| Chimney smoke | On | Smoke rising from the stacks of the chemical works and blowing away to the right. |
| Use graphics card | On | Draw the sky, water and smoke with Direct3D 11. Off draws everything on the processor; the picture is the same. If the graphics card fails the saver switches itself to the processor and notes why in `C:\ProgramData\RetroSaver\gotham-gpu.log`. |
| Smooth edges | On | Takes the staircase off slanting edges (FXAA, done by the graphics card as it puts the frame on screen). No effect with the graphics card off. |
| Harbour patrol boat | On | A police launch (an 11-metre picket boat, to scale) that patrols back and forth across the harbour at about 8 knots, sweeping a searchlight over the water and the waterfront. The light obeys "Searchlights". |
| Moon | On | A full moon that crosses the sky once an hour, behind the towers and the clouds, reflected in the harbour. |
| Harbour fog | On | Low banks of mist drifting along the waterfront, veiling the foot of its buildings, and a sheet of mist lying on the harbour and up the river, thickening toward the shore. Drawn by the graphics card. |
| Liner and freighter | On | A 1930s transatlantic liner (214.9 by 26.2 metres) and a 1939 cargo freighter (139.9 by 19.2 metres), to scale and solid (drawn by the same renderer as the buildings), each crossing the harbour slowly from time to time, in lanes of their own. The freighter berths at the harbour wall when there is room for her. |
| Trains and traffic | On | The trains on the elevated railway and the cars on the skyway. The viaducts themselves are always built. |

The show: the red sky fades in over an empty harbour and black land with
its street grid drawn on it. First the water line appears: a stone quay
along the shore and both banks of the river. Then towers appear one at a
time, each whole and in place, the waterfront first and each later row
behind it, until five rows stand one behind the other. Then it
holds, with the water rippling and airships searching, and starts again.

All the while the clouds drift slowly across the sky from left to right,
behind a city that stays where it is, and the water mirrors them. This is
what keeps the picture changing once the city is finished. The clouds are
painted once on a strip two screens wide whose ends join, so they come
round again without a seam.

Unlike Skyline, the buildings are the picture, and they are real 3D:

- **Boxes in perspective.** A tower is a stack of boxes (setback tiers, then
  a stepped cap, spire or mast) on a street grid turned about 24 degrees to
  the camera, so every block shows a lit front and a side in shadow. The
  camera looks level across the city, which keeps vertical edges vertical.
- **A depth buffer** keeps a distance for every cell, so towers can be
  built in any order, a new tower appears behind nearer ones, and an
  airship passes behind a skyscraper.
- **Painted on black.** Shadow is black at every distance. The city
  is lit from its streets: a wall glows near the ground and fades as it
  climbs, so the top of every tower is a dark shape against the red sky.
  The near rows are dark slate blue, the great middle towers gold. The
  light is even across the width of the picture: every tower catches a
  fair share of it, some more than others, so lit fronts are spread right
  across the skyline instead of gathered in the middle.
- **Distance by colour.** Where towers are lit, the nearest are cold grey,
  the tall middle ones warm stone, and the farthest a dull red that barely
  lifts them off black.
- **Black ground and a street grid.** Below the horizon the land is black,
  not more sky, with streets drawn on it in dark grey: square blocks
  counted outward from each river bank and back from the shore. Every
  tower stands in a block, one to a lot, never on a street. Large far
  towers take a whole block; small near ones share a block four ways.
- **Height rules.** Heights are chosen by where a roof lands on screen and
  only then turned into a world height for the tower's distance:
  - each row has its own band, and the bands climb row by row: low on the
    waterfront, higher behind, with the tall middle row and the two rows
    behind it all reaching the upper part of the picture, so that rank
    stands behind rank and the skyline fills out as the city is built;
  - the city is planned front to back, and every tower must clear the roof
    line already in front of it; it is raised until it does, and only left
    out if that would take it well past its row's limit;
  - nothing may come near the roof of the tallest landmark, and that
    ceiling falls further toward the edges of the picture, so the skyline
    peaks near the middle;
  - one tallest landmark stands at the peak, with up to six lesser tall
    towers kept apart from it and from each other;
  - neighbours along a row take turns, tall then short.
- **Landmarks.** Every city has the same ten, one or more in each
  layer, told apart by their architecture alone. None carries a name or a
  sign; they are homages in shape only. Each is built round one thing you
  can recognise at a glance: columns, a dome, a wheel, a clock face.
  The tall ones stand about the skyline's peak, which moves from city to
  city, and their arrangement is mirrored at random. On the waterfront the
  courthouse and the museum trade places at random and all four are
  nudged a little; the chemical works keeps the left end and the circus
  the right, the only places where what stands on the docks does not hide
  them (measured over forty cities).
  - Front: a chemical works with round chimney stacks, domed tanks and
    pipes that bend over from one to the next; a courthouse, which is a
    temple front (steps, eight columns, a pediment); a museum with a
    columned porch and a dome on a drum; a circus on a fairground, with
    canvas tents, an arched gate, a ferris wheel that turns (once in 45
    seconds, its cars hanging upright), a roller-coaster you can see
    through, and a drop tower; a warehouse under an arched roof,
    with a giant lattice hammerhead crane (to the size of the Titan at Clydebank, 49 metres), on a pier of its own out in the harbour; and, tied up
    at the harbour wall beside it, a tramp steamer of the kind the 1933
    "King Kong" sails in: a "three-island" ship (forecastle, bridge,
    poop) with one tall funnel and two masts, grey-hulled (a curved hull: pointed raked bow, sheer line, round
    overhanging stern), nameless, under three gantry cranes and
    stacks of shipping containers on the quay,
    and to scale at 105 by 14.6 metres.
    Out on the water: a liner and a freighter of the 1930s that cross the
    harbour from time to time (the freighter, where the harbour wall has
    room, slows, is pushed sideways to the wall, stays ten minutes and
    leaves); a second freighter of the same type moored at the warehouse
    pier under its crane; a police launch that patrols the harbour; and a
    small police airship flying low over it. A moon crosses the sky once an
    hour, and banks of fog drift along the waterfront.
  - Between the waterfront and the row behind it, two viaducts cross the
    city, as roads and railways cross Anton Furst's Gotham (Batman, 1989).
    Each stands in the middle of a street of the grid, so neither runs
    through a building, and the grid's slant carries each from near the
    harbour on the left back into the city on the right:
    - an elevated railway of the New York kind, on steel bents (a pair of
      columns every 50 feet) with its rails 17 metres up, as on the high
      stretches of the Ninth Avenue el. It crosses the river's mouth on two
      through trusses and comes down to the harbour on the left, ending
      at a terminal by the quay with a station house and covered
      platforms, as the Manhattan els ended at South Ferry. Five-car
      trains (cars 14.6 metres long, red with a cream window band) run in
      from the right, slow to a stop at the platform, wait, and run back
      out, a train on each track in turn;
    - a skyway of the kind of the Pulaski Skyway (1932): four lanes on a
      steel deck truss, carried from pier to pier at the height of the
      river bridge it crosses on (34 to 46 metres), with cars of the day
      (black, maroon, green, navy, and yellow cabs) driving on the right,
      headlamps in front and tail lamps behind.
    Their steelwork is painted dark, as the els' was; the water mirrors
    the trains where they cross the river, and the fog veils whatever of
    them passes behind it.
  - Middle: the tallest tower in the city, a slim shaft on broad shoulders
    with two lower wings, always at the peak of the skyline; a clock tower
    with a pale face under a small dome, whose two hands show the real time
    on the computer's clock; police
    headquarters, a broad block with end pavilions, a central tower and a
    columned entrance.
  - Back: a cathedral with twin spires and, between them, a gable over a
    rose window; an asylum, wide and low with steep gables and a spired
    tower at the middle and each end.
- **Two ways to draw a frame.** At one cell to a screen pixel a wide
  monitor has seven million cells, and the sky, the water and the smoke
  each touch most of them every frame: about 27 ms on the processor, of
  the 33 a frame allows. So this module, alone among the four, splits the
  work. The processor still designs the city, paints each building once,
  works out what the water mirrors, and draws the small moving things
  (flashers, clock hands, wheel, trains and cars, airships) into two
  see-through layers.
  The graphics card, through Direct3D 11 and three short shaders
  (`src/savers/gotham/shaders.hlsl`), draws the sky, the smoke and the
  water and lays the layers over them: under 5 ms. The processor path is
  still whole, and is what the tests, the offscreen pictures and the
  Settings preview use; `examples/gpu_check.rs` draws one frame both ways
  and compares them.
- **Curved shapes.** Tents, domes, round stacks and arched roofs are not
  boxes. Each is described as "a height above every spot of a footprint",
  and drawn by ray marching: for each cell, follow the line of sight out
  from the camera in small steps until it goes under the surface.
  Triangles (gables), pipe bends, wheels and the coaster are flat walls
  with the unwanted part cut away.
  Each takes a whole block and is never dropped for being hidden: it is
  made as tall as it takes to be seen.
- **The sky** is a flat, saturated red crossed by black streaks of cloud.
  No stars.
- **Harbour, river and bridges.** The city stands on the far shore of a
  harbour that fills the foot of the picture, edged by a stone quay, with
  piers running out into it. A river runs from the harbour back through the city, and three
  bridges cross it on open arches; the nearest has a pair of towers.
- **Water** is a true mirror, and ripples. For each cell of water the
  line of sight is followed as it bounces off the surface (which is the
  same as looking up from a camera sunk as far below the water as ours
  is above it) until it meets something. So each thing is mirrored about
  its own waterline: the quay's foot is reflected at the shore, the
  warehouse hangs upside down beneath itself, and the waterfront hides the
  towers behind it in the reflection as it would in life. Where each cell
  looks is worked out when a building appears, not every frame.
- **Airships** are lettered POLICE, fly slowly, and pass behind nearer
  towers. Their searchlights switch on and off and sweep.
- **Rooftop flashers.** The tallest towers of each row, and every landmark,
  carry a blinking red
  light, each keeping its own time: a nod to real skylines and to the
  flasher on the tallest roof of the original Skyline. They are hidden
  behind nearer towers and mirrored in the water.
- **No lit windows.** The flashers are the only lights in the city.

### Lunar Orbit


The settings dialog carries the data's credit and a thank-you to NASA, and
its **Help** button opens a page explaining every setting: what it does,
its range and default, and how it works with the others. The page ends with
the thanks and the full credits.


The page is written in a small markup in the saver's source (`#` title,
`## Setting | range`, `- Term: text`) and shown as formatted rich text; if
Windows' rich text box were missing it would show as plain text instead. (Any saver can have a Help
page and a credit line, through `Spec::help` and `Spec::credit`; Lunar
Orbit is the first.)

| Setting | Default | What it does |
|---|---|---|
| Speed | 100% | How fast the ground passes. At 100% it moves 4.2 texels (about 8 km of Moon) a second, and one lap of the Moon takes about 23 minutes. Ground speed is constant in texels, so zooming in makes the ground cross the screen faster, as from a lower orbit. |
| Zoom (km a point) | 1.9 | Points of screen per texel of data, 0.9 to 10. The readout gives the ground one point covers: 1.895 km divided by the zoom (1.00 km at 1.9). Below 0.9 a texel would be smaller than a pixel and the contours would alias. |
| Ground moves | Down | Down, up, left or right. Turning the direction turns the whole map; it is never mirrored. Down is flying east with north on the left; up, flying west with north on the left; left, flying east on a north-up map; right, flying west on a north-up map. |
| Brightness | 100% | Multiplies the strength of every line: contours, the even tone where they crowd, and the grid. |
| Photo mix | Contours | Where the view rests when the timed crossfade is off: Contours (the contour map alone), then "N% both" (the contours lying over NASA photo imagery, as the Apollo-era sheets were printed), up to Photo (the photo alone). |
| Timed crossfade | On | Cross from the contours to the photo and back, on a clock: hold the contours, fade to the photo, hold the photo, fade back, round and round. Off holds the view at Photo mix. |
| Crossfade hold | 40 s | How long each view holds, 2 to 120 seconds. |
| Crossfade fade | 10 s | How long each fade takes, 1 to 40 seconds. At the defaults a full cycle (contours, photo, back) takes 100 seconds. |
| Lander flyovers | On | Now and then a lunar lander flies over, below you: fully rendered while the photographs show, a blueprint drawing while the contours show, fading between the two with the map. Over the photographs it turns, tilts and drifts, its attitude thrusters firing in short pulses, and on every flyover it drops to a lower orbit as a real spacecraft does: turned engine-first, a retrograde main-engine burn (up the screen), a deep sink toward the surface (to as little as a third of its size), a second retrograde burn to settle into the lower orbit, then upright again. |
| Lander every | 3 min | How often it comes, from the start of one flyover to the start of the next, 1 to 20 minutes. Each flyover takes about 50 seconds; with the timed crossfade on, each is timed to cross over the photographs, so the first comes about 45 seconds in. |

What is drawn: contour lines of the real lunar surface, every fifth one (an
index contour) wider and about twice as bright; where lines would be closer
than about 3 pixels they fade into a faint even tone instead of aliasing; a
faint lift for higher ground; and a latitude/longitude grid that moves with
the ground, a hairline every 5 degrees with a tick every degree. Everything
is the same ice blue, RGB (0.55, 0.80, 0.92), added at low strength over
`#12161C`. No labels, no reticle, no other colour. It is modelled on NASA's
Apollo-era Lunar Topographic Orthophotomaps, and recreates a background first
built in another project (OrbitalRust's `spikes/fxlab`).

- **The lander.** John's own lander model (made with Meshy) flies over as a
  foreground object about a quarter of the screen tall, crossing against
  the way the ground moves (overtaking us, below us). It has two looks, and
  fades between them on the map's own clock:
  - **In colour, with the photographs: a live 3D model.** The graphics card
    draws a simplified copy (80,000 triangles, a 1024-pixel texture,
    `assets/lunar/lander_mesh.bin`, 7.7 MB) every frame, lit by the same low
    Sun as the Blender render, into a picture of its own with a depth
    buffer, then shrinks it through mipmaps to its size on screen. Being
    real 3D it can move freely: each flyover makes its own run of moves
    (turns of 10 to 30 degrees, tilts of a few degrees, sideways drifts and
    surges ahead, and descents, at least one each flyover: the side jets
    turn it so its main engine points to the top of the screen (against
    the ground's apparent motion), lying flat in the picture so the bell
    and its exhaust are seen, the
    main engine burns retrograde to drop its orbit (it visibly stops
    crossing), it sinks up to 200% of its starting distance, which shrinks
    it to as little as a third, burns retrograde again at the low point to
    settle into the lower orbit (both burns of a Hohmann transfer point
    the engine along the motion, up the screen when the ground moves
    down), and pitches back upright), each accelerating, coasting and braking like a real
    thruster burn, and levels out again before it leaves.
  - **Thrusters (no sound).** Four quads of four nozzles sit on the corner
    columns between the tanks, high up for leverage, as on Apollo's lander.
    They fire in short pulses only to start and stop a move, chosen as a
    real jet selector would (pairs whose pushes cancel to turn; all four
    pods pushing alike to drift, with the up and down nozzles cancelling
    the tip a push high on the lander gives), plus the odd single pulse of
    an autopilot holding attitude.
  - **Exhaust as it really looks in vacuum.** No flames: a rocket's
    exhaust gives off almost no light in space (no soot, and it expands
    and cools at once; the Apollo descent films show dust, not fire). What
    shows is exhaust where the Sun catches it. A side jet makes a brief
    flash as it lights and a small white cloud, bigger as it shuts off,
    that drifts away and fades within half a second. The main engine makes
    a soft lobe of sunlit exhaust, its density falling as one over the
    square of the distance and as the cube of the cosine of the angle off
    the engine's axis (the standard vacuum plume model), lingering a
    moment after it stops: four plumes, one from each of its four engine
    bells, which glow dull red to orange as they heat, cooling
    after (`lander::exhaust` keeps the last half second of firing and the
    last few seconds of heat).
  - **Timed to the photographs.** With the timed crossfade on, each flyover
    is centred on the photographs' hold (at the defaults the first starts
    45 seconds in), so the moves and plumes are seen.
  - **As a blueprint, with the contours: a still drawing,** rendered in
    Blender (the mesh simplified, then only its silhouette, borders and
    sharp creases drawn), its body darkening the map like ink on a chart.
    It does not turn.
  - **They always line up when both are seen.** The live model uses the
    exact camera the drawing was rendered with (written into the model file
    by the script), and it only turns while the photographs alone are
    showing: during a fade it holds the drawing's attitude, within a degree,
    so the two coincide instead of doubling. Drifts move both together.
  - `scripts/render-lander.py` makes all three files from the 353 MB model,
    which stays outside the repository: the still drawing, a still
    coloured picture (used in the preview pane and if the graphics card
    fails, where the processor draws everything and the lander does not
    turn), and the live model.
  - How it got here: pre-rendered frames came first. A full turn in 16 steps
    of 22.5 degrees drew a double image when blended and looked like a
    cheap sprite when stepped; a small sweep in fine steps was smooth but
    still a set of pictures. A live model has neither problem.
- **Photo imagery under the contours.** NASA's Lunar Reconnaissance Orbiter
  Wide Angle Camera mosaic, cut to the same grid as the heights texel for
  texel, so the same crater sits in the same contour rings at any zoom,
  speed or direction. It is tinted the same ice blue, not shown in its own
  grey. Through the first half of a fade the photo comes up under the
  contours; through the second the contours go, leaving the photo alone.
  The grid stays throughout. The mix, the crossfade and its timing are the
  reference's own (`cycle_mix`, hold 40 s and fade 10 s); the one change is
  that the crossfade is on by default, where the reference starts with it
  off. Every monitor fades in step.

- **The contour interval follows the zoom:** 500 m below 1.3, 250 m up to
  3.4, and 100 m from there (the interval of the real Apollo-era sheets).
- **Smooth contours.** Each pixel's height is a bicubic B-spline over the
  sixteen data samples round it. A plain four-sample blend makes contours
  kink and step along the edges of the samples. Lines stay about 1.5 pixels
  wide at any slope.
- **Never an edge.** The data covers 70 S to 70 N, all the way round. Along
  the track it wraps; across it, each monitor raises its own zoom if the
  setting would show the strip's edge. On John's monitors only one case is
  raised: ground moving up or down on the 4096-point-wide 5120x1440 screen
  needs at least 1.83, just under the default. (The 1080x1920 portrait
  monitor, moving left or right, needs 0.86, under the 0.9 floor.)
- **Stretch away from the equator.** The data is an equal-angle grid, so
  the map stretches east-west with latitude: 2x at 60 degrees, 2.9x at 70.
  With the ground moving up or down that is at the screen's left and right
  edges. Known and accepted.
- **Each monitor its own ground.** Every launch, and every monitor, starts
  at a random longitude.
- **Sizes are in points,** so the map is the same size on monitors with
  different display scaling. The host tells each saver its monitor's
  scaling (`Saver::screen_scale`).
- **Drawn by the graphics card.** One Direct3D 11 pass draws every pixel
  (`src/savers/lunar/shaders.hlsl`). The same rules are in Rust (`shade` in
  `src/savers/lunar.rs`) for the preview pane, the tests, the data-missing
  screen, and as the fallback if the graphics card fails. That fallback
  takes about 45 to 50 ms a frame at 5120x1440 on all processor cores, which
  is slower than the host's frame rate. If the card fails, the reason is
  noted in `C:\ProgramData\RetroSaver\lunar-gpu.log`. As a window opens, the
  host asks for one frame on the processor before the card takes over;
  Lunar Orbit answers it with the plain ground rather than spend 45 ms on a
  frame replaced 40 ms later.
- **Measured in the real screensaver** (full screen on all four monitors,
  8 Dec 2026, this PC's RTX 4070 SUPER; the card's own timestamps around the
  draw, 50 frames a monitor, in `docs/timing/fullscreen/`):

  | Monitor | Card's drawing time, median / 95% | Frame to frame, median |
  |---|---|---|
  | 5120x1440 | 0.16 / 0.52 ms | 47.0 ms |
  | 1080x1920 | 0.06 / 0.46 ms | 47.0 ms |
  | 1280x400 | 0.01 / 0.32 ms | 46.7 ms |
  | 1024x600 | 0.02 / 0.03 ms | 47.0 ms |

  The processor spends about 0.1 ms handing each frame over. The worst
  single frames in that run (up to 36 ms of card time and a 335 ms gap)
  came while the test was taking full-screen screenshots of all four
  monitors, which it does twice during the run; not separated out.
  **The frame rate is about 21 a second, not the 25 the host asks for:**
  the host asks Windows for a tick every 40 ms, and Windows timers run in
  steps of 15.6 ms, so it gets one every three steps, 46.9 ms. This is in
  the shared host, so every saver here runs at that rate. Lunar Orbit moves
  by elapsed time, so the ground's speed is right either way.

  To measure again, set `RETROSAVER_LUNAR_TIMING` to a folder before
  starting the saver: each window writes `lunar-timing-<w>x<h>.txt` there,
  rewritten every 50 frames. `scripts/test-lunar.ps1` does this for its
  window and full-screen runs. In normal use nothing is measured.

**The data files.** The heights are `lola_strip_2240x5760_i16.bin`
(25.8 MB, 2240 x 5760 16-bit heights), the photo
`wac_strip_2240x5760_u8.bin` (12.9 MB, the same grid at one byte a texel),
and the lander: `lander_frames.bin` (1.3 MB) and `lander_mesh.bin` (7.7 MB). They are far too big to
compile into the program, so they ship the way the other savers' audio
does: the build puts them beside the `.scr` in `dist\`, and the installer
puts them in `C:\ProgramData\RetroSaver`. The saver looks in those two
places. The installed size is the `.scr` (under 0.5 MB) plus 48 MB of
data. The photo is only read if the settings ever show it, the lander only
if it flies. If a data file is missing the saver still runs and says so,
in a note that drifts slowly about the screen so it never burns in:

- no heights: the grid passes by on its own, with the note;
- no photo (when the settings would show it): the contours alone, with the
  note;
- no lander frames: simply no lander (it is a garnish, not the picture).

**Credit.** Elevation data: NASA Lunar Reconnaissance Orbiter, Lunar Orbiter
Laser Altimeter (LOLA), gridded data record LDEM_16, NASA / GSFC / LOLA
Science Team, from the PDS Geosciences Node at Washington University in St.
Louis. Photo imagery: NASA Lunar Reconnaissance Orbiter Camera (LROC) Wide
Angle Camera global mosaic, NASA / GSFC / Arizona State University. Both
public data. `assets/lunar/SOURCES.md` gives the source URLs and each copy's
checksum. `scripts/make-lunar-strip.py` rebuilds both files from NASA's
originals and documents the layout.

`examples/lunar_check.rs` draws the same frame on the processor and on the
graphics card, compares them, and times both; give it a time into the
crossfade to check the photo too (at the photo end the two agree to within
one step in 255). `scripts/test-lunar.ps1` runs the preview, a window, a
fast crossfade and the settings dialog, with all the data, without the
photo, and with nothing; add `-FullScreen` for full screen on every monitor.

### Retro PC Christmas

| Setting | Default | Meaning |
|---|---|---|
| Scene length | 45 s | How long each scene stays up. The opening and closing cards stay a little over half as long. |
| Snow | 100% | How much snow falls in the scenes that have it. None stops it. |
| Shuffle scenes | Off | A different order each time the screensaver starts; the opening card stays first and the closing card last. |
| Music | Off | Plays a carol with each scene that has one, in three square-wave voices. Such a scene then lasts as long as its carol. |
| Volume | 40% | How loud the music is. |

Seven scenes: a "Season's Greetings" card printed a letter at a time while
snow piles up, a Victorian street at night, a cathedral's stained-glass
window, a Christmas tree with blinking lights, a snowman, a fireplace with
stockings, and an "and a Happy New Year" card inside a chasing string of
lights. One gives way to the next by dissolving, growing from the middle, or
opening like a blind.

The picture is always 200 cells tall, as the originals were, and each cell
is a whole number of screen pixels (5 at 1080p, 7 at 1440p, 10 at 4K), so
the dithering stays crisp. On a 4:3 or 16:10 screen that makes it 320 cells
wide, the size of the originals. A wider screen has room for more columns
(384 on a 16:9 monitor, about 730 on a 32:9 one), and every scene draws a
wider picture to fill them, with its subject still in the middle 320. The
street carries on both ways with more shops and houses; the snowman's field
gains a frozen pond, more of the fence and a chapel on the hill; the two
rooms show more wall and furniture (a grandfather clock, a bookcase and an
armchair by the fire; a rocking horse, a door and a piano by the tree), each
with a second window; the cathedral's aisle carries on as pairs of small
windows between pillars; and the two cards run their sky, snow and string of
lights out to the edges.

A monitor turned on its side gets a picture composed for that shape, filling
it at the same crisp cell size: 1080 by 1920 pixels is 216 cells across and
384 down. Each scene keeps its subject as drawn and carries on upwards and
downwards in place of sideways. The street and the snowman stand under a
tall night sky, darker towards the top (the snowman's moon rides high in
it), and the street has the near kerb and a line of iron railings along the
bottom. The fireplace's wall rises past a painting to a garlanded cornice;
the tree's room has its paper chains up at the ceiling and the train and the
blocks set out on the nearer floorboards; the cathedral's wall rises to a
round window high above the great one, and its tiled floor comes on towards
us. The two cards put their words in the middle of the tall screen. Things that move are redrawn a few times a second, not smoothly,
which is how those machines moved them.

With several monitors, each starts the show at a different scene and they
move on together, so no two show the same picture at once (up to five
monitors). With Shuffle on they all use the same shuffled order.

**Music.** With Music on, a scene that has a carol plays it and lasts as
long as the carol does (once through, or as many times as comes nearest the
Scene length), and can move on the notes of the tune, as the 1982 Commodore
demo stepped its animations on every note (so far the tree does: its lights
blink on the notes). With several monitors the music goes with the picture
on the main one.

| Scene | Carol | Once through |
|---|---|---|
| Opening card | We Wish You a Merry Christmas | 36 s |
| Street | God Rest Ye Merry, Gentlemen | 29 s |
| Cathedral window | Hark! The Herald Angels Sing | 80 s |
| Tree | O Christmas Tree | 45 s |
| Snowman | Jingle Bells | 32 s |
| Fireplace | Silent Night | 36 s |
| Closing card | Deck the Halls | 32 s |

Most of the source files run to several verses; one verse (and its refrain)
is used, and an introduction is left off where there is one. The cuts, and
which part of each file carries the tune, are listed at the top of
`scripts/make-xmas-carols.py`.

The sound is made by the program, not played from a recording. The carols
are public-domain tunes whose MIDI files were fetched by
`scripts/fetch-xmas-carols.py` into `assets/xmas/carols/source/`
(`assets/xmas/SOURCES.md` gives each one's source and licence).
`scripts/make-xmas-carols.py` reduces a carol to three lines, each sounding
one note at a time (melody, middle, bass), and writes them as a table of
notes in `src/savers/xmas/carols.rs`, which is compiled in: nothing is
installed beside the `.scr`. `src/savers/xmas/synth.rs` turns the notes into
three square waves, the sound of a PCjr or Tandy 1000, and hands the host a
WAV file in memory to play.

To hear a carol without running the screensaver:

```powershell
cargo run --example xmas_carol -- tree docs\screenshots\xmas\o-christmas-tree.wav
```

To look at one scene without running the screensaver:

```powershell
cargo run --example xmas_scene -- fireplace 12 docs\screenshots\xmas\fireplace.png 3
```

A seventh argument is the width of the screen in cells, to see a scene as a
wide monitor shows it. This is scale 2, one frame, seed 1, 732 cells (a
32:9 screen):

```powershell
cargo run --example xmas_scene -- street 12 docs\screenshots\xmas\street-wide-732.png 2 1 1 732
```

An eighth is its height in cells. This is the street as a 1080 by 1920
monitor on its side shows it:

```powershell
cargo run --example xmas_scene -- street 12 docs\screenshots\xmas\street-portrait.png 2 1 1 216 384
```

## How they behave as screensavers
A `.scr` is an ordinary `.exe` that Windows runs with one of three switches:

| Switch | What it does |
|---|---|
| `/s` | Full screen on every monitor, each with its own scene. Ends on any key, click, or mouse movement. |
| `/p <hwnd>` | Draws a miniature inside the preview pane of Screen Saver Settings. |
| `/c` | Shows the settings dialog. Also what a double-click does. |

Two more exist for development only: `/w` runs in an ordinary window, and
`/wf` does the same with the scene already established. In that window the
title bar reports whether sound is playing, off, or why it failed.

## Where the rules and art come from

**Skyline.** No documentation of the original module's behaviour or settings
could be found. The rules follow what a 2010 Windows recreation
([evangreen/starryn](https://github.com/evangreen/starryn)) does: buildings
made of 8x8 tiles in several window styles, heights skewed short, buildings
overlapping in depth, lights and stars arriving steadily while black "rain"
erases them, a red flasher on the tallest roof, and occasional shooting
stars. Only the rules were taken; the code, the window patterns and every
number here are our own, and several defaults differ deliberately (slower
pace, smaller rain, resolution-independent rates).

**Storm.** No documentation of the original was found here either. A CSS
recreation ([bryanbraun/after-dark-css](https://github.com/bryanbraun/after-dark-css))
builds it as three layers of slanted rain at different speeds with a
periodic whole-screen flash. This version keeps that idea - rain in depth,
and lightning, on black - and replaces the mechanism: individual drops
rather than repeating sheets, wind that changes, lightning generated fresh
each time, and no strobing. All code is our own.

**Gotham Skyline.** Not a recreation of any classic module: a new one, a fan homage to
the city backgrounds of *Batman: The Animated Series* (1992), which were
painted on black paper. Every building, bridge and cloud is generated; no
artwork, characters or names from the show are included.

**Flying Orions.** The format - objects flying diagonally down-left while
flapping - is the classic one; nothing else is. The sprite is this
project's own, rendered from a 3D model generated by AI from a text
prompt; the design is inspired by NASA's Orion spacecraft:
`assets/orion/Orion-fold-sprite-sheet.png`, 16 frames of 128x128 pixel art
running from solar arrays folded to deployed, plus
`assets/orion/rcs-frames/`, a 40-frame animation of a folded Orion
sidestepping on its thrusters. `scripts/pack-sprites.py` converts them to
`assets/orion/frames.bin`, which is compiled into the `.scr`; re-run it if
the artwork changes.

The thruster animation is not used whole. It was rendered about 22% larger
than the fold animation and has its sideways movement baked into each frame,
so the script lifts out just the thruster plumes, shrinks them to match, and
draws them onto the folded-arrays frame. That gives four thruster frames
(two directions, two flicker frames each); the screensaver does the moving.

The thruster sound is `assets/orion/rcs-thruster.mp3`, a 100 ms clip that
ships beside the `.scr` like Skyline's audio. It is made from nothing but
shaped random noise by `scripts/make-thruster-sound.py`, so it is entirely
this project's own.

**Retro PC Christmas.** Not a recreation of any one program: a new show in
the manner of the Christmas demos and electronic Christmas cards of the
1980s. The structure (a greeting card, a run of scenes, a closing card,
round again, with a different showy change into each scene) is that of
Commodore's 1982 dealer demo for the Commodore 64 and of the cards PC game
companies sent to shops a few years later. The look is the PC one of about
1988: a 320 by 200 picture in the 16 EGA colours, shaded by dithering, under
a white title bar. Only those ideas were taken. Every picture is drawn for
this screensaver by its own code (`src/savers/xmas/`), with no picture files
and nothing copied from those programs.

## Layout
```
src/
  lib.rs            the Saver trait and Spec that join host and savers
  app.rs            picks the mode from the command line
  host.rs           windows, timing, drawing, exit-on-input
  config.rs         the settings dialog, generated from a saver's options
  settings.rs       the options table type and registry storage
  sound.rs          optional background track and one-shot effects (Windows MCI)
  i18n.rs           translations: which language, and the words in it
  rng.rs            a tiny random number generator
  savers/
    skyline.rs      the skyline - no Windows code, unit-tested
    orions.rs       the flying Orions - no Windows code, unit-tested
    storm.rs        rain and lightning - no Windows code, unit-tested
    gotham.rs       the 3D art-deco city - no Windows code, unit-tested
    lunar.rs        the Moon's relief passing under an orbit - unit-tested
    lunar/          its graphics-card half: gpu.rs, shaders.hlsl
  bin/
    skyline.rs      three lines: run the skyline Spec
    orions.rs       three lines: run the orions Spec
    storm.rs        three lines: run the storm Spec
    gotham.rs       three lines: run the gotham Spec
    lunar.rs        three lines: run the lunar Spec
examples/
  snapshot.rs       render any saver to image files with no window
  cities.rs         render many finished Gotham cities to one sheet
  sheet.rs          contact sheet of every Gotham building type and landmark
build.rs            embeds the manifest (DPI awareness, modern controls)
assets/orion/       fold sheet, thruster frames, thruster sound, packed frames
assets/skyline/     the city ambience recording
assets/storm/       storm recording, its cue sheet, and SOURCES.md
assets/lunar/       the NASA elevation and photo strips, and SOURCES.md
lang/               the translations, one text file per language (en.txt is the source)
scripts/
  savers.ps1        the list of screensavers, used by the scripts below
  build.ps1         build and produce dist\*.scr
  install.ps1       install for the current user
  capture.ps1       launch a mode and screenshot its window
  test-modes.ps1    exercise /p and /s and screenshot them
  pack-sprites.py   Orion artwork -> frames.bin
  make-storm-cues.py  storm recording -> storm.mp3 + cues.txt
  record.ps1        record a few seconds of a screensaver as MP4
  test-sync.ps1     check Storm's lightning lands on its thunder
  test-lunar.ps1    run Lunar Orbit in every mode, with and without its data
  test-languages.ps1  Lunar Orbit's dialog, Help page and notes in every language
  make-lunar-strip.py  NASA's originals -> the elevation and photo strips
docs/images/        the pictures the README shows
docs/screenshots/   output of capture.ps1 and the test scripts (ignored by git)
installer/          the Windows installer (RetroSaver.iss; built by scripts/make-installer.ps1)
static/             the earlier browser prototype of the skyline (see below)
```

## Adding a screensaver

1. Write `src/savers/<name>.rs`: a type implementing `Saver`, an options
   table, and a `pub static SPEC`. Add it to `src/savers/mod.rs`.
2. Add `src/bin/<name>.rs` (copy one of the existing three-liners) and a
   `[[bin]]` entry in `Cargo.toml`.
3. Add one row to `scripts/savers.ps1`.

The host, the settings dialog, registry storage and all three Windows modes
come for free.

## Testing

```powershell
cargo test
```

covers every saver's rules, settings limits and command-line parsing.

```powershell
cargo run --release --example snapshot -- storm 1280 540 300 target/snap/storm 2=300
```

renders a saver with no window at all and writes the last frame, the
brightest frame and the frame with the most near-white cells as BMP files.
It is how to look at a saver without blacking out the monitors, and the only
practical way to catch a lightning bolt. Trailing `index=value` pairs
override settings by their position in the saver's options table.

```powershell
cargo run --release --example cities -- target/snap/cities.bmp
```

renders eight finished Gotham cities side by side, each from a different
seed and without waiting for any of them to build, and prints how much of
the sky each covers and how high its skyline reaches across the width. One
city can be lucky; a sheet of them shows what the rules always do.

```powershell
cargo run --release --example sheet -- target/snap/sheet.bmp 400 300
```

writes a contact sheet of every kind of building Gotham Skyline can make,
each alone in its own labelled tile: the ordinary towers by the crown they
wear, the bridges and pier, and the ten landmarks. Each is brought as close as will
fit its tile, so they are not to scale with one another.

```powershell
cargo run --release --example bench -- 5120 1440
```

times how long one frame of Gotham Skyline takes to draw at a given size,
on the processor and on the graphics card, with no window (a frame has to
fit well inside 33 milliseconds).

```powershell
cargo run --release --example gpu_check -- target/snap/gpu 1920 1080
```

draws the same instant of the same city on the processor and on the
graphics card (into a hidden picture), reports how many cells differ and
by how much, and writes both pictures and their difference.

```powershell
cargo run --release --example window_check -- 1920 1080
```

presents frames to a window that is never shown, through the same route
the real screensaver uses, to check that route without touching the
screen.

```powershell
powershell -File scripts\test-modes.ps1 -Saver orions
```

runs the real preview and full-screen modes and checks that the preview
exits with its host and that full screen exits on a key press. Note that it
blacks out every monitor for about three seconds.

## The browser prototype

`static/` holds the first version of the skyline, a browser canvas page with
its own setup page. It is not a screensaver and its rules and defaults differ
from the native one. To run it:

```powershell
python -m http.server 8377 --directory static
```

then open http://localhost:8377/
