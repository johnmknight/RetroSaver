//! The street: a row of Victorian shops and town houses on Christmas Eve,
//! seen face-on from across the road. Snow lies on every roof, sill and
//! awning, the windows glow, two gas lamps burn, and three carol singers
//! stand under one of them.
//!
//! What moves: the falling snow, the halo round each gas lamp, the smoke
//! from two chimneys, the stars, the fairy lights on the tree in the toy
//! shop window, and two upstairs windows that someone lights or darkens now
//! and then. Everything else is drawn once and kept.
//!
//! (And now and then something that has no business in a Victorian street:
//! see `PoliceBox`, at the foot of this file.)
//!
//! HOW THE STILL PICTURE IS PUT TOGETHER
//!   The town is drawn on a canvas that starts out filled with a made-up
//!   colour number, `NOTHING`, that no shape ever uses. Whatever is still
//!   `NOTHING` afterwards is where the sky shows through. That gives, for
//!   free, an exact map of the open sky, which the stars and the chimney
//!   smoke need (neither may be drawn in front of a roof). The sky is then
//!   poured into those cells and the sentinel is gone: the finished picture
//!   holds only the 16 real colours.
//!
//! ON A WIDE SCREEN
//!   The five buildings named above, the church, the singers and the moon
//!   are the picture as it was composed for the old 320-cell screen, and
//!   they are drawn at the same places whatever the screen: x from 0 to 319
//!   (see `Canvas` in ega.rs). On a wider screen the street simply carries
//!   on both ways. `Wings` lays out more buildings to the left of x = 0 and
//!   to the right of the inn, as many as it takes to reach the edges, and
//!   `wing_building` draws each one from the same pieces the five are made
//!   of (roofs, gables, chimneys, windows, name boards). Which building
//!   stands where is settled by its number along the street and not by the
//!   width of the screen, so a wider screen shows more of the SAME street:
//!   a 16:9 monitor sees the first few cells of the neighbours either side,
//!   and a 32:9 one sees three or four whole buildings each way.
//!   The wings hold only quiet things: lit windows, smoke, lamps, snow.
//!   Everything that is the subject of the picture stays in the middle.
//!
//! ON A MONITOR TURNED ON ITS SIDE
//!   The screen is narrower than the old picture and nearly twice as tall.
//!   It shows the middle of the street (the toy shop, the baker's, the
//!   bookshop and the singers) exactly as drawn, and the picture carries on
//!   upwards and downwards instead of sideways: a tall night sky above the
//!   roofs, darker the higher it goes, with the smoke rising into it; and
//!   below, the rest of the road, the near kerb and a line of iron railings
//!   along the bottom of the screen, which we are looking over.

use super::ega::*;
use super::Scene;

/// A colour number that is not a colour: "no shape has been drawn here".
/// See the note at the top of the file.
const NOTHING: u8 = 255;

/// First row of the pavement, of the kerb stones, and of the road.
const PAVE: i32 = 152;
const KERB: i32 = 164;
const ROAD: i32 = 166;

/// Where the two gas lamps of the middle of the picture stand (the middle
/// of each post). Both are placed where two buildings meet, so that neither
/// hides a shop window. A wide screen has more, further along: see `Wings`.
const LAMPS: [i32; 2] = [69, 212];

/// The last column of the inn, the right-hand building of the five. The old
/// screen ended at 319 and cut it short; a wider one shows its end wall.
const INN_END: i32 = 323;

/// Every upstairs window of the five buildings: left, top, right, bottom of
/// the glass. They are in one list so that the still picture and the moving
/// part (a window being lit or darkened) draw them with the same code and
/// the same numbers. The windows of the wing buildings are added to a copy
/// of this list when the scene is made.
const WINDOWS: [(i32, i32, i32, i32); 12] = [
    (10, 80, 22, 98),
    (47, 80, 59, 98),
    (79, 90, 91, 101),
    (103, 90, 115, 101),
    (127, 90, 139, 101),
    (156, 58, 168, 74),
    (174, 58, 186, 74),
    (192, 58, 204, 74),
    (219, 86, 231, 100),
    (250, 86, 262, 100),
    (276, 78, 288, 96),
    (299, 78, 311, 96),
];

/// The mouths of the two chimneys of the five buildings that smoke.
const SMOKE: [(i32, i32); 2] = [(78, 51), (303, 37)];

/// The fairy lights on the tree in the toy shop window.
const TREE_LIGHTS: [(i32, i32); 9] =
    [(90, 127), (88, 130), (92, 132), (86, 135), (94, 136), (90, 138), (84, 141), (96, 141), (89, 142)];

pub fn new(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    let s = seed as i32;

    // The town, on a canvas of NOTHING (see the top of the file). On a tall
    // screen two thirds of the rows to spare go to the sky.
    let mut town = Canvas::fit(width, height, W / 2, 0.66);
    let (left, right, w) = (town.left(), town.right(), town.w);
    let (top, bottom) = (town.top(), town.bottom());
    let cells = town.px.len();
    town.px.fill(NOTHING);
    let wings = Wings::new(left, right);
    let extras = street(&mut town, s, &wings);

    // Pour the night sky into every cell the town left empty, and remember
    // which cells those were.
    let mut still = town.blank();
    night_sky(&mut still);
    let mut sky = vec![false; cells];
    for i in 0..cells {
        if town.px[i] == NOTHING {
            sky[i] = true;
        } else {
            still.px[i] = town.px[i];
        }
    }

    // Where can a falling flake be seen? The whole street is open air, so
    // nearly everywhere: in front of walls as well as the sky. The
    // exceptions are the lit glass (a white speck on a yellow window looks
    // like a flaw in the picture, not like snow) and the snow already lying
    // (white on white cannot be seen, so there is no point drawing it).
    let mut open = vec![false; cells];
    for y in top..=bottom {
        for x in left..=right {
            let bright = |x: i32, y: i32| matches!(still.get(x, y), YELLOW | WHITE);
            let i = still.at(x, y).expect("on the picture");
            open[i] = !bright(x, y) && still.get(x - 1, y) != YELLOW && still.get(x + 1, y) != YELLOW;
        }
    }

    // Stars: try a lot of places, and keep those with clear sky all round
    // them (a twinkling star grows into a small cross, which must not poke
    // into a roof). `seed` moves them about from one showing to the next.
    // The first 170 tries are the old picture's, over its 320 columns; a
    // wider sky gets more in proportion, out in the wings, so it is as
    // starry all the way across.
    // A tall sky (a monitor on its side) is sprinkled afresh, from under
    // the title bar down to the roofs.
    let clear = |x: i32, y: i32| y > top + TOP && still.at(x, y).is_some_and(|i| sky[i]);
    let mut stars: Vec<(i32, i32, bool)> = Vec::new();
    let deep = 58 - top;
    for i in 0..170 * w / W * deep / 58 {
        let (x, y) = if top < 0 {
            (left + (hash(i, s ^ 11) % w as u32) as i32, top + TOP + 2 + (hash(i, s ^ 12) % deep as u32) as i32)
        } else if i < 170 {
            ((hash(i, s ^ 11) % W as u32) as i32, TOP + 2 + (hash(i, s ^ 12) % 58) as i32)
        } else {
            (wing_column(left, w, hash(i, s ^ 11)), TOP + 2 + (hash(i, s ^ 12) % 58) as i32)
        };
        let room = (-2..=2).all(|d| clear(x + d, y) && clear(x, y + d));
        let crowded = stars.iter().any(|&(sx, sy, _)| (sx - x).abs() < 6 && (sy - y).abs() < 5);
        if room && !crowded {
            stars.push((x, y, hash(i, s ^ 13) % 3 == 0));
        }
    }

    // Windows where somebody is still going from room to room: two on the
    // old screen, and one more for every 160 cells the picture is wider.
    let n = extras.windows.len() as u32;
    let mut restless: Vec<usize> = Vec::new();
    for k in 0..2 + (w - W) / 160 {
        let mut i = hash(s, 21 + k) % n;
        while restless.contains(&(i as usize)) {
            i = (i + 1) % n;
        }
        restless.push(i as usize);
    }

    let lamps: Vec<i32> = LAMPS.iter().copied().chain(wings.lamps.iter().copied()).collect();
    Box::new(Street {
        still,
        sky,
        open,
        stars,
        restless,
        windows: extras.windows,
        smoke: extras.smoke,
        lamps,
        visitor: PoliceBox::for_showing(s, left, right),
        t: 0.0,
        seed: s,
        snow: Snow::new(seed, (150.0 * snow * cells as f32 / (W * H) as f32) as usize, left, top + TOP, right, bottom),
    })
}

struct Street {
    /// Everything that does not move.
    still: Canvas,
    /// True for each cell where the sky shows (in the order of `Canvas::px`).
    sky: Vec<bool>,
    /// True for each cell where a falling flake can be seen.
    open: Vec<bool>,
    /// Each star: where it is, and whether it is one of the bright ones.
    stars: Vec<(i32, i32, bool)>,
    /// Every upstairs window in the picture, wings included.
    windows: Vec<(i32, i32, i32, i32)>,
    /// Which of `windows` are lit and darkened as the scene runs.
    restless: Vec<usize>,
    /// The mouth of every chimney that smokes.
    smoke: Vec<(i32, i32)>,
    /// Where every gas lamp stands.
    lamps: Vec<i32>,
    /// The police box, in the showings that have one.
    visitor: Option<PoliceBox>,
    t: f32,
    seed: i32,
    snow: Snow,
}

impl Scene for Street {
    fn width(&self) -> i32 {
        self.still.w
    }

    fn canvas(&self) -> Canvas {
        self.still.blank()
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        self.snow.step(dt);
    }

    fn draw(&self, c: &mut Canvas) {
        c.copy_from(&self.still);
        self.twinkle(c);
        for (n, &(x, y)) in self.smoke.iter().enumerate() {
            smoke(c, &self.sky, x, y, self.t + n as f32 * 1.9, self.seed + n as i32 * 31);
        }
        // A window changes at most once every seven seconds or so, and each
        // of the two keeps its own time so they do not go on and off as one.
        for &i in &self.restless {
            let turn = tick(self.t + i as f32 * 3.3, 0.14);
            upper_window(c, self.windows[i], hash(turn, self.seed + i as i32) % 3 != 0);
        }
        tree_lights(c, self.t);
        // The lamps: first the glow, then the lamp itself over it, so that
        // the glow never speckles the post or the lantern's frame.
        let frame = tick(self.t, 6.0);
        for &x in &self.lamps {
            halo(c, x, frame, self.seed);
            lamp(c, x, (hash(frame, self.seed + x) % 3) as i32 - 1);
        }
        // The police box, if this is one of its showings: in front of the
        // street, behind the falling snow.
        if let Some(visitor) = &self.visitor {
            visitor.draw(c, self.t);
        }
        self.snow.draw(c, |x, y| self.still.at(x, y).is_some_and(|i| self.open[i]));
    }
}

// ---------------------------------------------------------------------------
// The moving parts
// ---------------------------------------------------------------------------

impl Street {
    /// The stars. Most of the time a star is a single cell; now and then one
    /// flares into a small cross for a moment, or goes out. Each star picks
    /// its state from a scramble of its own number and the time, stepped
    /// twice a second, so the sky shimmers without any two stars keeping
    /// step.
    fn twinkle(&self, c: &mut Canvas) {
        let now = tick(self.t, 2.0);
        for (i, &(x, y, bright)) in self.stars.iter().enumerate() {
            match hash(i as i32, now + self.seed) % 12 {
                0 => {} // out, for this half second
                1 => {
                    c.put(x, y, flat(WHITE));
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        c.put(x + dx, y + dy, flat(if bright { LCYAN } else { LBLUE }));
                    }
                }
                _ => c.put(x, y, flat(if bright { WHITE } else { LGRAY })),
            }
        }
    }
}

