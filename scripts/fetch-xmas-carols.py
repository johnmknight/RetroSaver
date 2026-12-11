"""Fetch the public-domain carols for Retro PC Christmas, and write down
where each came from.

The list is the one in docs/RETRO_PC_CHRISTMAS_RESEARCH.md (section 3):
tunes that are in the public domain AND whose particular file is offered as
Public Domain or CC0. This script does not take the research's word for the
licence. It reads each source page again, and keeps a file only if the page
still says Public Domain or CC0:

  Mutopia Project    the piece's page gives the licence and links the MIDI
                     and LilyPond files
  Wikimedia Commons  the API gives the licence, the uploader, and the size
                     and SHA-1 of the file, which the download is checked
                     against
  Open Hymnal        the hymn's page links the MIDI file and states its
                     copyright status in words

Everything goes to assets/xmas/carols/source/, and assets/xmas/SOURCES.md is
written from what was actually fetched, with a SHA-256 of each file.

Usage, from the repository root:
    python scripts/fetch-xmas-carols.py

Needs only the Python standard library.
"""

import datetime
import hashlib
import html
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'assets', 'xmas', 'carols', 'source')
SOURCES = os.path.join(ROOT, 'assets', 'xmas', 'SOURCES.md')
AGENT = 'RetroSaverCarolFetch/1.0 (open-source screensaver; fetches public-domain MIDI once)'

# (file name here, tune, who wrote it and when, Mutopia piece id)
MUTOPIA = [
    ('silent-night', 'Silent Night (Stille Nacht)', 'Franz Xaver Gruber, 1818', 1295),
    ('o-come-all-ye-faithful', 'O Come, All Ye Faithful (Adeste Fideles)', 'John Francis Wade, c. 1743', 1220),
    ('hark-the-herald-angels-sing', 'Hark! The Herald Angels Sing', 'Felix Mendelssohn, 1840', 1261),
    ('joy-to-the-world', 'Joy to the World', 'Lowell Mason, 1836', 1223),
    ('the-first-noel', 'The First Noel', 'traditional', 1243),
    ('o-holy-night', 'O Holy Night (Cantique de Noel)', 'Adolphe Adam, 1847', 640),
    ('good-king-wenceslas', 'Good King Wenceslas', 'tune of 1582', 905),
    ('away-in-a-manger', 'Away in a Manger', 'James R. Murray, 1887', 1264),
    ('o-little-town-of-bethlehem', 'O Little Town of Bethlehem (St. Louis)', 'Lewis Redner, 1868', 1292),
    ('it-came-upon-the-midnight-clear', 'It Came Upon the Midnight Clear', 'Richard Storrs Willis, 1850', 1231),
    ('the-holly-and-the-ivy', 'The Holly and the Ivy', 'traditional', 644),
    ('in-dulci-jubilo', 'In dulci jubilo (Good Christian Men, Rejoice)', '14th century; setting J. S. Bach, BWV 751', 884),
    ('greensleeves', 'Greensleeves (What Child Is This)', '16th century', 1247),
    ('hallelujah-chorus', 'Hallelujah Chorus, from Messiah', 'George Frideric Handel, 1741', 459),
    ('corelli-christmas-concerto', 'Christmas Concerto, Op. 6 No. 8', 'Arcangelo Corelli, 1714', 298),
    ('once-in-royal-davids-city', "Once in Royal David's City", 'Henry Gauntlett, 1849', 1252),
    ('in-the-bleak-midwinter', 'In the Bleak Midwinter', 'Gustav Holst, 1906', 1233),
    ('angels-from-the-realms-of-glory', 'Angels from the Realms of Glory', 'Henry Smart, 1867', 1288),
    ('veni-emmanuel', 'O Come, O Come, Emmanuel (Veni Emmanuel)', '15th century', 1300),
    ('es-ist-ein-ros', "Lo, How a Rose E'er Blooming (Es ist ein Ros)", '16th century', 1240),
    ('vom-himmel-hoch', 'From Heaven Above (Vom Himmel hoch)', 'Martin Luther, 1539', 1302),
]

# (file name here, tune, who wrote it and when, Commons file title)
COMMONS = [
    ('silent-night-commons', 'Silent Night (Stille Nacht)', 'Franz Xaver Gruber, 1818', 'Stille Nacht, heilige Nacht.mid'),
    ('deck-the-halls', 'Deck the Halls', 'Welsh traditional', 'Deck the Halls.mid'),
    ('o-christmas-tree', 'O Christmas Tree (O Tannenbaum)', 'German traditional', 'O Tannenbaum.mid'),
    ('jingle-bells', 'Jingle Bells', 'James Lord Pierpont, 1857', 'Jingle Bells full Ab.mid'),
    ('we-wish-you-a-merry-christmas', 'We Wish You a Merry Christmas', 'English traditional', 'We Wish You A Merry Christmas.mid'),
    ('we-three-kings', 'We Three Kings', 'John Henry Hopkins Jr., 1857', 'Three Kings of Orient.mid'),
    ('ding-dong-merrily-on-high', 'Ding Dong Merrily on High', 'Thoinot Arbeau, 1589', 'Ding! dong! merrily on high.mid'),
    ('wachet-auf', 'Wake, Awake (Wachet auf)', 'Philipp Nicolai, 1599', 'Wachet auf, ruft uns die Stimme.mid'),
]

