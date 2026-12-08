# Skyline audio: where it came from

`NYC-Soundscape-5min.mp3` is made by `scripts/make-skyline-soundtrack.py`
from two recordings downloaded from Freesound on 2026-12-08. Both are
released under **Creative Commons 0** (public domain dedication): no credit
is required, but it is given here with thanks.

| Part | Recording | Author | Licence |
|---|---|---|---|
| The city | [New York City night evening rooftop ambience traffic, Bushwick, Brooklyn, above-ground subway M train](https://freesound.org/people/SpliceSound/sounds/369891/) (22:39, WAV 96 kHz 24-bit) | SpliceSound | CC0 |
| The siren | [siren police north american distant city echo changes behind buildings natural nice +bassy skyline lowcut to taste](https://freesound.org/people/kyles/sounds/635741/) (0:53, FLAC 48 kHz 24-bit) | kyles | CC0 |

The originals are not kept in the repository (the city recording alone is
760 MB). SHA-1 of the files as downloaded:

- city: `82dbc034f4e3be2b9b0f5bc6790d2de1cd480c62`
- siren: `2e8d39a18639c898a7b43470867cc093189783e2`

The script takes five minutes of the city from 9:10, makes it loop without
a seam, mixes the siren in three times (left, centre a little lower,
right), and sets the whole to -24 LUFS. To rebuild:

```powershell
python scripts\make-skyline-soundtrack.py <city.wav> <siren.flac> assets\skyline\NYC-Soundscape-5min.mp3
```

It replaced an earlier five-minute cut of a recording whose source was
never found.