/// Smoke from one chimney: eight puffs, each rising, drifting down the wind,
/// growing and thinning until it is gone, when it starts again at the pot.
/// A puff is not a solid shape but a scatter of grey cells with sky between
/// them: an even checker when it is young, then fewer and fewer cells,
/// picked by `hash` so that the old smoke looks ragged and not like a
/// pattern. That is dithering used for see-through, and is how the old
/// pictures did smoke.
fn smoke(c: &mut Canvas, sky: &[bool], x0: i32, y0: i32, t: f32, seed: i32) {
    const LIFE: f32 = 8.0;
    const PUFFS: i32 = 8;
    // Four steps a second: the puffs climb in little jumps.
    let stepped = tick(t, 4.0) as f32 / 4.0;
    for n in 0..PUFFS {
        let clock = stepped + n as f32 * LIFE / PUFFS as f32;
        let age = clock % LIFE;
        // Each new puff leans a little differently from the last.
        let lean = (hash01((clock / LIFE).floor() as i32, seed + n) - 0.5) * 8.0;
        let cx = x0 + (age * 2.4 + (age * 1.1).sin() * 1.5 + lean * age / LIFE) as i32;
        let cy = y0 - (age * 4.6) as i32;
        // Wider than it is tall, and growing as it climbs.
        let (rx, ry) = (2 + (age * 0.9) as i32, 1 + (age * 0.55) as i32);
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let (x, y) = (cx + dx, cy + dy);
                let (fx, fy) = (dx as f32 / (rx as f32 + 0.5), dy as f32 / (ry as f32 + 0.5));
                if fx * fx + fy * fy > 1.0 || y <= c.top() + TOP {
                    continue;
                }
                // Only on the picture, and only against the sky: smoke goes
                // behind the roofs.
                if !c.at(x, y).is_some_and(|i| sky[i]) {
                    continue;
                }
                let drawn = if age < 2.5 {
                    (x + y) & 1 == 0
                } else if age < 5.5 {
                    hash(x, y) % 3 == 0
                } else {
                    hash(x, y) % 6 == 0
                };
                if drawn {
                    c.put(x, y, flat(if age < 6.5 { LGRAY } else { DGRAY }));
                }
            }
        }
    }
}

/// The fairy lights on the toy shop's tree: each takes the next colour of
/// four, twice a second, so the colours seem to run along the string.
fn tree_lights(c: &mut Canvas, t: f32) {
    const COLOURS: [u8; 4] = [LRED, WHITE, LCYAN, YELLOW];
    let now = tick(t, 2.0);
    for (i, &(x, y)) in TREE_LIGHTS.iter().enumerate() {
        c.put(x, y, flat(COLOURS[(i as i32 + now).rem_euclid(4) as usize]));
    }
}

/// The glow round a gas lamp. There is no "faint yellow" among the 16
/// colours, so the glow is yellow cells scattered over whatever is behind:
/// every other cell close to the lantern, one in four further out, one in
/// eight at the rim. Each frame the scatter shifts by a cell and the glow is
/// sometimes a little smaller, which is the flicker of a gas flame.
fn halo(c: &mut Canvas, x: i32, frame: i32, seed: i32) {
    let cy = 104;
    let r = if hash(frame, seed + x * 7) % 4 == 0 { 16 } else { 19 };
    let shift = frame & 1;
    for dy in -r..=r {
        for dx in -r..=r {
            let d2 = dx * dx + dy * dy;
            let (px, py) = (x + dx, cy + dy);
            // Lit glass and lying snow are bright already; leave them clean.
            if d2 > r * r || matches!(c.get(px, py), YELLOW | WHITE) {
                continue;
            }
            let lit = if d2 * 4 < r * r {
                (px + py + shift) & 1 == 0
            } else if d2 * 3 < r * r * 2 {
                (px + shift) & 1 == 0 && py & 1 == 0
            } else {
                (px + 3 * py + shift * 2) & 7 == 0
            };
            if lit {
                c.put(px, py, flat(YELLOW));
            }
        }
    }
}

/// One cast-iron gas lamp, post and lantern. It is part of the still picture
/// and is also drawn again each frame over its own glow; `flame` (-1, 0 or
/// 1) is which way the tip of the flame leans this time.
fn lamp(c: &mut Canvas, x: i32, flame: i32) {
    // The foot, with snow on it, and the thicker fluted base of the post.
    c.rect(x - 4, 158, x + 4, 160, flat(DGRAY));
    c.line(x - 4, 161, x + 4, 161, BLACK);
    c.line(x - 4, 157, x + 4, 157, WHITE);
    c.rect(x - 2, 143, x + 2, 156, flat(DGRAY));
    c.line(x - 2, 143, x - 2, 156, LGRAY);
    c.line(x + 2, 143, x + 2, 156, BLACK);
    c.line(x - 3, 142, x + 3, 142, LGRAY);
    // The shaft: a light edge, a dark edge, and it reads as round.
    c.rect(x - 1, 111, x + 1, 141, flat(DGRAY));
    c.line(x - 1, 111, x - 1, 141, LGRAY);
    c.line(x + 1, 111, x + 1, 141, BLACK);
    // The bar the lamplighter leans his ladder on.
    c.line(x - 6, 114, x + 6, 114, LGRAY);
    c.put(x - 6, 113, flat(LGRAY));
    c.put(x + 6, 113, flat(LGRAY));
    // The lantern: glass wider at the top than the bottom, in a black frame.
    for y in 98..=109 {
        let half = 5 - (y - 98) / 5;
        c.rect(x - half, y, x + half, y, flat(YELLOW));
        c.put(x - half - 1, y, flat(BLACK));
        c.put(x + half + 1, y, flat(BLACK));
    }
    c.rect(x - 4, 110, x + 4, 110, flat(BLACK));
    // The flame, white hot, on its burner.
    c.rect(x, 103, x, 107, flat(WHITE));
    c.put(x - 1, 106, flat(WHITE));
    c.put(x + 1, 106, flat(WHITE));
    c.put(x + flame, 102, flat(WHITE));
    c.rect(x, 108, x, 109, flat(BROWN));
    // The lantern's little roof, snow on it, and the spike on top.
    c.poly(&[(x - 7, 98), (x, 92), (x + 1, 92), (x + 8, 98)], flat(BLACK));
    c.rect(x - 2, 91, x + 2, 92, flat(WHITE));
    c.line(x - 5, 95, x - 3, 93, WHITE);
    c.rect(x, 88, x, 90, flat(DGRAY));
}

// ---------------------------------------------------------------------------
// Pieces used again and again
// ---------------------------------------------------------------------------

/// An upstairs sash window, lit or dark, with a stone lintel above and snow
/// on the sill below. Lit, it is flat yellow with the curtains drawn back
/// (light red dithered into the yellow); dark, it is black with a blue glint
/// across the glass so it does not look like a hole in the wall.
fn upper_window(c: &mut Canvas, (x0, y0, x1, y1): (i32, i32, i32, i32), lit: bool) {
    c.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, flat(BLACK));
    if lit {
        c.rect(x0, y0, x1, y1, flat(YELLOW));
        c.poly(&[(x0, y0), (x0 + 5, y0), (x0, y1 - 2)], Paint(LRED, YELLOW));
        c.poly(&[(x1 + 1, y0), (x1 - 4, y0), (x1 + 1, y1 - 2)], Paint(LRED, YELLOW));
    } else {
        c.rect(x0, y0, x1, y1, flat(BLACK));
        c.line(x0 + 1, y0 + 4, x0 + 4, y0 + 1, BLUE);
        c.line(x0 + 2, y0 + 8, x0 + 8, y0 + 2, BLUE);
    }
    // Glazing bars: one upright and two across, six panes.
    let bar = if lit { BROWN } else { DGRAY };
    let (mx, h) = ((x0 + x1) / 2, y1 - y0 + 1);
    c.line(mx, y0, mx, y1, bar);
    c.line(x0, y0 + h / 3, x1, y0 + h / 3, bar);
    c.line(x0, y0 + 2 * h / 3, x1, y0 + 2 * h / 3, bar);
    c.line(x0 - 2, y0 - 2, x1 + 2, y0 - 2, LGRAY);
    c.rect(x0 - 2, y1 + 2, x1 + 2, y1 + 3, flat(WHITE));
    c.line(x0 - 2, y1 + 4, x1 + 2, y1 + 4, BLACK);
}

/// Scatter short dashes of `mark` over a wall, in staggered rows like
/// courses of brick. A wall here is a dither of some colour and black, which
/// on its own is a flat, even tone; a dash of the plain colour reads as a
/// brick catching the light and breaks the tone up. A dash is only drawn
/// where all of it lies on the wall colour `wall`, so the same call can be
/// laid over a gable without spilling onto the roof or the sky.
fn bricks(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, wall: u8, mark: u8) {
    for (row, y) in (y0..=y1).step_by(3).enumerate() {
        let shift = (row as i32 % 3) * 3;
        for x in (x0 + shift..=x1 - 2).step_by(9) {
            // In a dither every other cell is the wall colour, so a cell
            // "is wall" if it, or the cells either side of it, are.
            let on_wall = |x: i32| c.get(x, y) == wall || (c.get(x - 1, y) == wall && c.get(x + 1, y) == wall);
            if hash(x, y) % 3 != 0 && on_wall(x) && on_wall(x + 1) && on_wall(x + 2) && c.get(x - 1, y) != NOTHING {
                c.line(x, y, x + 2, y, mark);
            }
        }
    }
}

/// Icicles hanging below row `y`, here and there between x0 and x1.
fn icicles(c: &mut Canvas, x0: i32, x1: i32, y: i32) {
    for x in x0..=x1 {
        if hash(x, y) % 3 == 0 {
            c.line(x, y, x, y + (hash(x, y + 1) % 4) as i32, WHITE);
        }
    }
}

/// A roof seen from the side, its ridge running along the street: a long
/// slope deep in snow. The lower part of the snow is dithered with light
/// blue (snow in shadow), a few slates show where it has slid off, and
/// icicles hang from the eaves.
fn side_roof(c: &mut Canvas, x0: i32, x1: i32, top: i32, eave: i32) {
    c.poly(&[(x0 - 2, eave + 1), (x0 + 5, top), (x1 - 4, top), (x1 + 3, eave + 1)], flat(WHITE));
    // A lumpy ridge, not a ruled line.
    for x in x0 + 6..x1 - 5 {
        if hash(x, top) % 3 != 0 {
            c.put(x, top - 1, flat(WHITE));
        }
    }
    // The blue shadow, with a ragged upper edge.
    for x in x0 - 2..=x1 + 2 {
        let from = eave - 3 - (hash(x / 3, eave) % 3) as i32;
        for y in from..eave {
            if c.get(x, y) == WHITE {
                c.put(x, y, Paint(WHITE, LBLUE));
            }
        }
    }
    // Bare slates.
    let mut x = x0 + 10 + (hash(x0, top) % 9) as i32;
    while x < x1 - 12 {
        let y = top + 3 + (hash(x, eave) % (eave - top - 7).max(1) as u32) as i32;
        c.line(x, y, x + 3 + (hash(x, 1) % 4) as i32, y, DGRAY);
        c.line(x + 1, y + 1, x + 2 + (hash(x, 2) % 4) as i32, y + 1, BLACK);
        x += 17 + (hash(x, 3) % 14) as i32;
    }
    c.line(x0 - 1, eave + 1, x1 + 1, eave + 1, BLACK);
    icicles(c, x0 - 1, x1 + 1, eave + 1);
}