# (file name here, tune, who wrote it and when, Open Hymnal page)
OPEN_HYMNAL = [
    ('god-rest-ye-merry-gentlemen', 'God Rest Ye Merry, Gentlemen', 'English traditional',
     'http://openhymnal.org/Lyrics/God_Rest_Ye_Merry_Gentlemen-God_Rest_Ye_Merry_Gentlemen.html'),
]

# Named in the research but NOT fetched, and why.
LEFT_OUT = [
    ('Angels We Have Heard on High', 'the open file found is GFDL / CC BY 3.0: usable only with a credit, so not "cleared"'),
    ('For Unto Us a Child Is Born (Handel)', 'the open file found is CC BY 3.0: usable only with a credit'),
    ('Coventry Carol', "the open file's licence was never verified"),
    ('Carol of the Bells (Shchedryk)', 'no clearly licensed file was found; to be encoded from the 1914-1916 score'),
    ('Nutcracker (Tchaikovsky)', 'no suitable open MIDI was found; to be encoded from the score'),
    ("Jesu, Joy of Man's Desiring (Bach)", 'no clearly licensed file was found; to be encoded from the score'),
]


def get(url):
    """Fetch a URL. Commons answers "429 Too many requests" if asked for
    several files in quick succession, so every request to it waits a few
    seconds first, and a 429 from anywhere is tried again after a longer
    wait."""
    request = urllib.request.Request(url, headers={'User-Agent': AGENT})
    for wait in (0, 20, 60, 120):
        time.sleep(wait + (4 if 'wikimedia.org' in url else 0))
        try:
            with urllib.request.urlopen(request, timeout=60) as reply:
                return reply.read()
        except urllib.error.HTTPError as error:
            if error.code != 429 or wait == 120:
                raise


def save(name, data):
    path = os.path.join(OUT, name)
    with open(path, 'wb') as f:
        f.write(data)
    return {'file': name, 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}


def looks_like_midi(data):
    return data[:4] == b'MThd'


def from_mutopia(stem, tune, written, piece):
    page = 'https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=%d' % piece
    text = get(page).decode('utf-8', 'replace')
    licence = re.search(r'<b>Copyright:</b>\s*<a[^>]*>([^<]+)</a>', text)
    licence = html.unescape(licence.group(1)).strip() if licence else 'not stated'
    if licence != 'Public Domain':
        return None, 'the page gives the licence as "%s"' % licence
    title = re.search(r'<title>([^<]+)</title>', text)
    links = dict((label, url) for url, label in re.findall(r'<a href="([^"]+)">([^<]+)</a>', text))
    got = []
    for label, ext in (('MIDI file', '.mid'), ('MIDI files (zipped)', '-mids.zip'),
                       ('LilyPond file', '.ly'), ('LilyPond files (zipped)', '-lys.zip')):
        url = links.get(label)
        if not url:
            continue
        data = get(url)
        if ext == '.mid' and not looks_like_midi(data):
            return None, 'what the MIDI link gave is not a MIDI file'
        got.append(dict(save(stem + ext, data), url=url))
    if not any(g['file'].endswith(('.mid', '-mids.zip')) for g in got):
        return None, 'the page links no MIDI file'
    return {'tune': tune, 'written': written, 'page': page, 'licence': licence,
            'title': html.unescape(title.group(1)).strip() if title else '', 'files': got}, None


def from_commons(stem, tune, written, title):
    api = ('https://commons.wikimedia.org/w/api.php?action=query&format=json&prop=imageinfo'
           '&iiprop=url%7Csize%7Csha1%7Cextmetadata&titles=' + urllib.parse.quote('File:' + title))
    pages = json.loads(get(api))['query']['pages']
    info = next(iter(pages.values())).get('imageinfo')
    page = 'https://commons.wikimedia.org/wiki/File:' + urllib.parse.quote(title.replace(' ', '_'))
    if not info:
        return None, 'Commons has no file of that name'
    info = info[0]
    meta = info.get('extmetadata', {})
    licence = meta.get('LicenseShortName', {}).get('value', 'not stated')
    if licence.lower() not in ('cc0', 'public domain'):
        return None, 'Commons gives the licence as "%s"' % licence
    # A copy already here that matches what Commons publishes is kept, to
    # spare Commons the download (it limits how many it will serve).
    have = os.path.join(OUT, stem + '.mid')
    data = open(have, 'rb').read() if os.path.exists(have) else b''
    if hashlib.sha1(data).hexdigest() != info['sha1']:
        data = get(info['url'])
    if hashlib.sha1(data).hexdigest() != info['sha1'] or len(data) != info['size']:
        return None, 'the download does not match the size and SHA-1 Commons publishes'
    if not looks_like_midi(data):
        return None, 'the file is not a MIDI file'
    author = re.sub(r'<[^>]+>', '', meta.get('Artist', {}).get('value', '')).strip()
    return {'tune': tune, 'written': written, 'page': page, 'licence': licence, 'title': author,
            'files': [dict(save(stem + '.mid', data), url=info['url'])]}, None


