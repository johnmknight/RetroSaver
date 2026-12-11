# Retro PC Christmas: research spike

Written 2026-12-10, before anything was built. It is the record of a web
research spike for a
new RetroSaver screensaver, "Retro PC Christmas": a multi-scene Christmas
show in retro graphics style, like the old Commodore Christmas demos.

John's brief (his words, 2026-12-10): a multi-scene show with different
scenes, like the old Commodore Christmas demos. Scenes: a Victorian Christmas
street at night, a cathedral stained-glass window at night, a Christmas tree
with blinking lights at night, and probably a snowman or similar. "The key
thing: it must be in retro graphics style."

## John's choices after reading this (2026-12-10)

- **Look and feel: Sierra.** (His words: "We're for the sierra look and
  feel".) Claude's reading, to be confirmed on the mock-up: the 1988 card's
  look, 320 x 200 in the 16 EGA colours with checkerboard dithering, dark
  outlines and a white title bar. Reference frames looked at:
  https://i.ytimg.com/vi/tleEygmmikI/hq1.jpg (fireplace),
  https://i.ytimg.com/vi/tleEygmmikI/hq2.jpg (shepherds).
- **Scenes:** his four (Victorian street at night, cathedral stained-glass
  window at night, Christmas tree with blinking lights at night, snowman),
  plus a title card (option 5), a fireplace with stockings (option 8) and a
  closing "Merry Christmas" card (option 10).
- **Decided since:** music (one carol to a scene, from the public-domain
  files in section 3: see `assets/xmas/SOURCES.md` and the README).

## How to read this

Three researchers worked in parallel from the web. Each fact is marked:

- **VERIFIED**: read on a page that was fetched during the spike.
- **DERIVED**: read out of the source code and extracted data of a
  third-party open-source port of the 1982 demo (reliable, one step removed).
- **SNIPPET**: seen only in a search-result summary; the page was blocked.
- **RECALLED**: from memory, not confirmed in this spike.

Limits that apply to all of it:

- Nobody watched any video. Scene content comes from text and from the
  port's code. Per-scene durations are not known.
- Licence statements were read on web pages only. No MIDI file was opened.
- This is not legal advice.

---

## 1. The catalogue: "Seasons Greetings from Commodore" (C64, 1982)

The classic. Also called the Commodore 64 Christmas Demo and the Christmas
Album.

### Facts about the disk

- Mailed by Commodore to dealers in mid-November 1982 to run in shop windows
  over the holidays; machine language using all 64K; quotes the C64 at $595.
  VERIFIED, Commodore's press release:
  https://archive.org/details/commodore-christmas-demo-press-release
- CSDb dates it 1983 and the port says "(c) 1983 Commodore"; the press
  release and most sources say 1982. The 1983 date is unexplained.
  https://csdb.dk/release/?id=52412
- Later shipped on the SX-64 test/demo disk. VERIFIED:
  https://c64.ch/productions/9277/Seasons_Greetings
- Credits, from REM lines in one disk version: music Wayne Eastwood,
  screens and sprites H. Rex Boucher, design and programming Stephen Murri.
  VERIFIED: https://csdb.dk/release/?id=52412 . A video description adds
  "Christmas trees in snow by Trip Denton of Philadelphia":
  https://www.youtube.com/watch?v=TYJl1EzBs_4
- Whole loop: about 4.5 minutes. Captures run 246 to 294 seconds:
  https://www.youtube.com/watch?v=8Nfgdr4fOS8 ,
  https://www.youtube.com/watch?v=UNNbpdduoVI
- Art: character graphics (PETSCII) plus sprites, no bitmap mode. Border and
  background are black for the whole program. VERIFIED.
- Music: BASIC plays one note at a time on the SID (three voices, no filter
  in the carols), and after every note calls a machine-code hook that
  advances the scene's animation. **So every animation is stepped on the
  beat of the music.** VERIFIED / DERIVED:
  https://github.com/TroZ/C64ChristmasWeb
- Rights: the original is Commodore's. Today's rights holder was not found.
  Treat pictures, sprites and arrangements as in copyright. The port's MIT
  licence explicitly excludes the original content.

### Screen by screen

Order is VERIFIED from two places (the port's README and the original BASIC
driver's REM labels). Per-scene detail is DERIVED from the port's code and
picture data unless marked. Colour counts are non-blank character cells.

| # | Carol | Picture | Palette (on black) | Animation | Way in |
|---|---|---|---|---|---|
| 0 | None: wind (filtered SID noise) | Black screen, snow falls, the Commodore logo rises out of a growing snowdrift, then "SEASONS GREETINGS" / "FROM COMMODORE" | White snow; logo sprites blue, red, white | About 8 s of wind on black; flakes fall, pile up, thicken to a storm, blow sideways; logo rises a pixel at a time; text prints letter by letter | Start |
| 1 | Good Christian Men Rejoice | Snowy village: a row of houses across the middle, snow on the roofs, snow ground, night sky | White dominant, then red, brown, yellow lit windows, dark grey | Falling snow only | Picture grows outward from the centre |
| 2 | Jingle Bells | One large centred tree in triangular tiers, star on top, brown trunk | Green, with single ornament cells in purple, orange, white, red, cyan, light blue | Seven double-size light sprites over the tree; six flip between two frames, blinking in time with the notes | Grow from centre |
| 3 | Silent Night (slowest tempo) | A tall red candle in a bed of holly with berries | Red, green, a little white: the most limited palette | Flame is two overlaid sprites (orange, yellow) flickering through 13 frames | A storm of random red and green blocks, then the picture dissolves in cell by cell |
| 4 | Rudolph the Red-Nosed Reindeer (fastest) | Night city skyline of office blocks, snow caps, empty sky above | Dark grey, grey, light grey, yellow windows, white caps | Snow; a small sleigh and reindeer fly left to right, sinking; it returns as a double-size sleigh right to left, rising (near and far); reindeer legs animate | Grow from centre |
| 5 | Angels We Have Heard on High | **Stained glass**: a three-arched gothic window filling the screen, tall centre lancet with a figure in white under a yellow radiance, stone tracery and sill | The richest: grey stone, blue leading, purple, light blue, white, red, yellow, cyan | **None.** A still. (VERIFIED: https://www.c64brain.com/commodore-64-christmas-demo/ ) | Random dissolve |
| 6 | Frosty the Snowman | Snowfield with snow-laden pines, a snowman and two children in front | White, green, orange; figures yellow, red, brown, white | Snowman and two children dance (4 frames each, own rates) while snow falls (VERIFIED, press release) | Grow from centre |
| 7 | A Bach piece (which one: not found) | Text: "THE COMMODORE 64", feature bullets, "THE PERFECT HOLIDAY GIFT", "ONLY $595" | White on black | One line every 11 notes; the price flashes on every note | Out: a spiral wipe from the edges inward, pause, loop |

**What this means for the brief.** Three of John's four scenes are in the
1982 demo: the stained-glass window (scene 5), the tree with blinking lights
(scene 2) and the snowman (scene 6). The Victorian street has no direct
ancestor; its nearest relatives are the snowy village (scene 1) and the city
skyline with the sleigh (scene 4).

Rudolph (1949) and Frosty (1950) are still in copyright as songs and must
not be used.

### Other Commodore Christmas disks

| Disk | Who, when | What is known |
|---|---|---|
| A Christmas Album | Underground SID Network (Kermit Woodall), 1986 | About 15 minutes, PETSCII. Parts in order: candle intro, dancing skeletons, cat in the window, dancing Santa and his wife, the Christmas tree, church, Santa in the smoke stack, the fireplace, credits. Music with Compute!'s Sidplayer. Which carol goes with which part: not found. VERIFIED: https://www.youtube.com/watch?v=-wbUcUK9AcQ , https://csdb.dk/release/?id=166249 |
| Jingle Disk | Thoughtware, 1985 (C64 and Apple II; DOS 1986) | A commercial animated story with elves, gremlins and Santa set to holiday standards, with a printable card. Scene order not found. VERIFIED: https://www.vintagecomputing.com/index.php/archives/1177 , https://winworldpc.com/product/jingle-disk |
| A Twisted Christmas | Underground SID Network, 1987 to 1989 (sources disagree) | Comic: a choir of angels in sunglasses, gremlins dancing round a tree, moonwalking elves, dancing cooked turkeys. VERIFIED: https://old.rhizome.org/editorial/2012/dec/18/prosthetic-knowledge-picks-commodore-christmas-dem |
| The Ghost of X-mas | Triangle (Jesper Juul), 1989 | Winter scene; flakes fall individually, pile up, and are pushed together by gusts. The best documented period snow. VERIFIED: https://www.jesperjuul.net/ludologist/2025/12/18/1989-c64-xmas/ |

Not found: any official Commodore 128 or Amiga Christmas dealer demo.
Commodore reused the 1982 disk instead (SX-64 disk; a Norwegian version in
a shop in 1984, per a CSDb comment). Absence of evidence only.

Modern homages, as prior art and not as sources:

- TroZ/C64ChristmasWeb, a browser port. Its "enhanced" mode adds blinking
  village windows, three tree-light patterns, dripping candle wax, a
  twinkling star, and four new scenes (sledding, a menorah, a snowball fight,
  a yule log). https://github.com/TroZ/C64ChristmasWeb
- A Comm-Adore Christmas: 15 scenes, a carol each, fades between, about 27
  minutes a loop. https://comm-adore.com/christmas
- 8-Bit Boyz ship a Windows screensaver that is a video capture of the 1982
  demo. https://8bitboyz.com/2021/12/11/download-commodore-christmas-demo-screensaver/
  (So a video of the original exists as a screensaver; an original show in
  the style does not, as far as this spike found.)

---

## 2. The wider era: PC, Amiga and the rest

### The ones that matter most

| Program | Who, when, platform | Graphics | What it shows | Sound |
|---|---|---|---|---|
| A Computer Christmas | Sierra On-Line, 1986, DOS / Tandy / PCjr | AGI engine, 16 colours, 160x200 double-wide pixels (resolution RECALLED) | A shop-window loop of about six minutes (SNIPPET): seven motifs including a yule log, stockings by a fireplace, Santa, nativity shepherds, a reindeer in snow watching the moonrise; a two-line greeting scrolls on the opening screen; game adverts between scenes | PC speaker; Tandy 3-voice |
| Sierra Christmas Card 1988 | Sierra, 1988, DOS | SCI0, 16-colour EGA with dithering | Mostly the 1986 scenes redrawn | AdLib, MT-32 |
| Sierra Christmas Card 1992 | Sierra, 1992, DOS | 256-colour VGA | Reindeer, warm log cabins, snow-capped forests. The best period reference for painted VGA winter scenery | MT-32, General MIDI |
| IBM Chaplin Christmas Card | IBM, 1985, PC DOS | Not stated | The Little Tramp opens presents and ice skates; dealers could add their own text | PC speaker |
| Electronic Christmas Card | John Allen Jr., Big Blue Disk 29, about 1989/90, DOS | Not stated | A card maker: five scenes (SNOW, ANGEL, MANGER, TREE, HOLLY), pick one carol per picture, type a message per picture | PC speaker |
| xmas93 | Robert Sundling, 1993, DOS | VGA mode 13h, 320x200, 256 colours | Sleigh crosses a night sky, title, Santa plants a tree which grows. Source published | None mentioned |
| Deluxe Paint I Christmas pictures | Electronic Arts, 1985, Amiga | 32 colours, colour cycling | **Falling snow, a blinking Christmas tree and a roaring fire, all done by palette cycling.** The origin of the technique | None |
| Christmas for Windows | Sygenex, 1992 onward, Windows 3.1 | VGA | Games, icons, wallpapers, "Continuous Carols", and a "Winter Scene" screen saver | PC speaker or sound card MIDI |
| Xsnow / WinSnow | Rick Jansen, 1984 to 1995 | Desktop overlay | Snow builds up on windows and the screen bottom; Santa and reindeer cross; gusts of wind | None |

Sources (all VERIFIED unless noted above):

- https://timeextension.com/news/2022/12/random-get-in-the-festive-spirit-with-these-sierra-on-line-christmas-demos
- https://retro365.blog/2022/12/18/bits-from-my-personal-collection-a-merry-sierra-christmas/
- https://archive.org/details/sierra-christmas-card-1986 ,
  https://archive.org/details/sierra-christmas-card-1988 ,
  https://archive.org/details/sierra-christmas-card-1992 (playable in the browser)
- https://archive.org/details/ibm-chaplin-christmas-card-1985
- https://discmaster.textfiles.com/view/8242/bbd50.zip/CARD.TXT
- https://github.com/RobertSundling/xmas93
- https://en.wikipedia.org/wiki/Deluxe_Paint
- https://elisoftware.org/wiki/Christmas_For_Windows_(PC,_3_1/2%22_Disk)_Sygenex_Inc._-_1992_USA,_Canada_Release
- https://sources.debian.org/src/xsnow/1.40-5/README/

### Also catalogued (shorter)

- **DOS:** Sierra "The Seasoned Professional" 1990 (a comic story, least
  useful as a model); 'Twas the Night Before Christmas, Simon and Schuster,
  1987, https://archive.org/details/twas-the-night-before-christmas-animated-musical-christmas-disk-1987 ;
  Greetingware XMASCARD, 1984/86 (text-mode sing-along with FROM / TO /
  MESSAGE); Radio Shack Christmas Card 1987; Xmas Lemmings 1991 to 1994.
- **PC demoscene:** Cascada "Xmas Demo" 1990 and "X-Mas '92", Razor 1911
  "Xmas '92", and many more. Scroller, logo and one tracker tune rather than
  scenes. Useful for palette fades and smooth scrolling text:
  https://demo2.jeskola.net/cascada-xmas-92-analysis.html
- **Amiga:** Gallery of Christmas Images and Sounds, Ken Costello, 1986,
  https://www.youtube.com/watch?v=5Bdnjdb99W0 ; "Comfort and Joy", Amiga
  Computing coverdisk, December 1989; scene productions 1989 to 1992.
- **Apple II:** "Cheer!", Prentice Associates, 1986/87 (source at
  https://github.com/savetz/appleII-christmascard ); Ziggy Christmas Card,
  American Greetings, 1986; FTA XMAS Demo, Apple IIgs, 1990.
- **Atari:** ST Audio Light Christmas demo 1985; ST MIDI carol slideshows
  1987 and 1989; 8-bit "Merry Christmas Demo" 1981.
- **Others:** ZX Spectrum "Computer Christmas Card", Virgin Games, 1985;
  PET "Musical Christmas Tree", CURSOR magazine, 1979; HyperCard "Xmas
  Display" stack; Famicom Disk "Santa Claus no Takarabako", 1987.
- **Footnote:** CHRISTMA EXEC, December 1987, drew a text Christmas tree and
  was a worm, not a demo.

Not found: VIC-20, Commodore 128 or Compute!'s Gazette Christmas programs
that could be confirmed. Absence of evidence only.

### What the era has in common

**Show structure.** A title or greeting card, often with snow and a
scrolling or letter-by-letter message; then a run of self-contained scenes,
**one carol per scene**; a closing card; then an unattended loop of roughly
four and a half to six minutes, because the target was a shop-window machine.
A screensaver is the same job.

**Recurring scenes** (where each is confirmed):

- Falling, piling snow over a still picture: Commodore 1982, Triangle 1989,
  Xsnow, DPaint I.
- Snowy village or houses with lit yellow windows: Commodore 1982.
- Sleigh and reindeer crossing a night sky over rooftops: Commodore 1982,
  xmas93, WinSnow.
- Tree with blinking lights: Commodore 1982, DPaint I, Big Blue Disk, PET
  1979, A Christmas Album.
- A single candle with a flickering flame: Commodore 1982, A Christmas Album.
- Fireplace, stockings, yule log: Sierra 1986, DPaint I, A Christmas Album.
  Not in the Commodore 1982 demo.
- Church, stained glass, nativity, star: Commodore 1982 (window), A
  Christmas Album (church), Sierra 1986 (shepherds), Big Blue Disk.
- Snowman with children: Commodore 1982. Rare elsewhere.
- Cabin, forest, reindeer, moonrise: Sierra 1986 and 1992.
- Showy transitions: grow from centre, random dissolve, a storm of coloured
  blocks, spiral wipe (Commodore 1982); palette fades (VGA era).

**Victorian street at night: no period example was found.** It would be new
to the genre, built from the village and skyline scenes.

**What makes each generation look like itself.** Hardware figures are
RECALLED standard facts, not re-verified in this spike.

| Look | Picture | Colour | Sound |
|---|---|---|---|
| C64, PETSCII | 40x25 character cells, plus up to 8 sprites; black background; a coloured border | Fixed 16 colours: muted brown, two greys, light blue, purple | SID, 3 voices |
| C64 bitmap | 160x200 double-wide pixels, 4 colours per 4x8 cell | The same 16 | SID |
| CGA | 320x200 | 4: black, cyan, magenta, white | PC speaker, one voice |
| Tandy / Sierra AGI | 160x200 double-wide pixels, flat fills | Fixed 16 (RGBI) | 3 square-wave voices |
| EGA | 320x200 | Fixed saturated 16, heavy checkerboard dithering | AdLib FM, MT-32 |
| VGA | 320x200 | 256 from 262,144: gradient skies, glow, painted backdrops, palette fades and cycling | Sound Blaster, MOD, General MIDI |
| Amiga | 320x200 | 32 from 4096; colour cycling; sky gradients | 4 sampled channels |

**Techniques worth taking** (techniques and ideas are free to use; the
pictures are not):

- Palette cycling for lights, fire and glow (DPaint I).
- Snow that falls flake by flake, settles on ledges and is pushed by shared
  gusts (Triangle 1989, Xsnow).
- Animation stepped on each note of the carol (Commodore 1982).
- A near pass and a far pass of the sleigh for depth (Commodore 1982).
- A different showy transition into each scene (Commodore 1982).

---

## 3. Music: open MIDI and scores, with licences

**US public domain cutoff.** Works published in 1930 or earlier are public
domain in the US as of 1 January 2026. VERIFIED:
https://cspd.law.duke.edu/publicdomainday/2026/

Two things must both be true to use a file: the tune is public domain, and
the particular file or arrangement is under a licence that allows
redistribution and change. "Free to download" is not a licence.

### Sources

| Source | Licence | Verdict |
|---|---|---|
| Mutopia Project, https://www.mutopiaproject.org/ (LilyPond, MIDI, PDF) | Per piece: Public Domain, CC BY, or CC BY-SA. VERIFIED: https://www.mutopiaproject.org/legal.html | **Best source.** Use the Public Domain pieces. CC BY needs credit. Avoid CC BY-SA. |
| Wikimedia Commons, https://commons.wikimedia.org/ (MIDI) | Per file. Many carol settings by "Rabanus Flavus (Peter Gerloff)" are CC0, but not all. VERIFIED per file below | **Second best.** Check every file page. |
| Open Hymnal Project, http://openhymnal.org/ (MIDI, ABC) | Most hymns public domain in all parts; exceptions marked per hymn. VERIFIED: http://openhymnal.org/copying.html | Usable; read each hymn's line. |
| CCEL hymnary, https://ccel.org/cceh/index.htm | "free to use in any manner". VERIFIED: https://ccel.org/cceh/cceh_cpr.htm | Usable. Carol list not enumerated. |
| IMSLP, https://imslp.org/ | Per file; scans of old editions | Best for encoding our own notes from public-domain scores. Avoid NC files. |
| CPDL, Hymnary.org, Cyber Hymnal, hymnsandcarolsofchristmas.com, Musopen, The Session, MuseScore.com, OpenGameArt | Could not be read (blocked) or no clear licence for the MIDI | Unclear. Do not use without a person reading the page. |
| craigsapp/bach-370-chorales | CC BY-NC-SA 4.0. VERIFIED | Avoid (NonCommercial). |
| BitMidi, FreeMidi-style sites, Lakh MIDI Dataset, kunstderfuge | No licence, or unknown provenance | Avoid. |

**CC BY-SA in an MIT project:** note data made from a BY-SA file must itself
stay BY-SA and cannot be MIT. Keep it out.

### Per tune: the best open file found

Mutopia pages are `https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=N`.
All licences in this table are VERIFIED unless marked.

| Tune | Composition | Open file | File licence |
|---|---|---|---|
| Silent Night | Gruber 1818 | Mutopia id=1295; https://commons.wikimedia.org/wiki/File:Stille_Nacht,_heilige_Nacht.mid | Public Domain; CC0 |
| O Come All Ye Faithful | Wade c.1743 | Mutopia id=1220 | Public Domain |
| Hark the Herald Angels Sing | Mendelssohn 1840 | Mutopia id=1261 | Public Domain |
| Joy to the World | Mason 1836 | Mutopia id=1223 | Public Domain |
| The First Noel | Traditional | Mutopia id=1243 | Public Domain |
| O Holy Night | Adam 1847 | Mutopia id=640 | Public Domain |
| God Rest Ye Merry Gentlemen | Traditional | http://openhymnal.org/Lyrics/God_Rest_Ye_Merry_Gentlemen-God_Rest_Ye_Merry_Gentlemen.html | Public domain |
| Deck the Halls | Welsh traditional | https://commons.wikimedia.org/wiki/File:Deck_the_Halls.mid | CC0 |
| Good King Wenceslas | 1582 tune | Mutopia id=905 | Public Domain |
| O Christmas Tree | German traditional | https://commons.wikimedia.org/wiki/File:O_Tannenbaum.mid | CC0 |
| Jingle Bells | Pierpont 1857 | https://commons.wikimedia.org/wiki/File:Jingle_Bells_full_Ab.mid | Public Domain mark (not CC0) |
| We Wish You a Merry Christmas | Traditional (avoid the 1935 Warrell arrangement) | https://commons.wikimedia.org/wiki/File:We_Wish_You_A_Merry_Christmas.mid | CC0 |
| Away in a Manger | Murray 1887 | Mutopia id=1264 | Public Domain |
| O Little Town of Bethlehem | Redner 1868 ("St. Louis" tune) | Mutopia id=1292 | Public Domain |
| It Came Upon the Midnight Clear | Willis 1850 | Mutopia id=1231 | Public Domain |
| Angels We Have Heard on High | French traditional | https://commons.wikimedia.org/wiki/File:Les_anges_dans_nos_campagnes.mid | GFDL / CC BY 3.0: credit needed |
| We Three Kings | Hopkins 1857 | https://commons.wikimedia.org/wiki/File:Three_Kings_of_Orient.mid | CC0 |
| The Holly and the Ivy | Traditional | Mutopia id=644 | Public Domain |
| Coventry Carol | 16th century | https://commons.wikimedia.org/wiki/File:The_Coventry_Carol.mid | UNVERIFIED |
| In dulci jubilo | 14th century | Mutopia id=884 (Bach BWV 751) | Public Domain |
| Ding Dong Merrily on High | Arbeau 1589; Wood harmonisation 1924 | https://commons.wikimedia.org/wiki/File:Ding!_dong!_merrily_on_high.mid | CC0 |
| Greensleeves / What Child Is This | 16th century | Mutopia id=1247 | Public Domain |
| Hallelujah (Messiah) | Handel 1741 | Mutopia id=459 | Public Domain |
| For Unto Us a Child Is Born | Handel 1741 | Mutopia id=1732 | CC BY 3.0: credit needed |
| Corelli Christmas Concerto | 1714 | Mutopia id=298 | Public Domain |
| Wachet auf | Nicolai 1599 | https://commons.wikimedia.org/wiki/File:Wachet_auf,_ruft_uns_die_Stimme.mid | CC0 |
| Good Christian Men Rejoice | = In dulci jubilo | as above | as above |
| Carol of the Bells | Leontovych "Shchedryk" 1914 to 1916, public domain as music. The English words and title (Wilhousky 1936) are in copyright | No clearly licensed file found | Encode from the original score; instrumental only; call it "Shchedryk" |
| Nutcracker: Sugar Plum Fairy, March | Tchaikovsky 1892 | No suitable open MIDI found | Encode from the score on IMSLP |
| Jesu, Joy of Man's Desiring | Bach 1723 (avoid the Myra Hess piano version) | No clearly licensed file found | Encode from the Bach-Gesellschaft score |

More Public Domain Christmas hymn tunes on Mutopia: Once in Royal David's
City (id=1252), In the Bleak Midwinter, Holst (id=1233), Angels from the
Realms of Glory (id=1288), Veni Emmanuel (id=1300), Es ist ein Ros
(id=1240), Vom Himmel hoch (id=1302).

### Must avoid: still in copyright in the US

Rule VERIFIED; individual years mostly RECALLED. Santa Claus Is Comin' to
Town (1934), Winter Wonderland (1934), The Little Drummer Boy (1941), White
Christmas (1942), I'll Be Home for Christmas, Have Yourself a Merry Little
Christmas, Let It Snow, The Christmas Song, Sleigh Ride (1948), **Rudolph
the Red-Nosed Reindeer (1949), Frosty the Snowman (1950)**, Silver Bells,
Jingle Bell Rock, and everything later. Also modern arrangements of old
tunes (Willcocks, Rutter, Warrell).

### Assessment (Claude's, not a decision)

Two workable routes:

1. **Encode our own notes** from public-domain printed scores. The result is
   the project's own, MIT or CC0, with no third-party licence to track. For a
   three-voice chip synth this is modest: melody, bass and a harmony line,
   16 to 32 bars a carol.
2. **Start from the verified Public Domain and CC0 files** above (about two
   dozen tunes), record source and licence per tune in a SOURCES.md as the
   other savers do, and encode by hand only what has no clean file.

Route 2 with a per-tune SOURCES.md fits how RetroSaver already documents
Storm's and Skyline's audio. Avoid CC BY-SA, NC and every aggregator.

---

## 4. Open questions the spike did not settle

- Per-scene durations of the 1982 demo, the Bach piece at its end, and the
  object at the right of its snowman picture. Needs someone to watch
  https://www.youtube.com/watch?v=8Nfgdr4fOS8 .
- Scene-by-scene content of the Sierra cards, Jingle Disk and A Christmas
  Album. Needs the videos watched or the archive.org emulations run.
- Whether any official C128 or Amiga Christmas dealer demo existed.
- A Public Domain or CC0 label on Mutopia or Commons is the uploader's
  assertion. Risk is low for standard 19th-century hymn harmonisations, not
  zero.
- Public domain status here is US-based.