/// The top of a house whose gable end faces the street: a triangle of wall
/// under two snowy slopes. Drawn as three triangles one inside the other:
/// white snow, a band of blue-shadowed snow and the black shadow under the
/// roof's edge, and then the wall itself.
fn gable(c: &mut Canvas, x0: i32, x1: i32, eave: i32, apex: i32, wall: Paint) {
    let (l, r) = ((x0 + x1) / 2, (x0 + x1 + 1) / 2 + 1);
    let base = eave + 2;
    c.poly(&[(x0 - 6, base), (l, apex - 7), (r, apex - 7), (x1 + 7, base)], flat(WHITE));
    c.poly(&[(x0 - 3, base), (l, apex - 3), (r, apex - 3), (x1 + 4, base)], Paint(WHITE, LBLUE));
    c.poly(&[(x0 - 1, base), (l, apex - 1), (r, apex - 1), (x1 + 2, base)], flat(BLACK));
    c.poly(&[(x0, base), (l, apex + 1), (r, apex + 1), (x1 + 1, base)], wall);
}

/// A brick chimney stack with two pots and a cap of snow. `x` is its left
/// side; it is nine cells wide.
fn chimney(c: &mut Canvas, x: i32, top: i32, bottom: i32) {
    c.rect(x, top, x + 8, bottom, Paint(RED, BLACK));
    c.line(x, top, x, bottom, RED);
    c.line(x + 8, top, x + 8, bottom, BLACK);
    c.rect(x - 1, top - 2, x + 9, top - 1, flat(WHITE));
    c.line(x - 1, top, x + 9, top, BLACK);
    for px in [x + 1, x + 5] {
        c.rect(px, top - 5, px + 2, top - 3, flat(BROWN));
        c.line(px + 2, top - 5, px + 2, top - 3, BLACK);
    }
}

/// A holly wreath for a front door: a ring of green dabs, berries, a bow.
fn wreath(c: &mut Canvas, cx: i32, cy: i32) {
    for a in 0..16 {
        let ang = a as f32 * std::f32::consts::TAU / 16.0;
        let p = if a % 2 == 0 { flat(LGREEN) } else { flat(GREEN) };
        c.ellipse(cx + (ang.cos() * 3.6).round() as i32, cy + (ang.sin() * 3.6).round() as i32, 1, 1, p);
    }
    c.put(cx - 3, cy - 2, flat(LRED));
    c.put(cx + 3, cy - 1, flat(LRED));
    c.put(cx - 2, cy + 3, flat(LRED));
    c.rect(cx - 1, cy + 3, cx + 1, cy + 4, flat(RED));
    c.put(cx - 2, cy + 5, flat(RED));
    c.put(cx + 2, cy + 5, flat(RED));
}

/// A shop's name board: a painted band with a gold line above and below and
/// the trade in gold letters, with snow lying along its top edge. The words
/// are trades, not anybody's brand.
fn fascia(c: &mut Canvas, x0: i32, x1: i32, y: i32, board: Paint, word: &str, ink: u8) {
    c.rect(x0, y, x1, y + 9, board);
    c.line(x0, y, x1, y, YELLOW);
    c.line(x0, y + 9, x1, y + 9, YELLOW);
    c.line(x0, y + 10, x1, y + 10, BLACK);
    c.text((x0 + x1 + 1 - text_width(word, 1)) / 2, y + 2, word, ink, 1);
    c.line(x0 - 1, y - 1, x1 + 1, y - 1, WHITE);
    for x in x0..=x1 {
        if hash(x / 2, y) % 3 != 0 {
            c.put(x, y - 2, flat(WHITE));
        }
    }
}

/// Light spilling from a shop window onto the snowy pavement: white and
/// yellow dithered, wider the further it gets from the glass.
fn spill(c: &mut Canvas, x0: i32, x1: i32) {
    c.poly(&[(x0, PAVE), (x1 + 1, PAVE), (x1 + 6, PAVE + 9), (x0 - 5, PAVE + 9)], Paint(WHITE, YELLOW));
}

// ---------------------------------------------------------------------------
// The still picture
// ---------------------------------------------------------------------------

/// The sky on its own, over the whole picture. Three bands, darkest at the
/// top: black with a sprinkling of blue, then the even blue and black
/// checker, then plain blue low down where the snow on the town lights the
/// air. Hard steps between bands like these are very much of the period.
///
/// A tall screen has a great deal more sky above those, and it goes on
/// getting darker: one cell in sixteen blue, and at the very top none.
fn night_sky(c: &mut Canvas) {
    for y in c.top()..=c.bottom() {
        for x in c.left()..=c.right() {
            let blue = if y < -92 {
                false
            } else if y < -40 {
                x & 3 == 0 && y & 3 == 0
            } else if y < 24 {
                x & 1 == 0 && y & 1 == 0
            } else if y < 52 {
                (x + y) & 1 == 0
            } else {
                true
            };
            c.put(x, y, flat(if blue { BLUE } else { BLACK }));
        }
    }
}

/// What drawing the town found out that the moving parts need to know.
struct Extras {
    /// Every upstairs window, the five buildings' first and then the wings'.
    windows: Vec<(i32, i32, i32, i32)>,
    /// The mouth of every chimney that smokes.
    smoke: Vec<(i32, i32)>,
}

/// Everything that is not sky, back to front.
fn street(c: &mut Canvas, s: i32, wings: &Wings) -> Extras {
    // The moon: a white disc with a bite taken out of it. The bite is drawn
    // in NOTHING, so the sky shows through it like anywhere else.
    c.ellipse(248, 30, 7, 7, flat(WHITE));
    c.ellipse(252, 28, 6, 6, flat(NOTHING));

    far_roofs(c);
    church(c);

    // The wing buildings go first, so that the two that touch the middle of
    // the picture are overhung by the town house's and the inn's roofs and
    // not the other way about. Among themselves, the lower ones go first.
    let mut made = Made::default();
    let mut plots: Vec<&Plot> = wings.plots.iter().collect();
    plots.sort_by_key(|p| std::cmp::Reverse(p.roof_top()));
    for plot in plots {
        wing_building(c, plot, &mut made);
    }

    // The five buildings. The order matters only where one roof overhangs
    // its neighbour: the lower ones go first.
    toy_shop(c);
    inn(c);
    book_shop(c);
    bakery(c);
    town_house(c);

    // Upstairs windows, mostly lit. `s` picks the few that are dark.
    let windows: Vec<(i32, i32, i32, i32)> = WINDOWS.iter().copied().chain(made.windows).collect();
    let mut spills = made.spills;
    for (i, &w) in windows.iter().enumerate() {
        let lit = hash(i as i32, s ^ 5) % 5 != 0;
        upper_window(c, w, lit);
        // A lit window on the ground floor of a wing house lights the snow.
        if lit && w.3 > 120 {
            spills.push((w.0, w.2));
        }
    }

    ground(c, s, &spills, &made.drifts, &wings.lamps);
    pillar_box(c, 47);
    singers(c);
    for &x in LAMPS.iter().chain(&wings.lamps) {
        lamp(c, x, 0);
    }
    Extras { windows, smoke: SMOKE.iter().copied().chain(made.smoke).collect() }
}

/// The rest of the town, a street or two away: black shapes with snow on
/// top and a lit window here and there. Only the roofs show, in the gaps
/// above the lower buildings.
fn far_roofs(c: &mut Canvas) {
    // Rightwards from the left of the old picture, then leftwards from
    // there, each house numbered from where the two meet. The houses over
    // the middle are then the same ones however wide the screen is.
    let width = |i: i32| 9 + (hash(i, 40) % 12) as i32;
    let (mut x, mut i) = (-3, 0);
    while x <= c.right() {
        far_roof(c, x, width(i), i);
        x += width(i);
        i += 1;
    }
    let (mut x, mut i) = (-3, -1);
    while x > c.left() {
        x -= width(i);
        far_roof(c, x, width(i), i);
        i -= 1;
    }
}

/// One far-off house: `w` cells wide with its left side at `x`.
fn far_roof(c: &mut Canvas, x: i32, w: i32, i: i32) {
    let top = 55 + (hash(i, 41) % 8) as i32;
    c.rect(x, top, x + w - 1, 110, flat(BLACK));
    if hash(i, 42) % 2 == 0 {
        // A gable end, snow down both slopes.
        let peak = top - w / 2;
        c.poly(&[(x - 1, top), (x + w / 2, peak), (x + w, top)], flat(BLACK));
        c.line(x - 1, top - 1, x + w / 2, peak - 1, WHITE);
        c.line(x + w / 2, peak - 1, x + w, top - 1, WHITE);
    } else {
        // A roof side-on, and its chimney.
        c.rect(x - 1, top - 2, x + w, top - 1, flat(WHITE));
        c.line(x - 1, top - 1, x + w, top - 1, LBLUE);
        c.rect(x + 2, top - 5, x + 3, top - 3, flat(BLACK));
        c.line(x + 2, top - 6, x + 3, top - 6, WHITE);
    }
    if hash(i, 43) % 3 != 0 {
        let wx = x + 2 + (hash(i, 44) % (w - 4) as u32) as i32;
        c.rect(wx, top + 3, wx + 1, top + 5, flat(YELLOW));
    }
}

/// The church behind the toy shop: a square tower with a belfry and a lit
/// clock, and a spire with snow down its moonward side.
fn church(c: &mut Canvas) {
    c.rect(119, 46, 137, 110, Paint(DGRAY, BLACK));
    c.line(137, 46, 137, 110, LGRAY);
    c.poly(&[(117, 46), (128, 20), (129, 20), (140, 46)], flat(DGRAY));
    c.poly(&[(117, 46), (128, 20), (128, 46)], Paint(DGRAY, BLACK));
    c.line(129, 20, 139, 45, WHITE);
    c.line(130, 20, 140, 45, WHITE);
    c.rect(117, 45, 140, 46, flat(WHITE));
    c.line(117, 47, 140, 47, BLACK);
    // The cross.
    c.line(128, 14, 128, 19, LGRAY);
    c.line(126, 16, 130, 16, LGRAY);
    // Belfry opening with its slats, then the clock.
    c.ellipse(128, 51, 3, 2, flat(BLACK));
    c.rect(125, 51, 131, 57, flat(BLACK));
    c.line(126, 53, 130, 53, DGRAY);
    c.line(126, 55, 130, 55, DGRAY);
    // The clock says nine: a late evening on Christmas Eve, the shops
    // still lit and the singers out. (The face is seven cells across, so
    // the hands can only point along a row or a column: the long one
    // straight up, the short one to the left. Pointing right instead, it
    // read three o'clock, which no night street is.)
    c.ellipse(128, 63, 3, 3, flat(YELLOW));
    c.line(128, 63, 128, 60, BLACK);
    c.line(128, 63, 126, 63, BLACK);
}

