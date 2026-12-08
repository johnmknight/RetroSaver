# Storm audio: where it came from

Every recording in `source/` was downloaded from Wikimedia Commons on
2026-11-27. Each is marked **public domain** in its Commons file metadata,
and each download was checked against the size and SHA-1 that Commons
publishes for the file.

## The soundtrack

"Thunderstorm after hot summer day", a 17-minute recording by **stephan**,
published on Commons in four consecutive parts:

| File here | Commons page |
|---|---|
| `source/thunderstorm-17min-01.ogg` | https://commons.wikimedia.org/wiki/File:Thunderstorm_after_hot_summer_day_17_minutes_01_of_04.ogg |
| `source/thunderstorm-17min-02.ogg` | https://commons.wikimedia.org/wiki/File:Thunderstorm_after_hot_summer_day_17_minutes_02_of_04.ogg |
| `source/thunderstorm-17min-03.ogg` | https://commons.wikimedia.org/wiki/File:Thunderstorm_after_hot_summer_day_17_minutes_03_of_04.ogg |
| `source/thunderstorm-17min-04.ogg` | https://commons.wikimedia.org/wiki/File:Thunderstorm_after_hot_summer_day_17_minutes_04_of_04.ogg |

## Spares, not currently used

| File here | Commons page | Author |
|---|---|---|
| `source/storm-thunderbolts.ogg` | https://commons.wikimedia.org/wiki/File:Storm_thunderbolts.ogg | stephan |
| `source/rain.ogg` | https://commons.wikimedia.org/wiki/File:Rain_(1).ogg | ezwa |
| `source/thunder-veranda.ogg` | https://commons.wikimedia.org/wiki/File:Thunder_and_rain_on_a_v.ogg | ezwa |

`storm-thunderbolts.ogg` (5 minutes) was the first soundtrack, replaced by
the longer recording. The other two were candidates for a separate rain bed
and thunder effects, an approach dropped in favour of following one long
recording.

Public domain means no attribution is required. It is recorded here anyway,
because "where did this file come from?" is a question that always gets
asked eventually.

## What is generated from the soundtrack

`scripts/make-storm-cues.py` joins the four parts end to end and writes:

- `storm.mp3` - the whole recording as MP3 with a short fade at each end.
  This is what ships beside the screensaver.
- `cues.txt` - when each roll of thunder happens and how heavy the rain
  sounds. This is compiled into the screensaver so the lightning can follow
  the recording.

Both are derived files: change the source or the script, then re-run it.
