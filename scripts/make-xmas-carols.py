"""Turn the carols' MIDI files into the note tables the Retro PC Christmas
screensaver plays, and write them as Rust source.

    python scripts/make-xmas-carols.py

reads assets/xmas/carols/source/<file>.mid for each carol in CAROLS below and
rewrites src/savers/xmas/carols.rs. That file is generated: change this
script, or the list, and run it again. It is checked in, so building the
screensaver needs neither Python nor the MIDI files.

WHAT IT DOES TO THE MUSIC
  The screensaver's synthesiser has three voices, each able to sound one
  note at a time, as the sound chip of a 1980s home computer had. The MIDI
  files are four-part hymn settings or fuller. So the music is REDUCED to
  three lines:

    voice 0  the melody: the top note of the highest-lying part (track)
    voice 2  the bass: the bottom note of the lowest-lying part
    voice 1  the middle: what it can take of the rest (see `reduce`)

  Nothing is transposed, re-timed or re-harmonised; notes the three voices
  have no room for are left out, and silence before the first note is
  trimmed.

Standard library only.
"""

import os
import struct

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOURCE = os.path.join(ROOT, 'assets', 'xmas', 'carols', 'source')
OUT = os.path.join(ROOT, 'src', 'savers', 'xmas', 'carols.rs')

# One entry for each scene's carol:
#
#   scene, name  the scene it plays with, and its name in the Rust source
#   file, title  the MIDI file (without .mid), and the tune's title
#   tune         which PART has the tune. The parts are the file's tracks,
#                counted from the highest-lying (0). Usually 0, but a
#                setting with a descant above the tune has it in part 1.
#   cut          (from, to) in seconds: the stretch of the file to use. Most
#                of the files run to several verses, and one is plenty for a
#                scene; some open with an introduction that is left off.
#                The places were found by looking for where the tune's
#                opening comes back. None: the whole file.
#   under        True for a file whose other part is a piano accompaniment
#                (a bass note with chords and tinkling above it) and not a
#                line of its own: the middle voice then takes the note next
#                above the bass, the "pah" of an oom-pah, where it would
#                otherwise take the top note, which there only doubles the
#                tune or tinkles.
def carol(scene, name, file, title, tune=0, cut=None, under=False):
    return dict(scene=scene, name=name, file=file, title=title, tune=tune, cut=cut, under=under)


CAROLS = [
    # Verse, second verse and refrain: the file then goes round again.
    carol('title', 'WE_WISH_YOU', 'we-wish-you-a-merry-christmas', 'We Wish You a Merry Christmas', cut=(0.0, 36.0)),
    # The introduction and one verse of eight, up to the verse's last note
    # (after it the file plays a link into the next verse).
    carol('street', 'GOD_REST_YE', 'god-rest-ye-merry-gentlemen', 'God Rest Ye Merry, Gentlemen', cut=(0.0, 28.62)),
    carol('window', 'HARK_THE_HERALD', 'hark-the-herald-angels-sing', 'Hark! The Herald Angels Sing'),
    carol('tree', 'O_CHRISTMAS_TREE', 'o-christmas-tree', 'O Christmas Tree', tune=1),
    # One verse and chorus of four, without the eight-second introduction.
    # The tune is one track and a piano accompaniment the other.
    carol('snowman', 'JINGLE_BELLS', 'jingle-bells', 'Jingle Bells', tune=1, cut=(8.0, 40.0), under=True),
    carol('fireplace', 'SILENT_NIGHT', 'silent-night', 'Silent Night'),
    # The first verse of two; the tune is under a harmony part.
    carol('closing', 'DECK_THE_HALLS', 'deck-the-halls', 'Deck the Halls', tune=1, cut=(0.0, 32.5)),
]


def varlen(d, i):
    v = 0
    while True:
        b = d[i]
        i += 1
        v = (v << 7) | (b & 0x7F)
        if not b & 0x80:
            return v, i