/// Far left: a red brick town house, gable to the street, with a blue front
/// door, a wreath on it, and a bay window.
fn town_house(c: &mut Canvas) {
    let wall = Paint(RED, BLACK);
    chimney(c, 46, 27, 50);
    c.rect(0, 74, 69, 151, wall);
    gable(c, 0, 69, 72, 36, wall);
    bricks(c, 0, 38, 69, 151, RED, RED);
    c.line(69, 74, 69, 151, BLACK);
    // The round attic window.
    c.ellipse(34, 57, 5, 5, flat(BLACK));
    c.ellipse(34, 57, 4, 4, flat(YELLOW));
    c.line(34, 53, 34, 61, BROWN);
    c.line(30, 57, 38, 57, BROWN);
    c.line(31, 63, 37, 63, WHITE);
    // A stone band between the floors, with snow on its ledge.
    c.rect(0, 106, 68, 107, flat(LGRAY));
    c.line(0, 105, 68, 105, WHITE);
    c.line(0, 108, 68, 108, BLACK);

    // The front door under a fanlight.
    c.ellipse(14, 121, 8, 6, flat(BLACK));
    c.ellipse(14, 121, 6, 4, flat(YELLOW));
    c.line(14, 117, 14, 121, BROWN);
    c.line(10, 118, 13, 121, BROWN);
    c.line(18, 118, 15, 121, BROWN);
    c.rect(6, 122, 22, 151, flat(BLACK));
    c.rect(8, 123, 20, 151, flat(BLUE));
    c.line(8, 123, 8, 151, LBLUE);
    for (y0, y1) in [(125, 136), (139, 148)] {
        c.line(10, y0, 18, y0, BLACK);
        c.line(10, y1, 18, y1, BLACK);
        c.line(10, y0, 10, y1, BLACK);
        c.line(18, y0, 18, y1, BLACK);
    }
    wreath(c, 14, 130);
    c.put(19, 138, flat(YELLOW));
    // The doorstep.
    c.rect(4, 149, 24, 151, flat(LGRAY));
    c.line(4, 148, 24, 148, WHITE);
    c.line(4, 150, 24, 150, DGRAY);

    // The bay window: white-painted wood (grey, at night), small panes,
    // curtains, and a candle left burning on the sill.
    c.poly(&[(29, 116), (33, 110), (62, 110), (66, 116)], flat(WHITE));
    c.line(30, 116, 64, 116, BLACK);
    c.rect(31, 117, 63, 145, flat(LGRAY));
    c.rect(33, 119, 61, 143, flat(YELLOW));
    c.poly(&[(33, 119), (40, 119), (33, 139)], Paint(LRED, YELLOW));
    c.poly(&[(62, 119), (55, 119), (62, 139)], Paint(LRED, YELLOW));
    for y in [127, 135] {
        c.line(33, y, 61, y, BROWN);
    }
    for x in [37, 47, 57] {
        c.line(x, 119, x, 143, BROWN);
    }
    for x in [42, 52] {
        c.line(x, 119, x, 143, LGRAY);
    }
    c.line(49, 138, 49, 142, RED);
    c.put(49, 137, flat(WHITE));
    c.put(49, 136, flat(LRED));
    c.rect(31, 146, 63, 151, flat(DGRAY));
    c.line(31, 146, 63, 146, WHITE);
    c.line(30, 117, 30, 151, BLACK);
    c.line(64, 117, 64, 151, BLACK);
    icicles(c, 31, 63, 117);
}

/// The toy shop: low, of grey stone, with a dormer in its snowy roof and a
/// Christmas tree and toys in the window.
fn toy_shop(c: &mut Canvas) {
    chimney(c, 74, 58, 74);
    // Stone: flat dark grey, with black joints in staggered courses.
    c.rect(70, 86, 148, 151, flat(DGRAY));
    for row in 0..4 {
        let y = 88 + row * 6;
        c.line(70, y, 148, y, BLACK);
        for x in (72 + (row % 2) * 7..148).step_by(14) {
            c.line(x, y, x, y + 6, BLACK);
        }
    }
    c.line(148, 86, 148, 151, BLACK);
    side_roof(c, 70, 148, 68, 85);
    // The dormer window, with a little gable of its own.
    c.rect(86, 73, 100, 84, flat(DGRAY));
    c.rect(85, 73, 85, 84, flat(BLACK));
    c.rect(101, 73, 101, 84, flat(BLACK));
    c.rect(89, 75, 97, 83, flat(YELLOW));
    c.line(93, 75, 93, 83, BROWN);
    c.line(89, 79, 97, 79, BROWN);
    c.poly(&[(82, 74), (93, 64), (94, 64), (105, 74)], flat(WHITE));
    c.line(84, 74, 102, 74, BLACK);

    fascia(c, 72, 146, 109, Paint(GREEN, BLACK), "TOYS", YELLOW);
    // Pilasters either side of the shop front.
    for x in [71, 145] {
        c.rect(x, 120, x + 2, 151, flat(LGRAY));
        c.line(x + 2, 120, x + 2, 151, BLACK);
    }

    // The display window.
    c.rect(76, 121, 124, 147, flat(BLACK));
    c.rect(77, 122, 123, 146, flat(YELLOW));
    c.rect(77, 122, 123, 123, Paint(YELLOW, BROWN));
    // The tree: three tiers, a trunk and a red tub. Its lights are drawn
    // each frame by `tree_lights`.
    c.poly(&[(90, 124), (85, 131), (96, 131)], flat(GREEN));
    c.poly(&[(90, 128), (83, 137), (98, 137)], flat(GREEN));
    c.poly(&[(90, 133), (81, 144), (100, 144)], flat(GREEN));
    c.line(87, 130, 85, 130, LGREEN);
    c.line(86, 136, 84, 136, LGREEN);
    c.line(85, 143, 82, 143, LGREEN);
    c.rect(89, 144, 91, 144, flat(BROWN));
    c.rect(87, 145, 93, 146, flat(RED));
    c.put(90, 123, flat(LRED));
    // A shelf with a toy train on it: engine and two wagons.
    c.line(102, 133, 123, 133, BROWN);
    c.rect(103, 128, 108, 131, flat(RED));
    c.rect(106, 126, 108, 128, flat(RED));
    c.rect(104, 125, 104, 127, flat(BLACK));
    c.rect(110, 129, 114, 131, flat(BLUE));
    c.rect(116, 129, 120, 131, flat(GREEN));
    for x in [104, 107, 111, 113, 117, 119] {
        c.put(x, 132, flat(BLACK));
    }
    c.line(108, 131, 116, 131, BLACK);
    // Below it: a drum, a ball, and a teddy bear sitting.
    c.rect(104, 139, 110, 145, flat(RED));
    c.line(104, 139, 110, 139, WHITE);
    c.line(104, 145, 110, 145, WHITE);
    c.line(104, 142, 107, 140, WHITE);
    c.line(107, 140, 110, 142, WHITE);
    c.ellipse(114, 144, 2, 2, Paint(LRED, BLUE));
    c.ellipse(119, 143, 3, 3, flat(BROWN));
    c.ellipse(119, 138, 2, 2, flat(BROWN));
    c.put(117, 136, flat(BROWN));
    c.put(121, 136, flat(BROWN));
    c.put(118, 138, flat(BLACK));
    c.put(120, 138, flat(BLACK));
    c.line(100, 122, 100, 146, BROWN);
    c.rect(76, 148, 124, 151, Paint(GREEN, BLACK));
    c.line(75, 147, 125, 147, WHITE);

    // The shop door, half glazed.
    c.rect(129, 121, 143, 151, flat(BLACK));
    c.rect(130, 122, 142, 151, Paint(GREEN, BLACK));
    c.rect(132, 125, 140, 137, flat(YELLOW));
    c.line(136, 125, 136, 137, BROWN);
    c.line(132, 131, 140, 131, BROWN);
    c.rect(132, 141, 140, 148, flat(GREEN));
    c.put(132, 139, flat(YELLOW));
    c.line(128, 151, 144, 151, WHITE);
}

/// The baker's: the tall house in the middle, with a bay window upstairs
/// and a striped awning, heavy with snow, over the shop.
fn bakery(c: &mut Canvas) {
    let wall = Paint(CYAN, BLACK);
    chimney(c, 155, 27, 42);
    chimney(c, 197, 27, 42);
    c.rect(149, 50, 212, 151, wall);
    side_roof(c, 149, 212, 38, 49);
    c.rect(148, 51, 213, 52, flat(LGRAY));
    c.line(148, 53, 213, 53, BLACK);
    // Corner stones up both edges.
    for y in (56..104).step_by(6) {
        c.rect(149, y, 152, y + 2, flat(CYAN));
        c.rect(209, y, 212, y + 2, flat(CYAN));
    }
    c.line(212, 54, 212, 151, BLACK);
    c.line(149, 54, 149, 151, BLACK);

    // The upstairs bay, standing out from the wall on a bracket.
    c.poly(&[(160, 81), (165, 75), (196, 75), (201, 81)], flat(WHITE));
    c.rect(162, 81, 198, 101, flat(LGRAY));
    c.line(161, 81, 199, 81, BLACK);
    for x0 in [164, 176, 188] {
        c.rect(x0 - 1, 83, x0 + 9, 100, flat(BLACK));
        c.rect(x0, 84, x0 + 8, 99, flat(YELLOW));
        c.line(x0 + 4, 84, x0 + 4, 99, BROWN);
        c.line(x0, 89, x0 + 8, 89, BROWN);
        c.line(x0, 94, x0 + 8, 94, BROWN);
    }
    c.poly(&[(170, 84), (173, 84), (170, 96)], Paint(LRED, YELLOW));
    c.poly(&[(197, 84), (193, 84), (197, 96)], Paint(LRED, YELLOW));
    c.line(161, 82, 161, 101, BLACK);
    c.line(199, 82, 199, 101, BLACK);
    c.poly(&[(162, 102), (199, 102), (192, 106), (169, 106)], flat(DGRAY));
    c.line(162, 102, 198, 102, BLACK);

    fascia(c, 151, 210, 107, Paint(RED, BLACK), "BAKER", WHITE);

    // The awning: red and grey-white stripes fanning out a little as they
    // come towards us, a scalloped edge, and snow lying on the upper part.
    for y in 118..=129 {
        let out = (y - 118) * 5 / 11;
        for x in 152 - out..=209 + out {
            // Which stripe: measured from the middle, and stretched by the
            // same amount as the awning's edge, so the stripes fan out.
            let across = (x - 180) * 30 / (30 + out);
            let red = (across + 300) / 5 % 2 == 0;
            c.put(x, y, flat(if red { RED } else { LGRAY }));
        }
    }
    for x in 147..=214 {
        let across = (x - 180) * 30 / 35;
        let red = (across + 300) / 5 % 2 == 0;
        // Scallops: each stripe ends in a rounded tab.
        let within = (across + 300) % 5;
        c.put(x, 130, flat(if red { RED } else { LGRAY }));
        if within != 0 && within != 4 {
            c.put(x, 131, flat(if red { RED } else { LGRAY }));
        }
    }
    for x in 150..=211 {
        let deep = 2 + (hash(x / 3, 118) % 3) as i32;
        for y in 117..118 + deep {
            if x >= 152 - (y - 118).max(0) * 5 / 11 && x <= 209 + (y - 118).max(0) * 5 / 11 {
                c.put(x, y, flat(WHITE));
            }
        }
    }

    // The shop window: loaves on the shelf, pies and a pudding below.
    c.rect(154, 132, 190, 147, flat(BLACK));
    c.rect(155, 133, 189, 146, flat(YELLOW));
    c.rect(155, 133, 189, 134, Paint(YELLOW, BROWN));
    c.line(155, 140, 189, 140, BROWN);
    for x in [160, 168, 180] {
        c.ellipse(x, 138, 3, 1, flat(BROWN));
        c.line(x - 2, 136, x + 2, 136, BROWN);
        c.put(x - 2, 138, flat(RED)); // the dark end of the crust
    }
    c.rect(184, 136, 187, 139, flat(WHITE));
    c.line(184, 138, 187, 138, LRED);
    c.put(185, 135, flat(LRED));
    for x in [159, 166] {
        c.ellipse(x, 145, 2, 1, Paint(BROWN, LRED));
        c.line(x - 2, 143, x + 2, 143, BROWN);
    }
    c.ellipse(178, 144, 3, 2, flat(BROWN));
    c.line(176, 142, 180, 142, WHITE);
    c.put(178, 141, flat(GREEN));
    c.put(179, 141, flat(LRED));
    c.rect(184, 143, 187, 146, Paint(BROWN, LRED));
    c.line(172, 133, 172, 146, BROWN);
    c.rect(154, 148, 190, 151, Paint(RED, BLACK));
    c.line(153, 148, 191, 148, WHITE);

    // The door.
    c.rect(194, 132, 208, 151, flat(BLACK));
    c.rect(195, 133, 207, 151, Paint(RED, BLACK));
    c.rect(197, 135, 205, 143, flat(YELLOW));
    c.line(201, 135, 201, 143, BROWN);
    c.rect(197, 146, 205, 149, flat(RED));
    c.put(197, 144, flat(YELLOW));
    c.line(193, 151, 209, 151, WHITE);
}