def from_open_hymnal(stem, tune, written, page):
    text = get(page).decode('utf-8', 'replace')
    midi = re.search(r'href="([^"]+\.mid)"', text, re.I)
    if not midi:
        return None, 'the page links no MIDI file'
    # The page says in words what the status is; keep the sentence.
    plain = re.sub(r'\s+', ' ', html.unescape(re.sub(r'<[^>]+>', ' ', text)))
    status = re.search(r'[^.]*public domain[^.]*\.', plain, re.I)
    if not status:
        return None, 'the page does not say the hymn is public domain'
    url = urllib.parse.urljoin(page, midi.group(1))
    data = get(url)
    if not looks_like_midi(data):
        return None, 'the file is not a MIDI file'
    return {'tune': tune, 'written': written, 'page': page, 'licence': 'Public domain',
            'title': status.group(0).strip()[:200], 'files': [dict(save(stem + '.mid', data), url=url)]}, None


def main():
    os.makedirs(OUT, exist_ok=True)
    kept, dropped = [], []
    for source, fetch, entries in (('Mutopia Project', from_mutopia, MUTOPIA),
                                   ('Wikimedia Commons', from_commons, COMMONS),
                                   ('Open Hymnal Project', from_open_hymnal, OPEN_HYMNAL)):
        for stem, tune, written, where in entries:
            try:
                got, why = fetch(stem, tune, written, where)
            except Exception as error:  # a page that will not load is reported, not fatal
                got, why = None, 'could not be fetched (%s)' % error
            if got:
                kept.append(dict(got, source=source))
                print('ok       %-36s %s' % (stem, ', '.join(f['file'] for f in got['files'])))
            else:
                dropped.append((tune, source, why))
                print('LEFT OUT %-36s %s' % (stem, why))

    today = datetime.date.today().isoformat()
    lines = [
        '# Retro PC Christmas carols: where they came from',
        '',
        'Every file in `carols/source/` was downloaded on %s by' % today,
        '`scripts/fetch-xmas-carols.py`, which keeps a file only if its source page',
        'says, at the time of the download, that it is **Public Domain** or **CC0**.',
        'Each tune is itself old enough to be in the public domain in the United',
        'States (published in 1930 or earlier).',
        '',
        'These are the SOURCE files: scores as MIDI, and for the Mutopia pieces the',
        'LilyPond source too. Nothing in the screensaver plays them yet.',
        '',
        'A Public Domain or CC0 label is the uploader\'s statement about their own',
        'typesetting or arrangement. It was read from the page; nobody has',
        'checked it beyond that. This is not legal advice.',
        '',
        '## The files',
        '',
        '| Tune | Written | File here | Source | Licence as stated | Bytes | SHA-256 |',
        '|---|---|---|---|---|---|---|',
    ]
    for k in kept:
        for f in k['files']:
            lines.append('| %s | %s | `carols/source/%s` | [%s](%s) | %s | %d | `%s` |' % (
                k['tune'], k['written'], f['file'], k['source'], k['page'], k['licence'], f['bytes'], f['sha256']))
    lines += ['', '## Where each file was downloaded from', '']
    for k in kept:
        for f in k['files']:
            lines.append('- `%s`: %s' % (f['file'], f['url']))
    lines += ['', '## What the source says about each', '']
    for k in kept:
        if k['title']:
            lines.append('- %s (%s): %s' % (k['tune'], k['source'], k['title']))
    lines += ['', '## Named in the research, not fetched', '']
    for tune, why in LEFT_OUT:
        lines.append('- %s: %s.' % (tune, why))
    for tune, source, why in dropped:
        lines.append('- %s (%s): %s.' % (tune, source, why))
    lines += ['', '## Must not be used', '',
              'Still in copyright in the United States, whatever a download site says:',
              'Rudolph the Red-Nosed Reindeer (1949) and Frosty the Snowman (1950), both',
              'of which the 1982 Commodore demo played; Santa Claus Is Comin\' to Town,',
              'Winter Wonderland, White Christmas, Sleigh Ride, Silver Bells, and the',
              'modern arrangements of old tunes (Willcocks, Rutter, Warrell). The full',
              'list is in `docs/RETRO_PC_CHRISTMAS_RESEARCH.md`.', '']
    with open(SOURCES, 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(lines))
    print('\n%d tunes fetched, %d left out. Wrote %s' % (len(kept), len(dropped), SOURCES))
    return 0


if __name__ == '__main__':
    sys.exit(main())