def notes_of(path):
    """Every note in a MIDI file as (start, end, pitch, track), the times in
    seconds."""
    d = open(path, 'rb').read()
    assert d[:4] == b'MThd', path
    _, ntracks, division = struct.unpack('>HHH', d[8:14])
    assert not division & 0x8000, 'SMPTE time is not handled'
    i = 14
    tempos, raw = [(0, 500000)], []  # raw: (start tick, end tick, pitch, track)
    for track in range(ntracks):
        assert d[i:i + 4] == b'MTrk', path
        size = struct.unpack('>I', d[i + 4:i + 8])[0]
        j, end = i + 8, i + 8 + size
        tick, status, held = 0, 0, {}
        while j < end:
            dt, j = varlen(d, j)
            tick += dt
            b = d[j]
            if b == 0xFF:
                kind = d[j + 1]
                n, j = varlen(d, j + 2)
                if kind == 0x51:
                    tempos.append((tick, int.from_bytes(d[j:j + 3], 'big')))
                j += n
            elif b in (0xF0, 0xF7):
                n, j = varlen(d, j + 1)
                j += n
            else:
                if b & 0x80:
                    status = b
                    j += 1
                kind, channel = status & 0xF0, status & 0x0F
                if kind in (0xC0, 0xD0):
                    j += 1
                    continue
                a, c = d[j], d[j + 1]
                j += 2
                key = (channel, a)
                if kind == 0x90 and c > 0:
                    if key in held:
                        raw.append((held.pop(key), tick, a, track))
                    held[key] = tick
                elif kind == 0x80 or (kind == 0x90 and c == 0):
                    if key in held:
                        raw.append((held.pop(key), tick, a, track))
        i = end
    tempos.sort()

    def seconds(tick):
        total, at, us = 0.0, 0, 500000
        for when, tempo in tempos:
            if when >= tick:
                break
            total += (when - at) * us / division / 1e6
            at, us = when, tempo
        return total + (tick - at) * us / division / 1e6

    return sorted((seconds(a), seconds(b), p, track) for a, b, p, track in raw if b > a)


def reduce(notes, tune=0, cut=None, under=False):
    """Three one-note-at-a-time voices from any number of notes. Each voice
    is a list of (start ms, length ms, pitch)."""
    first = notes[0][0]
    notes = [(round((a - first) * 1000), round((b - first) * 1000), p, track) for a, b, p, track in notes]
    # The parts, from the highest-lying to the lowest. They are put in order
    # over the WHOLE file, before any cut: which part counts as highest must
    # not change with which verse is kept.
    parts = sorted({n[3] for n in notes}, key=lambda t: -sum(n[2] for n in notes if n[3] == t) / sum(1 for n in notes if n[3] == t))
    if cut:
        # Only the notes struck within the stretch asked for, none of them
        # ringing on past its end; and time counted from its beginning. (A
        # note struck a few milliseconds early still belongs to the beat.)
        lo, hi = round(cut[0] * 1000), round(cut[1] * 1000)
        notes = [(max(a - lo, 0), min(b, hi) - lo, p, t) for a, b, p, t in notes if lo - 30 <= a < hi - 30]
        notes = [n for n in notes if n[1] > n[0]]
    length = max(n[1] for n in notes)

    # Each NOTE is given to a voice once, when it is struck. (Asking instead
    # "what is the highest note sounding at each instant" goes wrong in the
    # tiny gaps a player leaves between detached notes: for a few
    # milliseconds the bass is the highest thing sounding, and blips into
    # the melody.) Which voice is settled by the PART the note is in, which
    # the file tells us: its tracks, ordered from the highest-lying to the
    # lowest. The melody is the top note of the highest part and the bass
    # the bottom note of the lowest. The middle voice takes what it can of
    # the rest: the second note of the highest part, the top note of a part
    # in between, or the top note of the lowest part.
    # (`tune` says which part has the tune, where it is not the highest:
    # that part is then treated as the highest, and a part above it, a
    # descant, as one of those in between.)
    highest = parts[tune]
    others = [t for t in parts if t != highest]
    lowest = others[-1] if others else None
    voices = [[], [], []]
    # (With `under`, the accompaniment's notes from the E above the treble
    # stave upwards are left out of account altogether: they are sleigh-bell
    # tinkling, and would otherwise be taken for the bass whenever nothing
    # lower happened to be sounding.)
    TINKLE = 76
    for a, b, p, track in notes:
        if under and track == lowest and p >= TINKLE:
            continue
        chord = sorted({q for c, d, q, t in notes if t == track and c <= a < d and not (under and t == lowest and q >= TINKLE)})
        if track == highest and p == chord[-1]:
            voice = 0
        elif track == lowest and p == chord[0] and not (under and p >= 60):
            # (With `under`, nothing from middle C up is the bass: there the
            # lowest note sounding is at times only the tune, doubled.)
            voice = 2
        elif under:
            # (See `under` above the list of carols.)
            if track == lowest and len(chord) >= 2 and p == chord[1]:
                voice = 1
            else:
                continue
        elif track == highest and p == chord[-2]:
            voice = 1
        elif p == chord[-1]:
            voice = 1
        else:
            continue  # a fourth part or more: no voice to spare for it
        voices[voice].append((a, -p, b))

    # A middle note that only doubles the melody's (some files give the tune
    # to two parts at once) adds nothing: leave it out, and let the middle
    # voice take whatever else is struck then.
    tune_notes = {(a, minus_p) for a, minus_p, _ in voices[0]}
    voices[1] = [n for n in voices[1] if (n[0], n[1]) not in tune_notes]

    return one_at_a_time(voices), length