/// The bookshop: a brown brick gable, a bow window of small panes full of
/// books, a garland under the name board and a wreath on the red door.
fn book_shop(c: &mut Canvas) {
    let wall = Paint(BROWN, BLACK);
    c.rect(213, 84, 268, 151, wall);
    gable(c, 213, 268, 82, 58, wall);
    bricks(c, 213, 60, 268, 151, BROWN, BROWN);
    c.line(268, 84, 268, 151, BLACK);
    // The attic window in the gable.
    c.rect(235, 66, 246, 77, flat(BLACK));
    c.rect(236, 67, 245, 76, flat(YELLOW));
    c.line(240, 67, 240, 76, BROWN);
    c.line(241, 67, 241, 76, BROWN);
    c.line(236, 71, 245, 71, BROWN);
    c.rect(234, 78, 247, 79, flat(WHITE));

    fascia(c, 215, 266, 108, Paint(BLUE, BLACK), "BOOKS", YELLOW);
    // A garland in three swags, tied up with red bows.
    for i in 0..=48 {
        let x = 216 + i;
        let along = (i % 16) as f32 / 16.0;
        let y = 120 + (4.0 * along * (1.0 - along) * 3.0) as i32;
        c.rect(x, y, x, y + 1, if hash(x, 3) % 3 == 0 { flat(LGREEN) } else { flat(GREEN) });
        if hash(x, 9) % 7 == 0 {
            c.put(x, y + 1, flat(LRED));
        }
    }
    for x in [216, 232, 248, 264] {
        c.rect(x - 1, 119, x + 1, 121, flat(LRED));
        c.put(x, 120, flat(RED));
    }

    // The bow window. Each row of panes has books standing on its bar:
    // little upright blocks of colour, no two rows the same.
    c.rect(217, 125, 247, 147, flat(BLACK));
    c.rect(218, 126, 246, 146, flat(YELLOW));
    for (row, foot) in [132, 139, 146].into_iter().enumerate() {
        let mut x = 219;
        while x < 245 {
            const SPINES: [u8; 5] = [RED, BLUE, GREEN, MAGENTA, BROWN];
            let h = hash(x, row as i32 + 60);
            let wide = 1 + (h % 2) as i32;
            if h % 7 != 0 {
                c.rect(x, foot - 3 - ((h >> 4) % 2) as i32, (x + wide - 1).min(245), foot - 1, flat(SPINES[(h >> 8) as usize % 5]));
            }
            x += wide + 1;
        }
        c.line(218, foot, 246, foot, BROWN);
    }
    for x in [225, 232, 239] {
        c.line(x, 126, x, 146, BROWN);
    }
    c.rect(217, 148, 247, 151, Paint(BLUE, BLACK));
    c.line(216, 148, 248, 148, WHITE);

    // The door.
    c.rect(251, 125, 265, 151, flat(BLACK));
    c.rect(252, 126, 264, 151, flat(RED));
    c.line(252, 126, 252, 151, LRED);
    c.line(254, 140, 262, 140, BLACK);
    c.line(254, 148, 262, 148, BLACK);
    c.line(254, 140, 254, 148, BLACK);
    c.line(262, 140, 262, 148, BLACK);
    wreath(c, 258, 133);
    c.put(263, 142, flat(YELLOW));
    c.line(250, 151, 266, 151, WHITE);
}

/// Far right: the inn, plum-coloured, with a hanging sign and an archway
/// through to the yard. The arch is solid black but for one far-off light:
/// black used boldly, as the old pictures did for anything unlit.
fn inn(c: &mut Canvas) {
    let wall = Paint(MAGENTA, BLACK);
    chimney(c, 299, 44, 60);
    c.rect(269, 70, INN_END, 151, wall);
    bricks(c, 269, 72, INN_END, 151, MAGENTA, MAGENTA);
    side_roof(c, 269, INN_END, 56, 69);
    // A stone band between the floors.
    c.rect(269, 106, INN_END, 107, flat(LGRAY));
    c.line(269, 105, INN_END, 105, WHITE);
    c.line(269, 108, INN_END, 108, BLACK);
    c.line(INN_END, 70, INN_END, 151, BLACK);

    // The hanging sign on its iron bracket.
    c.line(271, 111, 294, 111, BLACK);
    c.line(271, 111, 271, 116, BLACK);
    c.line(271, 116, 276, 111, BLACK);
    c.line(275, 112, 275, 113, DGRAY);
    c.line(292, 112, 292, 113, DGRAY);
    c.rect(272, 114, 295, 124, flat(BLACK));
    c.rect(273, 115, 294, 123, flat(BROWN));
    c.text(275, 116, "INN", YELLOW, 1);
    c.line(272, 113, 295, 113, WHITE);

    // The ground floor window, with green shutters.
    c.rect(274, 128, 292, 146, flat(BLACK));
    c.rect(278, 129, 288, 145, flat(YELLOW));
    c.line(283, 129, 283, 145, BROWN);
    c.line(278, 134, 288, 134, BROWN);
    c.line(278, 140, 288, 140, BROWN);
    c.poly(&[(278, 129), (282, 129), (278, 138)], Paint(LRED, YELLOW));
    c.poly(&[(289, 129), (285, 129), (289, 138)], Paint(LRED, YELLOW));
    for x in [275, 289] {
        c.rect(x, 129, x + 2, 145, flat(GREEN));
        c.line(x + 1, 131, x + 1, 143, BLACK);
    }
    c.rect(273, 147, 293, 148, flat(WHITE));
    c.line(273, 149, 293, 149, BLACK);

    // The archway.
    c.ellipse(307, 130, 10, 10, flat(LGRAY));
    c.rect(297, 130, 317, 151, flat(LGRAY));
    c.ellipse(307, 130, 8, 8, flat(BLACK));
    c.rect(299, 130, 315, 151, flat(BLACK));
    c.rect(306, 119, 308, 121, flat(WHITE)); // keystone, snow-capped
    c.rect(306, 139, 307, 141, flat(YELLOW));
    c.put(305, 143, flat(BROWN));
    c.put(308, 143, flat(BROWN));
    c.line(301, 150, 313, 150, DGRAY);
}

/// The pavement, the kerb and the road.
///
/// `spills`, `drifts` and `lamps` are those of the wing buildings; the five
/// buildings' own are written out here.
fn ground(c: &mut Canvas, s: i32, spills: &[(i32, i32)], drifts: &[i32], lamps: &[i32]) {
    let (left, right, w) = (c.left(), c.right(), c.w);
    // ---- Pavement: deep, clean snow -----------------------------------------
    c.rect(left, PAVE, right, KERB - 1, flat(WHITE));
    // Lamplight from the shop windows lies across it.
    spill(c, 33, 61);
    spill(c, 77, 123);
    spill(c, 132, 140);
    spill(c, 155, 189);
    spill(c, 197, 205);
    spill(c, 218, 246);
    spill(c, 278, 288);
    for &(x0, x1) in spills {
        spill(c, x0, x1);
    }
    // A pool of light at the foot of each gas lamp.
    for &x in LAMPS.iter().chain(lamps) {
        c.ellipse(x, 160, 15, 3, Paint(WHITE, YELLOW));
    }
    // Small drifts blown against the foot of the walls.
    for &x in [27, 70, 126, 149, 192, 213, 249, 269, 295].iter().chain(drifts) {
        c.ellipse(x, PAVE, 4, 2, flat(WHITE));
    }
    // Hollows in the snow: short dashes of blue shadow. The first 14 are
    // the old picture's, in its 320 columns; a wider picture has more in
    // proportion, out in its wings.
    for i in 0..14 * w / W {
        let x = if i < 14 { (hash(i, s ^ 70) % W as u32) as i32 } else { wing_column(left, w, hash(i, s ^ 70)) };
        let y = PAVE + 3 + (hash(i, s ^ 71) % 8) as i32;
        hollow(c, x, y, 6 + (hash(i, s ^ 72) % 6) as i32);
    }
    // Footprints from the toy shop door towards the singers.
    for i in 0..13 {
        let x = 136 + i * 6;
        let y = 157 + (i % 2) * 2 + i / 5;
        c.line(x, y, x + 1, y, LGRAY);
    }

    // ---- Kerb ---------------------------------------------------------------
    c.rect(left, KERB, right, KERB, flat(LGRAY));
    c.rect(left, KERB + 1, right, KERB + 1, flat(DGRAY));
    for x in (left.div_euclid(16) * 16..=right).step_by(16) {
        c.put(x, KERB, flat(DGRAY)); // joints between the kerb stones
    }
    // Snow lapping over the kerb in places: rightwards from the left of the
    // old picture, then leftwards from there.
    let mut x = (hash(s, 80) % 9) as i32;
    while x <= right {
        let len = 3 + (hash(x, 81) % 9) as i32;
        c.rect(x, KERB, x + len, KERB + 1, flat(WHITE));
        x += len + 5 + (hash(x, 82) % 14) as i32;
    }
    let mut x = (hash(s, 80) % 9) as i32;
    while x > left {
        let len = 3 + (hash(x, 83) % 9) as i32;
        x -= len + 5 + (hash(x, 84) % 14) as i32;
        c.rect(x, KERB, x + len, KERB + 1, flat(WHITE));
    }

    // ---- Road ---------------------------------------------------------------
    // Cobbles everywhere underneath, snow over them, and the cobbles showing
    // again along three ruts where cart wheels have worn the snow away. A
    // rut is a wavy line with a width that swells and shrinks along its
    // length (where the width drops below nothing the snow has closed over
    // it); a cell is bare if it is nearer the line than that width, give or
    // take a little scramble so the edge is ragged.
    let bottom = c.bottom();
    for y in ROAD..=bottom {
        for x in left..=right {
            let fx = x as f32;
            let rut = |mid: f32, wave: f32, wide: f32, swell: f32, a: f32, b: f32| {
                (y as f32 - (mid + wave * (fx * a).sin())).abs() - (wide + swell * (fx * b + mid).sin())
            };
            // The nearest rut to the kerb is the faintest, and is kept
            // clear of where the singers stand so their feet are on snow.
            let by_singers = if (204..272).contains(&x) { 9.0 } else { 0.0 };
            // (The last two are further down the road than the old picture
            // went: only a tall screen shows them.)
            let d = rut(187.5, 1.2, 1.9, 1.3, 0.045, 0.1)
                .min(rut(196.0, 1.2, 2.0, 1.3, 0.04, 0.085))
                .min(rut(213.0, 1.4, 2.2, 1.4, 0.038, 0.08))
                .min(rut(225.5, 1.4, 2.4, 1.4, 0.035, 0.075))
                .min(rut(174.5, 1.0, 0.3, 1.7, 0.05, 0.07) + by_singers);
            // The scramble only decides bare or not; the blue-shadowed rim
            // of the snow is measured without it, so it stays a neat line.
            let p = if d + (hash01(x, y) - 0.5) * 0.9 < 0.0 {
                cobble(x, y)
            } else if d < 0.7 {
                Paint(WHITE, LBLUE)
            } else {
                flat(WHITE)
            };
            c.put(x, y, p);
        }
    }
    for i in 0..16 * w / W {
        let x = if i < 16 { (hash(i, s ^ 90) % W as u32) as i32 } else { wing_column(left, w, hash(i, s ^ 90)) };
        let y = ROAD + 1 + (hash(i, s ^ 91) % 32) as i32;
        hollow(c, x, y, 7 + (hash(i, s ^ 92) % 8) as i32);
    }

    // ---- The near side of the street, on a tall screen ----------------------
    if bottom > H + 30 {
        // The near kerb and pavement, and more hollows in the snow.
        let kerb = bottom - 27;
        c.rect(left, kerb, right, kerb, flat(LGRAY));
        c.rect(left, kerb + 1, right, kerb + 1, flat(DGRAY));
        c.rect(left, kerb + 2, right, bottom, flat(WHITE));
        for x in (left.div_euclid(16) * 16..=right).step_by(16) {
            c.put(x + 5, kerb, flat(DGRAY));
        }
        let mut x = left + (hash(s, 85) % 9) as i32;
        while x <= right {
            let len = 3 + (hash(x, 86) % 9) as i32;
            c.rect(x, kerb - 1, x + len, kerb, flat(WHITE));
            x += len + 5 + (hash(x, 87) % 14) as i32;
        }
        for i in 0..14 {
            let x = left + (hash(i, s ^ 95) % w as u32) as i32;
            let y = H + 2 + (hash(i, s ^ 96) % (kerb - H - 4) as u32) as i32;
            hollow(c, x, y, 7 + (hash(i, s ^ 97) % 8) as i32);
        }
        // Iron railings along the bottom of the picture, which we are
        // looking over: black uprights with a spear point and a cap of
        // snow on each, and snow lying along the two rails.
        let rail = bottom - 20;
        c.rect(left, rail, right, rail + 1, flat(BLACK));
        c.rect(left, bottom - 4, right, bottom - 3, flat(BLACK));
        for x in left..=right {
            if hash(x / 2, 88) % 4 != 0 {
                c.put(x, rail - 1, flat(WHITE));
            }
            if hash(x / 2, 89) % 3 == 0 {
                c.put(x, bottom - 5, flat(WHITE));
            }
        }
        for x in (left.div_euclid(9) * 9..=right).step_by(9) {
            c.rect(x, rail - 7, x + 1, bottom, flat(BLACK));
            c.put(x, rail - 9, flat(BLACK));
            c.rect(x, rail - 8, x + 1, rail - 8, flat(BLACK));
            c.rect(x, rail - 10, x + 1, rail - 10, flat(WHITE));
        }
    }
}

/// A hollow in lying snow: a short streak of blue shadow, dithered, drawn
/// only where every cell of it is clean white snow, so it never crosses a
/// footprint, a pool of lamplight or the cobbles.
fn hollow(c: &mut Canvas, x: i32, y: i32, len: i32) {
    if (-1..=len).all(|i| c.get(x + i, y) == WHITE && c.get(x + i, y - 1) == WHITE && c.get(x + i, y + 1) == WHITE) {
        c.rect(x, y, x + len - 1, y, Paint(WHITE, LBLUE));
    }
}

/// The paint of the cobbled road at a cell: stones seven cells wide and four
/// tall in staggered rows, black between them, each stone one of three
/// greys chosen by a scramble of which stone it is.
fn cobble(x: i32, y: i32) -> Paint {
    let row = (y - ROAD) / 4;
    let sx = x + (row % 2) * 3;
    // (`rem_euclid` and `div_euclid`, so the stones carry on evenly to the
    // left of x = 0, where plain `%` and `/` would turn round.)
    if (y - ROAD) % 4 == 3 || sx.rem_euclid(7) == 6 {
        return flat(BLACK);
    }
    match hash(sx.div_euclid(7), row) % 4 {
        0 => flat(LGRAY),
        1 => flat(DGRAY),
        _ => Paint(LGRAY, DGRAY),
    }
}

/// A red pillar box on the pavement, with a cap of snow.
fn pillar_box(c: &mut Canvas, x: i32) {
    c.ellipse(x + 6, 162, 6, 1, Paint(LBLUE, WHITE)); // its shadow
    c.rect(x - 4, 148, x + 4, 162, flat(BLACK));
    c.rect(x - 3, 149, x + 3, 161, flat(RED));
    c.line(x - 3, 149, x - 3, 161, LRED);
    c.rect(x - 4, 146, x + 4, 148, flat(RED));
    c.line(x - 5, 148, x + 5, 148, BLACK);
    c.ellipse(x, 145, 4, 1, flat(WHITE));
    c.line(x - 2, 143, x + 2, 143, WHITE);
    c.line(x - 2, 151, x + 2, 151, BLACK); // the slot
    c.rect(x - 1, 154, x + 1, 156, flat(WHITE)); // the notice of collections
    c.rect(x - 4, 161, x + 4, 162, flat(BLACK));
}

/// Three carol singers at the kerb under the right-hand lamp: a man in a
/// top hat, a woman in a bonnet and cape, and a child. They are seen from
/// behind the lamp's light, so they are dark shapes with a few touches of
/// colour (a scarf, a cape, a hat) and white song sheets. No faces: at this
/// size a face is two cells, and looks better left to the imagination.
fn singers(c: &mut Canvas) {
    let f = 180; // the row their feet are on
    for x in [224, 237, 252] {
        c.ellipse(x + 6, f + 1, 7, 1, Paint(LBLUE, WHITE)); // shadows, away from the lamp
    }

    // The man: top hat, long coat, red scarf.
    let x = 224;
    c.rect(x - 2, f - 29, x + 2, f - 24, flat(BLACK));
    c.line(x - 4, f - 23, x + 4, f - 23, BLACK);
    c.line(x - 2, f - 25, x + 2, f - 25, DGRAY); // hat band
    c.ellipse(x, f - 21, 2, 2, flat(BLACK));
    c.poly(&[(x - 4, f - 17), (x + 5, f - 17), (x + 7, f - 4), (x - 6, f - 4)], flat(BLACK));
    c.rect(x - 3, f - 19, x + 3, f - 18, flat(LRED));
    c.rect(x + 2, f - 18, x + 3, f - 12, flat(LRED));
    c.rect(x - 3, f - 4, x - 1, f, flat(BLACK));
    c.rect(x + 1, f - 4, x + 3, f, flat(BLACK));
    c.rect(x - 3, f - 14, x, f - 11, flat(WHITE));
    c.line(x - 5, f - 10, x, f - 10, DGRAY); // his arm, holding the sheet

    // The woman: bonnet, red cape, bell of a skirt.
    let x = 237;
    c.ellipse(x, f - 21, 3, 3, flat(BLACK));
    c.line(x - 3, f - 20, x + 3, f - 20, LMAGENTA); // ribbon
    c.poly(&[(x - 4, f - 9), (x + 5, f - 9), (x + 9, f + 1), (x - 8, f + 1)], flat(BLACK));
    c.poly(&[(x, f - 19), (x + 1, f - 19), (x + 7, f - 10), (x - 6, f - 10)], flat(RED));
    c.line(x - 5, f - 11, x + 5, f - 11, LRED);
    c.rect(x - 2, f - 14, x + 1, f - 11, flat(WHITE));
    c.line(x - 7, f - 1, x + 7, f - 1, DGRAY); // hem

    // The child: woolly hat, green coat, yellow scarf.
    let x = 252;
    c.ellipse(x, f - 14, 2, 2, flat(BLACK));
    c.rect(x - 2, f - 17, x + 2, f - 15, flat(LRED));
    c.put(x, f - 18, flat(LRED));
    c.poly(&[(x - 3, f - 11), (x + 4, f - 11), (x + 5, f - 3), (x - 4, f - 3)], flat(GREEN));
    c.line(x - 2, f - 11, x + 2, f - 11, YELLOW);
    c.rect(x + 2, f - 11, x + 2, f - 7, flat(YELLOW));
    c.rect(x - 2, f - 3, x - 1, f, flat(BLACK));
    c.rect(x + 1, f - 3, x + 2, f, flat(BLACK));
    c.rect(x - 2, f - 8, x, f - 6, flat(WHITE));
}

// ---------------------------------------------------------------------------
// The wings: the street beyond the old picture's edges
// ---------------------------------------------------------------------------

/// One building of a wing: where it stands, and its number along the
/// street (-1, -2, ... going left from the town house; 1, 2, ... going right
/// from the inn). Everything else about it follows from the number.
struct Plot {
    x0: i32,
    x1: i32,
    n: i32,
    /// Which of `WALLS` it is built of.
    wall: usize,
}

/// The wall materials a wing building can have: the two colours of its
/// dither, and the colour of the bricks picked out on it. Two the same is
/// flat dark stone, which gets black joints in place of bricks.
const WALLS: [(Paint, u8); 7] = [
    (Paint(RED, BLACK), RED),
    (Paint(BROWN, BLACK), BROWN),
    (Paint(CYAN, BLACK), CYAN),
    (Paint(MAGENTA, BLACK), MAGENTA),
    (Paint(GREEN, BLACK), GREEN),
    (Paint(DGRAY, DGRAY), DGRAY),
    (Paint(LGRAY, DGRAY), LGRAY),
];

/// The three builds of house in the wings.
#[derive(Clone, Copy, PartialEq)]
enum Build {
    /// Three floors under a roof seen side-on, like the baker's.
    Tall,
    /// Two floors under a roof seen side-on, like the inn.
    Low,
    /// Two floors and an attic, gable to the street, like the bookshop.
    Gabled,
}

impl Plot {
    /// A choice this building makes: a number below `of`, settled by which
    /// building it is and which question (`about`) is being asked.
    fn pick(&self, about: i32, of: u32) -> i32 {
        (hash(self.n, about) % of) as i32
    }

    fn build(&self) -> Build {
        [Build::Tall, Build::Low, Build::Gabled][self.pick(102, 3) as usize]
    }

    /// The row of the eaves: the last row of roof above the wall.
    fn eave(&self) -> i32 {
        match self.build() {
            Build::Tall => 47 + self.pick(104, 2) * 2,
            Build::Low => 66 + self.pick(104, 3) * 4,
            Build::Gabled => 72 + self.pick(104, 3) * 4,
        }
    }

    /// The highest row of the roof (its ridge, or the point of its gable).
    fn roof_top(&self) -> i32 {
        match self.build() {
            Build::Tall => self.eave() - 11,
            Build::Low => self.eave() - 13,
            Build::Gabled => self.eave() - (self.x1 - self.x0 + 1) * 9 / 20,
        }
    }
}

/// The buildings and gas lamps beyond the old picture, as far as the canvas
/// goes each way.
struct Wings {
    plots: Vec<Plot>,
    lamps: Vec<i32>,
}

impl Wings {
    /// Lay out the street from x = `left` to x = `right`. In a canvas of the
    /// old width there is nothing to lay out.
    fn new(left: i32, right: i32) -> Wings {
        let mut wings = Wings { plots: Vec::new(), lamps: Vec::new() };
        // `side` is +1 for the wing to the right of the inn and -1 for the
        // one to the left of the town house. `edge` is the first free column
        // and `lamp` where the last gas lamp on that side stands; `wall` is
        // what the last two buildings that way are made of, so that no
        // building matches its neighbour or its neighbour's neighbour (the
        // inn is plum brick and the bookshop brown; the town house is red
        // and the toy shop grey stone).
        for (side, mut edge, mut lamp, mut wall) in [(1, INN_END + 1, LAMPS[1], [3usize, 1]), (-1, -1, LAMPS[0], [0usize, 5])] {
            let mut n = side;
            while (side > 0 && edge <= right) || (side < 0 && edge >= left) {
                let width = 54 + (hash(n, 100) % 26) as i32;
                let mut kind = (hash(n, 101) % WALLS.len() as u32) as usize;
                while wall.contains(&kind) {
                    kind = (kind + 1) % WALLS.len();
                }
                let (x0, x1) = if side > 0 { (edge, edge + width - 1) } else { (edge - width + 1, edge) };
                // A lamp where this building meets the one before it, if the
                // last lamp is far enough back down the street. Never at the
                // joint with the old picture itself: its glow would reach in
                // over the edge, and the middle must look the same on every
                // screen.
                let joint = if side > 0 { x0 } else { x1 };
                let clear_of_middle = joint < -24 || joint > INN_END + 24;
                if clear_of_middle && (joint - lamp).abs() >= 110 && joint - 8 >= left && joint + 8 <= right {
                    wings.lamps.push(joint);
                    lamp = joint;
                }
                wings.plots.push(Plot { x0, x1, n, wall: kind });
                edge += side * width;
                wall = [kind, wall[0]];
                n += side;
            }
        }
        wings
    }
}