def one_at_a_time(voices):
    """Each voice as a line of notes none of which overlaps the next: a new
    note cuts the one before short, and of two struck together the higher
    is kept."""
    lines = []
    for voice in voices:
        voice.sort()
        line = []
        for k, (a, minus_p, b) in enumerate(voice):
            later = [n[0] for n in voice[k + 1:] if n[0] > a]
            if later:
                b = min(b, later[0])
            if b > a and not (line and line[-1][0] == a):
                line.append((a, b - a, -minus_p))
        lines.append(line)
    return lines


def main():
    out = [
        '//! The carols, as the notes the synthesiser plays (see synth.rs).',
        '//!',
        '//! GENERATED by scripts/make-xmas-carols.py from the MIDI files in',
        '//! assets/xmas/carols/source/. Do not edit: change the script and run it',
        '//! again. Where each tune came from, and its licence, is in',
        '//! assets/xmas/SOURCES.md; every one is in the public domain.',
        '',
        '/// One note: when it starts, in milliseconds from the start of the carol;',
        '/// how long it sounds, in milliseconds; and its pitch as a MIDI note',
        '/// number (60 is middle C, 69 the A above it, one number to a semitone).',
        'pub type Note = (u32, u16, u8);',
        '',
        '/// A carol reduced to three lines, each sounding one note at a time:',
        '/// the melody, a middle part, and the bass.',
        'pub struct Carol {',
        '    pub title: &\'static str,',
        '    /// Milliseconds from the first note to the end of the last.',
        '    pub length_ms: u32,',
        '    pub voices: [&\'static [Note]; 3],',
        '}',
        '',
        '/// The carol that goes with a scene, by the scene\'s name; `None` for a',
        '/// scene that has none, which is silent.',
        'pub fn carol_for(scene: &str) -> Option<&\'static Carol> {',
        '    match scene {',
    ]
    for c in CAROLS:
        out.append('        "%s" => Some(&%s),' % (c['scene'], c['name']))
    out += ['        _ => None,', '    }', '}', '']
    for c in CAROLS:
        scene, name, stem, title = c['scene'], c['name'], c['file'], c['title']
        voices, length = reduce(notes_of(os.path.join(SOURCE, stem + '.mid')), c['tune'], c['cut'], c['under'])
        out.append('/// %s, from %s.mid: %d, %d and %d notes, %.1f seconds.' % (
            title, stem, len(voices[0]), len(voices[1]), len(voices[2]), length / 1000))
        out.append('pub static %s: Carol = Carol {' % name)
        out.append('    title: "%s",' % title)
        out.append('    length_ms: %d,' % length)
        out.append('    voices: [')
        for voice in voices:
            out.append('        &[')
            for k in range(0, len(voice), 6):
                out.append('            ' + ' '.join('(%d, %d, %d),' % n for n in voice[k:k + 6]))
            out.append('        ],')
        out += ['    ],', '};', '']
        print('%-18s %-28s %5.1f s   melody %d, middle %d, bass %d notes' % (
            scene, title, length / 1000, len(voices[0]), len(voices[1]), len(voices[2])))
        assert all(n[1] < 65536 for voice in voices for n in voice), 'a note too long for u16'
    with open(OUT, 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(out))
    print('wrote', OUT)


if __name__ == '__main__':
    main()