/// What the wing buildings add to the picture's lists as they are drawn.
#[derive(Default)]
struct Made {
    windows: Vec<(i32, i32, i32, i32)>,
    smoke: Vec<(i32, i32)>,
    /// Lit glass on the ground floor: the columns it spans.
    spills: Vec<(i32, i32)>,
    /// Where a small drift lies against the foot of a wall.
    drifts: Vec<i32>,
}

/// The trades of the wing shops, in the order they come along the street,
/// and what each has in its window.
const TRADES: [(&str, Goods); 8] = [
    ("SWEETS", Goods::Jars),
    ("CLOCKS", Goods::Clocks),
    ("HATS", Goods::Hats),
    ("TEAS", Goods::Tins),
    ("DRAPER", Goods::Cloth),
    ("GROCER", Goods::Tins),
    ("CHEMIST", Goods::Jars),
    ("TAILOR", Goods::Cloth),
];

/// The paint of a shop's name board and woodwork, and its lettering.
const BOARDS: [(Paint, u8); 5] = [
    (Paint(BLUE, BLACK), YELLOW),
    (Paint(RED, BLACK), WHITE),
    (Paint(GREEN, BLACK), YELLOW),
    (Paint(MAGENTA, BLACK), WHITE),
    (Paint(BROWN, BLACK), YELLOW),
];

#[derive(Clone, Copy)]
enum Goods {
    Jars,
    Clocks,
    Hats,
    Tins,
    Cloth,
}

/// One building of a wing, whole: chimney, walls, roof, and a shop or a
/// front door at street level. Its upstairs windows are not drawn here but
/// added to `made.windows`, so that they are lit, darkened and animated
/// along with all the others.
fn wing_building(c: &mut Canvas, p: &Plot, made: &mut Made) {
    let (x0, x1, w) = (p.x0, p.x1, p.x1 - p.x0 + 1);
    let (wall, mark) = WALLS[p.wall];
    let stone = wall.0 == wall.1;
    let (build, eave, top) = (p.build(), p.eave(), p.roof_top());
    let mid = (x0 + x1) / 2;

    // ---- Chimney, wall and roof ---------------------------------------------
    // The chimney goes first, so that the roof is drawn across its foot.
    let stack = match build {
        Build::Gabled => {
            // Two thirds of the way across, standing on the right-hand slope.
            let x = x0 + w * 2 / 3;
            let slope = top + (x - mid) * (eave - top) / (w / 2);
            (x, slope - 20, slope + 3)
        }
        _ => (if p.pick(105, 2) == 0 { x0 + 6 } else { x1 - 14 }, top - 11, top + 4),
    };
    chimney(c, stack.0, stack.1, stack.2);
    if p.pick(106, 2) == 0 {
        made.smoke.push((stack.0 + 4, stack.1 - 7));
    }
    let wall_top = if build == Build::Gabled { eave + 2 } else { eave + 1 };
    c.rect(x0, wall_top, x1, 151, wall);
    match build {
        Build::Gabled => gable(c, x0, x1, eave, top, wall),
        _ => side_roof(c, x0, x1, top, eave),
    }
    if stone {
        // Black joints in staggered courses, as on the toy shop.
        for (row, y) in (wall_top + 2..104).step_by(6).enumerate() {
            c.line(x0, y, x1, y, BLACK);
            for x in (x0 + 2 + (row as i32 % 2) * 7..x1).step_by(14) {
                c.line(x, y, x, (y + 6).min(104), BLACK);
            }
        }
    } else {
        bricks(c, x0, top + 2, x1, 151, mark, mark);
    }
    if build == Build::Tall {
        // A stone ledge under the eaves.
        c.rect(x0, eave + 2, x1, eave + 3, flat(LGRAY));
        c.line(x0, eave + 4, x1, eave + 4, BLACK);
    }
    c.line(x1, wall_top, x1, 151, BLACK);
    made.drifts.push(x0);

    // ---- Upstairs -----------------------------------------------------------
    // Two or three windows to a floor, evenly spaced. A tall house has two
    // floors of them. All must end by row 99, to leave the sill clear of
    // the band or name board below.
    let count = if w >= 66 { 3 } else { 2 };
    let gap = (w - count * 13) / (count + 1);
    let floors: &[(i32, i32)] = match build {
        Build::Tall => &[(eave + 9, eave + 25), (eave + 35, eave + 51)],
        Build::Low => &[(eave + 9, eave + 27)],
        Build::Gabled => &[(eave + 8, eave + 26)],
    };
    for &(y0, y1) in floors {
        for i in 0..count {
            let x = x0 + gap * (i + 1) + 13 * i;
            made.windows.push((x, y0, x + 12, y1.min(99)));
        }
    }
    if build == Build::Gabled && eave - top >= 26 {
        // A round attic window in the gable, as on the town house.
        let y = eave - 15;
        c.ellipse(mid, y, 5, 5, flat(BLACK));
        c.ellipse(mid, y, 4, 4, flat(if p.pick(108, 3) == 0 { BLACK } else { YELLOW }));
        c.line(mid, y - 4, mid, y + 4, BROWN);
        c.line(mid - 4, y, mid + 4, y, BROWN);
        c.line(mid - 3, y + 6, mid + 3, y + 6, WHITE);
    }

    // ---- Street level -------------------------------------------------------
    // Two in three are shops. The door is at one end or the other.
    let door_right = p.pick(107, 2) == 0;
    if p.pick(103, 3) != 0 {
        let (word, goods) = TRADES[(p.n * 3).rem_euclid(TRADES.len() as i32) as usize];
        let (board, ink) = BOARDS[(p.n * 2 + p.pick(109, 2)).rem_euclid(BOARDS.len() as i32) as usize];
        shop_front(c, x0, x1, door_right, word, goods, board, ink, p.n, made);
    } else {
        house_front(c, x0, x1, door_right, p.n, made);
    }
}

/// A shop at street level: name board, pilasters, a display window full of
/// `goods`, and a half-glazed door.
#[allow(clippy::too_many_arguments)]
fn shop_front(
    c: &mut Canvas,
    x0: i32,
    x1: i32,
    door_right: bool,
    word: &str,
    goods: Goods,
    board: Paint,
    ink: u8,
    n: i32,
    made: &mut Made,
) {
    fascia(c, x0 + 2, x1 - 3, 108, board, word, ink);
    for x in [x0 + 1, x1 - 4] {
        c.rect(x, 120, x + 2, 151, flat(LGRAY));
        c.line(x + 2, 120, x + 2, 151, BLACK);
    }

    // The display window: two shelves of goods behind the glass.
    let (wx0, wx1) = if door_right { (x0 + 6, x1 - 25) } else { (x0 + 24, x1 - 7) };
    c.rect(wx0, 121, wx1, 147, flat(BLACK));
    c.rect(wx0 + 1, 122, wx1 - 1, 146, flat(YELLOW));
    c.rect(wx0 + 1, 122, wx1 - 1, 123, Paint(YELLOW, BROWN));
    c.line(wx0 + 1, 134, wx1 - 1, 134, BROWN);
    for (shelf, foot) in [134, 147].into_iter().enumerate() {
        stock(c, goods, wx0 + 3, wx1 - 3, foot, n * 8 + shelf as i32);
    }
    c.line((wx0 + wx1) / 2, 122, (wx0 + wx1) / 2, 146, BROWN);
    c.rect(wx0, 148, wx1, 151, board);
    c.line(wx0 - 1, 147, wx1 + 1, 147, WHITE);
    made.spills.push((wx0 + 1, wx1 - 1));

    // The door, half glazed, painted like the name board.
    let dx = if door_right { x1 - 20 } else { x0 + 5 };
    c.rect(dx, 121, dx + 14, 151, flat(BLACK));
    c.rect(dx + 1, 122, dx + 13, 151, board);
    c.rect(dx + 3, 125, dx + 11, 137, flat(YELLOW));
    c.line(dx + 7, 125, dx + 7, 137, BROWN);
    c.line(dx + 3, 131, dx + 11, 131, BROWN);
    c.rect(dx + 3, 141, dx + 11, 148, flat(board.0));
    c.put(dx + 3, 139, flat(YELLOW));
    c.line(dx - 1, 151, dx + 15, 151, WHITE);
    made.spills.push((dx + 3, dx + 11));
}

/// A row of goods standing on a shelf: from column `x0` to `x1`, their feet
/// on the row above `foot`. `key` makes each shelf's row its own.
fn stock(c: &mut Canvas, goods: Goods, x0: i32, x1: i32, foot: i32, key: i32) {
    const BRIGHT: [u8; 5] = [LRED, LGREEN, LCYAN, LMAGENTA, WHITE];
    const DEEP: [u8; 5] = [RED, BLUE, GREEN, MAGENTA, BROWN];
    let f = foot - 1;
    let mut x = x0;
    let mut i = 0;
    loop {
        let h = hash(i, key + 200);
        let (bright, deep) = (BRIGHT[h as usize % 5], DEEP[(h >> 4) as usize % 5]);
        // How wide this thing is; stop when the next will not fit.
        let wide = match goods {
            Goods::Jars => 5,
            Goods::Clocks => 9,
            Goods::Hats => 7,
            Goods::Tins => 5,
            Goods::Cloth => 8,
        };
        if x + wide - 1 > x1 {
            break;
        }
        match goods {
            // A glass jar of something bright, with a lid.
            Goods::Jars => {
                c.rect(x, f - 5, x + 4, f, Paint(bright, deep));
                c.line(x, f - 6, x + 4, f - 6, BROWN);
                c.put(x + 1, f - 4, flat(WHITE));
            }
            // A clock: a brown case, a white face, two hands.
            Goods::Clocks => {
                c.ellipse(x + 4, f - 4, 4, 4, flat(BROWN));
                c.ellipse(x + 4, f - 4, 3, 3, flat(WHITE));
                c.line(x + 4, f - 4, x + 4, f - 6, BLACK);
                c.line(x + 4, f - 4, x + 5 + (h >> 8) as i32 % 2, f - 3 - (h >> 9) as i32 % 2, BLACK);
            }
            // A hat on a stand: black, with a coloured band.
            Goods::Hats => {
                c.line(x + 3, f - 2, x + 3, f, BROWN);
                c.rect(x + 1, f - 8, x + 5, f - 4, flat(BLACK));
                c.line(x, f - 3, x + 6, f - 3, BLACK);
                c.line(x + 1, f - 4, x + 5, f - 4, deep);
            }
            // A tin with a white label.
            Goods::Tins => {
                let tall = 5 + (h >> 8) as i32 % 3;
                c.rect(x, f - tall, x + 4, f, flat(deep));
                c.rect(x + 1, f - tall + 2, x + 3, f - tall + 3, flat(WHITE));
            }
            // Two bolts of cloth, one on the other.
            Goods::Cloth => {
                c.rect(x, f - 3, x + 7, f, flat(deep));
                c.line(x, f - 3, x + 7, f - 3, bright);
                c.rect(x + 1, f - 7, x + 6, f - 4, flat(DEEP[(h >> 12) as usize % 5]));
                c.put(x + 7, f - 1, flat(BLACK));
            }
        }
        x += wide + 2 + (h >> 16) as i32 % 2;
        i += 1;
    }
}

/// A private house at street level: a stone band, a front door under a
/// fanlight with a wreath on it, and one or two windows.
fn house_front(c: &mut Canvas, x0: i32, x1: i32, door_right: bool, n: i32, made: &mut Made) {
    c.rect(x0, 106, x1 - 1, 107, flat(LGRAY));
    c.line(x0, 105, x1 - 1, 105, WHITE);
    c.line(x0, 108, x1 - 1, 108, BLACK);

    // The front door, as the town house's, in one of four colours.
    const DOORS: [(u8, u8); 4] = [(BLUE, LBLUE), (GREEN, LGREEN), (RED, LRED), (BROWN, YELLOW)];
    let (paint, edge) = DOORS[n.rem_euclid(4) as usize];
    let cx = if door_right { x1 - 15 } else { x0 + 14 };
    c.ellipse(cx, 121, 8, 6, flat(BLACK));
    c.ellipse(cx, 121, 6, 4, flat(YELLOW));
    c.line(cx, 117, cx, 121, BROWN);
    c.line(cx - 4, 118, cx - 1, 121, BROWN);
    c.line(cx + 4, 118, cx + 1, 121, BROWN);
    c.rect(cx - 8, 122, cx + 8, 151, flat(BLACK));
    c.rect(cx - 6, 123, cx + 6, 151, flat(paint));
    c.line(cx - 6, 123, cx - 6, 151, edge);
    for (y0, y1) in [(125, 136), (139, 148)] {
        c.line(cx - 4, y0, cx + 4, y0, BLACK);
        c.line(cx - 4, y1, cx + 4, y1, BLACK);
        c.line(cx - 4, y0, cx - 4, y1, BLACK);
        c.line(cx + 4, y0, cx + 4, y1, BLACK);
    }
    wreath(c, cx, 130);
    c.put(cx + 5, 138, flat(YELLOW));
    c.rect(cx - 10, 149, cx + 10, 151, flat(LGRAY));
    c.line(cx - 10, 148, cx + 10, 148, WHITE);
    c.line(cx - 10, 150, cx + 10, 150, DGRAY);

    // The windows share out the rest of the front.
    let (from, to) = if door_right { (x0 + 6, x1 - 30) } else { (x0 + 29, x1 - 7) };
    let count = if to - from + 1 >= 44 { 2 } else { 1 };
    let gap = (to - from + 1 - count * 15) / (count + 1);
    for i in 0..count {
        let x = from + gap * (i + 1) + 15 * i;
        made.windows.push((x, 121, x + 14, 141));
    }
}

// ---------------------------------------------------------------------------
// An easter egg: the police box
// ---------------------------------------------------------------------------

/// The street's easter egg (see `egg` in ega.rs for how often it turns up).
/// About three showings of the street in ten, a blue police box fades into
/// being on the pavement at one far edge of the picture, its lamp flashing;
/// stands there a while; and fades out again. Nothing else in the scene
/// takes any notice.
struct PoliceBox {
    /// Its left column.
    x: i32,
    /// Seconds into the scene at which it starts to appear.
    arrives: f32,
}

/// Seconds it takes to fade in (and, later, to fade out), and seconds it
/// stands there solid in between. All of it fits inside the shortest the
/// street is ever shown, 29 seconds with its carol.
const BOX_FADE: f32 = 4.0;
const BOX_STAY: f32 = 8.0;

/// The box is 13 cells wide and 31 tall, its base on this row of pavement.
const BOX_FOOT: i32 = 161;

impl PoliceBox {
    /// Whether the box turns up in this showing (`seed`), and if so where
    /// and when: at the left or the right edge of a picture that runs from
    /// column `left` to `right`, between five and nine seconds in.
    fn for_showing(seed: i32, left: i32, right: i32) -> Option<PoliceBox> {
        if !egg(seed, 771) {
            return None;
        }
        let x = if hash(seed, 772) % 2 == 0 { left + 6 } else { right - 18 };
        Some(PoliceBox { x, arrives: 5.0 + hash01(seed, 773) * 4.0 })
    }

    /// How solid the box is, `t` seconds into the scene: 0 (not there) to 4
    /// (all there). It does not simply fade up. It comes and goes in waves,
    /// each stronger than the last, three of them in the four seconds, and
    /// leaves the same way; time is stepped six times a second.
    fn solid(&self, t: f32) -> i32 {
        let since = (tick(t, 6.0) as f32 / 6.0) - self.arrives;
        let wave = |along: f32| {
            // `along` runs from 0 to 1 over a fade.
            let swell = along + 0.22 * (along * 3.0 * std::f32::consts::TAU).sin() * (1.0 - along);
            (swell * 4.0).round().clamp(0.0, 4.0) as i32
        };
        if since < 0.0 {
            0
        } else if since < BOX_FADE {
            wave(since / BOX_FADE)
        } else if since < BOX_FADE + BOX_STAY {
            4
        } else if since < 2.0 * BOX_FADE + BOX_STAY {
            wave(1.0 - (since - BOX_FADE - BOX_STAY) / BOX_FADE)
        } else {
            0
        }
    }

    /// Is the lamp on top alight? It flashes, about twice a second, while
    /// the box is coming or going, and is dark while it stands.
    fn flashing(&self, t: f32) -> bool {
        let solid = self.solid(t);
        solid > 0 && !(self.arrives + BOX_FADE..self.arrives + BOX_FADE + BOX_STAY).contains(&t) && tick(t, 4.0) % 2 == 0
    }

    fn draw(&self, c: &mut Canvas, t: f32) {
        police_box(c, self.x, self.solid(t), self.flashing(t));
    }
}

/// The police box, its left column at `x`, as solid as `solid` says (0 to
/// 4). There is no half-transparent blue among the 16 colours, so a box
/// that is part of the way here is drawn with only some of its cells: one
/// in four, then two, then three, in a fixed pattern, with the street
/// showing between them. That is the dithering every picture here is
/// shaded with, used for see-through.
fn police_box(c: &mut Canvas, x: i32, solid: i32, lamp: bool) {
    if solid <= 0 {
        return;
    }
    // The pattern: within every two-by-two block the four cells come in
    // one at a time, in this order.
    let here = |px: i32, py: i32| [[0, 2], [3, 1]][(py & 1) as usize][(px & 1) as usize] < solid;
    let mut rect = |x0: i32, y0: i32, x1: i32, y1: i32, p: Paint| {
        for py in y0..=y1 {
            for px in x0..=x1 {
                if here(px, py) {
                    c.put(px, py, p);
                }
            }
        }
    };
    let top = BOX_FOOT - 30;
    // Its shadow on the snow, and the plinth it stands on.
    rect(x + 2, BOX_FOOT + 1, x + 18, BOX_FOOT + 1, Paint(LBLUE, WHITE));
    rect(x - 1, BOX_FOOT - 1, x + 13, BOX_FOOT, flat(BLACK));
    rect(x - 1, BOX_FOOT - 1, x + 13, BOX_FOOT - 1, flat(BLUE));
    // The body: a black edge all round, then blue, lit down its left side.
    rect(x - 1, top + 6, x + 13, BOX_FOOT - 2, flat(BLACK));
    rect(x, top + 7, x + 12, BOX_FOOT - 2, flat(BLUE));
    rect(x, top + 7, x, BOX_FOOT - 2, flat(LBLUE));
    // The two doors, and on each a window over three sunk panels.
    rect(x + 6, top + 11, x + 6, BOX_FOOT - 2, flat(BLACK));
    for door in [x + 2, x + 8] {
        rect(door, top + 12, door + 2, top + 15, flat(WHITE));
        rect(door + 1, top + 12, door + 1, top + 15, flat(LCYAN));
        for panel in [top + 17, top + 21, top + 25] {
            rect(door, panel, door + 2, panel + 2, Paint(BLUE, BLACK));
        }
    }
    // The notice on the left-hand door.
    rect(x + 2, top + 17, x + 4, top + 19, flat(WHITE));
    rect(x + 3, top + 18, x + 3, top + 18, flat(LGRAY));
    // The sign across the top: white letters, far too small to read, on
    // black.
    rect(x, top + 8, x + 12, top + 10, flat(BLACK));
    for letter in [x + 1, x + 2, x + 4, x + 5, x + 7, x + 8, x + 10, x + 11] {
        rect(letter, top + 9, letter, top + 9, flat(WHITE));
    }
    // The stepped roof, and the lamp.
    rect(x, top + 5, x + 12, top + 6, flat(BLUE));
    rect(x - 1, top + 4, x + 13, top + 4, flat(BLACK));
    rect(x + 1, top + 3, x + 11, top + 3, flat(BLUE));
    rect(x + 3, top + 2, x + 9, top + 2, flat(BLUE));
    rect(x + 5, top, x + 7, top + 1, flat(BLACK));
    rect(x + 6, top, x + 6, top + 1, flat(if lamp { WHITE } else { LGRAY }));
    if lamp && solid >= 2 {
        // The lamp's light, thrown a little way round it.
        for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (-1, -1), (1, -1)] {
            c.put(x + 6 + dx, top + dy, flat(LCYAN));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_police_box_turns_up_in_about_three_showings_in_ten_at_one_edge_or_the_other() {
        let (mut seen, mut on_left) = (0, 0);
        for seed in 0..4000 {
            if let Some(b) = PoliceBox::for_showing(seed, -206, 525) {
                seen += 1;
                assert!(b.x == -200 || b.x == 507, "at {}", b.x);
                on_left += (b.x < 0) as i32;
                assert!((5.0..9.0).contains(&b.arrives));
                // All of it, coming and going, is over by the end of the
                // shortest showing.
                assert!(b.arrives + 2.0 * BOX_FADE + BOX_STAY <= 28.6);
            }
        }
        assert!((1080..1320).contains(&seen), "{seen} of 4000");
        assert!((on_left - seen / 2).abs() < seen / 8, "{on_left} of {seen} on the left");
    }

    #[test]
    fn the_police_box_comes_in_waves_stands_solid_and_goes_again() {
        let b = PoliceBox { x: 100, arrives: 6.0 };
        assert_eq!(b.solid(0.0), 0);
        assert_eq!(b.solid(5.9), 0);
        let coming: Vec<i32> = (0..24).map(|k| b.solid(6.0 + k as f32 / 6.0 + 0.01)).collect();
        // Part of the way here more than once, and falling back at least
        // once on the way: waves, not a plain fade.
        assert!(coming.iter().any(|&s| s == 1) && coming.iter().any(|&s| s == 3), "{coming:?}");
        assert!(coming.windows(2).any(|p| p[1] < p[0]), "{coming:?}");
        for tenth in 0..80 {
            assert_eq!(b.solid(10.05 + tenth as f32 / 10.0), 4, "solid while it stands");
            assert!(!b.flashing(10.05 + tenth as f32 / 10.0), "and its lamp is dark");
        }
        assert!((0..24).any(|k| b.flashing(6.0 + k as f32 / 6.0 + 0.01)), "the lamp flashes as it comes");
        assert_eq!(b.solid(22.2), 0, "and it is gone again");
    }

    #[test]
    fn a_box_part_of_the_way_here_is_drawn_with_part_of_its_cells() {
        let mut cells = Vec::new();
        for solid in 0..=4 {
            let mut c = Canvas::new();
            c.px.fill(YELLOW);
            police_box(&mut c, 100, solid, false);
            let changed = c.px.iter().filter(|&&p| p != YELLOW).count();
            // Only the 16 colours, and only round where the box stands.
            assert!(c.px.iter().all(|&p| p < 16));
            for y in 0..H {
                for x in 0..W {
                    if c.get(x, y) != YELLOW {
                        assert!((98..=120).contains(&x) && (129..=163).contains(&y), "a cell at {x},{y}");
                    }
                }
            }
            cells.push(changed);
        }
        assert_eq!(cells[0], 0, "not there at all");
        assert!(cells.windows(2).all(|p| p[1] > p[0]), "more of it at each step: {cells:?}");
        assert!(cells[4] > 400, "all there: {} cells", cells[4]);
        // And all there, it is mostly blue.
        let mut c = Canvas::new();
        police_box(&mut c, 100, 4, false);
        let blue = c.px.iter().filter(|&&p| p == BLUE || p == LBLUE).count();
        assert!(blue > 200, "{blue} blue cells");
    }
}
