//! The tree: a big fir in a dark room at night, hung with strings of
//! coloured bulbs, baubles and candy canes, presents and a toy train
//! beneath it, the moon and the snow outside a tall window.
//!
//! What moves: the bulbs, which blink in five patterns that take turns; the
//! star on top, which sends out rays; the glow the tree throws on the wall
//! and the floor, which grows and shrinks with the number of bulbs alight;
//! and the snow outside. Everything else is drawn once and kept.
//!
//! ON A WIDE SCREEN
//!   The tree, the window, the armchair and the toys are the picture as it
//!   was composed for the old 320-cell screen and stay where they were (x
//!   from 0 to 319: see `Canvas` in ega.rs). A wider screen shows more of
//!   the same room (`wings`): to the left a rocking horse and a second
//!   window with snow falling past it; to the right a door with a wreath
//!   and an upright piano. The paper chains run on along the wall.
//!
//! ON A MONITOR TURNED ON ITS SIDE
//!   The screen is narrower than the old picture and nearly twice as tall.
//!   It shows the tree and the presents as drawn (the columns round the
//!   tree), in a taller room: the wall goes on up to the ceiling, where the
//!   paper chains now hang, with a second, deeper swag of them below; and
//!   the floor comes on towards us. The train and the lettered blocks,
//!   which the narrow screen would cut in half where they were, are set
//!   out on those nearer boards instead; the armchair is out of sight.

use super::ega::*;
use super::Scene;

pub fn new(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    let seed32 = seed as i32;
    // The tree stands in the middle of the old picture, so that column is
    // kept in the middle of any screen. On a tall one, a little more than
    // half the rows to spare go to the wall above.
    let mut still = Canvas::fit(width.max(if height > H { 0 } else { W }), height, W / 2, 0.55);
    room(&mut still, WALL, FLOOR, seed32);
    let dx = SECOND_WINDOW;
    Box::new(Tree {
        glow: glow_cells(seed32, &still),
        bulbs: bulbs(),
        still,
        t: 0.0,
        seed: seed32,
        // The snow lives in the windows' glass: see `GLASS`.
        snow: Snow::new(seed, (24.0 * snow) as usize, GLASS.0, GLASS.1, GLASS.2, GLASS.3),
        snow2: Snow::new(seed ^ 0x5EED, (24.0 * snow) as usize, GLASS.0 + dx, GLASS.1, GLASS.2 + dx, GLASS.3),
        notes: None,
        presents: egg(seed32, 2),
    })
}

struct Tree {
    /// Everything that does not move.
    still: Canvas,
    /// Every bulb on the tree, in order along the strings from the top.
    bulbs: Vec<Bulb>,
    /// The cells of wall and floor that brighten when the tree is bright.
    glow: Vec<GlowCell>,
    t: f32,
    seed: i32,
    snow: Snow,
    /// The snow outside the second window, which only a wide screen shows.
    snow2: Snow,
    /// With the carol playing: how many notes of its tune have been struck
    /// (see `Scene::beat`). The bulbs then blink on the notes.
    notes: Option<i32>,
    /// Is this one of the showings with the two extra presents under the
    /// tree? (See `eighties_presents`.)
    presents: bool,
}

/// One bulb on a string of lights.
struct Bulb {
    x: i32,
    y: i32,
    /// Its number counting every bulb on the tree from the top.
    n: i32,
    /// Its place along its own string, for the pattern that runs along.
    along: i32,
    /// Which of `BULB_COLOURS` it is.
    colour: usize,
}

/// A bulb's colour alight, and the darker colour of its glass when off.
const BULB_COLOURS: [(u8, u8); 5] =
    [(LRED, RED), (YELLOW, BROWN), (LCYAN, CYAN), (LMAGENTA, MAGENTA), (LBLUE, BLUE)];

/// A cell of bare wall or floor near the tree. When enough bulbs are alight
/// it is repainted in `colour`; otherwise it stays as the still picture has
/// it. `ring` says how near the tree it is: 0 is nearest and lights first.
struct GlowCell {
    at: usize,
    ring: u8,
    colour: u8,
}

/// The share of bulbs that must be alight for each ring of glow to show.
const RING_NEEDS: [f32; 3] = [0.1, 0.4, 0.65];

/// The dark wall and floor: blue and black, brown and black, dithered. The
/// glow works by filling in the black cells of these with the other colour,
/// so a dark blue wall becomes a plain blue one where the light falls.
const WALL: Paint = Paint(BLUE, BLACK);
const FLOOR: Paint = Paint(BROWN, BLACK);

/// Stand-in "colours" that are not colours at all. To find which cells of
/// wall and floor can still be seen once the furniture is in, the room is
/// drawn a second time on a scratch canvas with these in place of `WALL` and
/// `FLOOR`; whatever is left of them at the end is bare wall or floor. They
/// never reach the picture that is shown.
const WALL_MARK: Paint = Paint(200, 201);
const FLOOR_MARK: Paint = Paint(210, 211);

/// The window's glass: left, top, right, bottom.
const GLASS: (i32, i32, i32, i32) = (24, 34, 80, 122);

/// Can falling snow be seen at this cell? Anywhere in the glass except on
/// the glazing bars, which are in front of it.
fn through_glass(x: i32, y: i32) -> bool {
    !((51..=53).contains(&x) || (62..=63).contains(&y) || (92..=93).contains(&y))
}

/// The middle of the tree, the tip of its topmost bough, and the row its
/// lowest boughs come down to.
const CX: i32 = 160;
const APEX: i32 = 36;
const FOOT: i32 = 156;
/// The tree is built of this many layers of boughs, one above another.
const TIERS: i32 = 7;

/// How long each blinking pattern runs before the next takes over.
const PATTERN_SECONDS: f32 = 7.0;

impl Tree {
    /// Which of the five patterns is running. The seed decides which comes
    /// first, so the scene does not open the same way every time.
    fn pattern(&self) -> i32 {
        (tick(self.t, 1.0 / PATTERN_SECONDS) + self.seed.rem_euclid(5)).rem_euclid(5)
    }

    /// Is this bulb alight at this moment? Nothing here changes more than
    /// three times a second: blinking should be restful, not a strobe.
    ///
    /// With the carol playing, the three patterns that step (the turns, the
    /// chase and the colours) step on each note of the tune instead of by
    /// the clock: `count` is then the number of notes struck so far. That
    /// is how the 1982 demo's tree blinked.
    fn is_lit(&self, b: &Bulb) -> bool {
        let t = self.t;
        let count = |rate: f32| self.notes.unwrap_or_else(|| tick(t, rate));
        match self.pattern() {
            // All on, steady.
            0 => true,
            // Odd and even bulbs take turns.
            1 => (b.n + count(1.5)).rem_euclid(2) == 0,
            // A chase: two alight, two dark, running along each string.
            2 => (b.along - count(3.0)).rem_euclid(4) < 2,
            // Twinkle: each bulb keeps its own time (the hash01 offset), and
            // about once a second has a one in four chance of going dark.
            3 => hash(b.n, tick(t + hash01(b.n, self.seed), 1.2) + self.seed) % 4 != 0,
            // One colour at a time, each in turn.
            _ => b.colour as i32 == count(1.5).rem_euclid(5),
        }
    }
}

impl Scene for Tree {
    fn width(&self) -> i32 {
        self.still.w
    }

    fn canvas(&self) -> Canvas {
        self.still.blank()
    }

    fn beat(&mut self, notes: Option<i32>) {
        self.notes = notes;
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        self.snow.step(dt);
        self.snow2.step(dt);
    }

    fn draw(&self, c: &mut Canvas) {
        c.copy_from(&self.still);

        // Work out which bulbs are alight first: the glow depends on how
        // many there are.
        let lit: Vec<bool> = self.bulbs.iter().map(|b| self.is_lit(b)).collect();
        let share = lit.iter().filter(|&&on| on).count() as f32 / self.bulbs.len().max(1) as f32;
        for g in &self.glow {
            if share > RING_NEEDS[g.ring as usize] {
                c.px[g.at] = g.colour;
            }
        }

        self.snow.draw(c, |x, y| through_glass(x, y));
        self.snow2.draw(c, |x, y| through_glass(x - SECOND_WINDOW, y));

        for (b, &on) in self.bulbs.iter().zip(&lit) {
            bulb(c, b, on);
        }
        star_rays(c, self.t);
        if self.presents {
            scanner(c, self.t);
        }
    }
}

// ---------------------------------------------------------------------------
// The moving parts
// ---------------------------------------------------------------------------

/// One bulb: a black socket-shadow so it stands out from the needles, then
/// the glass. Alight it is its bright colour with a white highlight cell and
/// four cells of light thrown on the boughs round it; dark it is the dull
/// colour of unlit glass, and smaller.
fn bulb(c: &mut Canvas, b: &Bulb, on: bool) {
    let (bright, dull) = BULB_COLOURS[b.colour];
    c.ellipse(b.x, b.y, 2, 2, flat(BLACK));
    if on {
        // Alight, the colour fills the whole round and spills past it.
        c.ellipse(b.x, b.y, 2, 2, flat(bright));
        c.put(b.x - 1, b.y - 1, flat(WHITE));
        for (dx, dy) in [(-3, 0), (3, 0), (0, -3), (0, 3)] {
            c.put(b.x + dx, b.y + dy, flat(bright));
        }
    } else {
        // Dark, it is a smaller, duller thing in the shadow of its socket.
        c.rect(b.x - 1, b.y - 1, b.x + 1, b.y + 1, flat(dull));
        c.put(b.x + 1, b.y + 1, flat(BLACK));
    }
}

/// Where the middle of the star is.
const STAR: (i32, i32) = (CX, APEX - 7);

/// The star's rays: none, short, long, short, and round again, twice a
/// second. The star itself is in the still picture; only the rays and the
/// white heart of the star change.
fn star_rays(c: &mut Canvas, t: f32) {
    let reach = [0, 4, 8, 4][tick(t, 2.0).rem_euclid(4) as usize];
    if reach == 0 {
        return;
    }
    c.ellipse(STAR.0, STAR.1, 2, 2, flat(WHITE));
    for i in 0..8 {
        let ang = i as f32 * std::f32::consts::TAU / 8.0;
        // The four diagonal rays are shorter than the upright ones.
        let len = if i % 2 == 0 { reach } else { reach - 2 };
        let (from, to) = (11.0, 11.0 + len as f32);
        let end = |r: f32| ((STAR.0 as f32 + ang.cos() * r).round() as i32, (STAR.1 as f32 + ang.sin() * r).round() as i32);
        let ((x0, y0), (x1, y1)) = (end(from), end(to));
        c.line(x0, y0, x1, y1, YELLOW);
        if reach == 8 {
            c.put(x1, y1, flat(WHITE));
        }
    }
}

// ---------------------------------------------------------------------------
// The shape of the tree
// ---------------------------------------------------------------------------

/// The row the tips of layer `k`'s boughs come down to (layer 0 is the top).
fn tier_foot(k: i32) -> i32 {
    APEX + (k + 1) * (FOOT - APEX) / TIERS
}

/// Half the width of the tree at row `y`: a cone, widening downwards.
fn half_width(y: i32) -> f32 {
    (y - APEX) as f32 * 0.5 + 2.0
}

/// The lower edge of layer `k`, `dx` cells from the middle of the tree. It
/// is a saw edge, a bough tip every 12 cells with a notch between, and the
/// boughs droop a little towards the outside as real ones do.
fn bough_edge(k: i32, dx: i32) -> i32 {
    let foot = tier_foot(k);
    let w = half_width(foot);
    let saw = ((dx + 3 * k).rem_euclid(12) - 6).abs(); // 6 at a tip, 0 in a notch
    let droop = (4.0 * (dx as f32 / w).powi(2)) as i32;
    // Some boughs are a cell or two longer than their neighbours. `bough`
    // numbers them along the layer.
    let bough = (dx + 3 * k + 6).div_euclid(12);
    let longer = (hash(bough, k) % 3) as i32 * saw / 6;
    foot - 6 + saw + droop + longer
}

/// Is the cell `dx` from the middle, on row `y`, part of layer `k`? Each
/// layer is narrow at the top, where it is tucked under the one above, and
/// flares out to the full width of the cone at its tips.
fn in_tier(k: i32, dx: i32, y: i32) -> bool {
    let foot = tier_foot(k);
    let top = if k == 0 { APEX } else { tier_foot(k - 1) - 12 };
    if y < top {
        return false;
    }
    let narrow = if k == 0 { 0.0 } else { half_width(top) * 0.45 };
    let along = ((y - top) as f32 / (foot - top) as f32).min(1.0);
    let w = narrow + (half_width(foot) - narrow) * along;
    dx.abs() as f32 <= w && y <= bough_edge(k, dx)
}

/// The greens of the tree, darkest first: black for deep shadow, then green
/// and black dithered, green, green and light green dithered, light green.
const GREENS: [Paint; 5] =
    [Paint(BLACK, BLACK), Paint(GREEN, BLACK), Paint(GREEN, GREEN), Paint(LGREEN, GREEN), Paint(LGREEN, LGREEN)];

/// Which green (an index into `GREENS`) the tree is at a cell, or nothing if
/// the cell is not tree. This is what gives the tree depth: every layer is
/// in black shadow just under the layer above it, lightens downwards, and is
/// brightest at its tips.
fn bough_shade(dx: i32, y: i32) -> Option<usize> {
    // The first layer from the top that holds the cell is the one seen:
    // upper layers hang over lower ones.
    let k = (0..TIERS).find(|&k| in_tier(k, dx, y))?;
    let w = half_width(tier_foot(k));
    // How far above this layer's own tips, and how far below the tips of
    // the layer above (if it reaches out this far).
    let above_tips = bough_edge(k, dx) - y;
    let under = if k > 0 && dx.abs() as f32 <= half_width(tier_foot(k - 1)) + 1.0 {
        y - bough_edge(k - 1, dx)
    } else {
        99
    };
    let mut level: i32 = if under <= 3 {
        0
    } else if under <= 7 {
        1
    } else if above_tips <= 1 || (above_tips <= 4 && (dx as f32) < w * 0.3) {
        3
    } else {
        2
    };
    // The side away from the window is a shade darker.
    if dx as f32 > w * 0.5 && level > 1 {
        level -= 1;
    }
    // Needles: scattered cells a shade darker or lighter, so no area is one
    // flat green.
    match hash(dx, y) % 12 {
        0 | 1 if level > 1 => level -= 1,
        2 if level > 0 => level += 1,
        _ => {}
    }
    Some(level.clamp(0, 4) as usize)
}

/// The string of lights on layer `k`: half its width, and the row it is on
/// `dx` cells from the middle. Each string sags in the middle and slopes one
/// way or the other, as if wound round the tree.
fn string_half_width(k: i32) -> i32 {
    ((half_width(tier_foot(k) - 9) - 4.0) as i32).max(4)
}

fn string_row(k: i32, dx: i32) -> i32 {
    let w = string_half_width(k) as f32;
    let f = dx as f32 / w;
    let slope = if k % 2 == 0 { 3.0 } else { -3.0 };
    tier_foot(k) - 10 + (slope * f + 3.0 * (1.0 - f * f)).round() as i32
}

/// Every bulb: evenly spaced along each layer's string, the colours going
/// round in order from the top of the tree to the bottom.
fn bulbs() -> Vec<Bulb> {
    let mut all = Vec::new();
    for k in 0..TIERS {
        let w = string_half_width(k);
        let count = ((2 * w) as f32 / 9.5).round().max(1.0) as i32;
        for j in 0..count {
            let dx = -w + ((2 * w) as f32 * (j as f32 + 0.5) / count as f32).round() as i32;
            let n = all.len() as i32;
            all.push(Bulb { x: CX + dx, y: string_row(k, dx), n, along: j, colour: n as usize % BULB_COLOURS.len() });
        }
    }
    all
}

/// The cells of bare wall and floor that the tree's light reaches, found by
/// drawing the room with the stand-in paints (see `WALL_MARK`). Only the
/// black half of each dither is listed: lighting it with the other colour
/// turns the dither into a flat, brighter colour.
///
/// `like` is the canvas the scene is drawn on; the scratch canvas is made
/// the same size and placing.
fn glow_cells(seed: i32, like: &Canvas) -> Vec<GlowCell> {
    let mut marked = like.blank();
    room(&mut marked, WALL_MARK, FLOOR_MARK, seed);
    let mut cells = Vec::new();
    for y in marked.top() + TOP..=marked.bottom() {
        for x in marked.left()..=marked.right() {
            // `d` is how far the cell is from the light, in cells. On the
            // wall that is the distance outside the cone of the tree (or
            // from the star, above it), so the glow is a halo the shape of
            // the tree. On the floor it is a flat pool round the foot.
            let dx = (x - CX) as f32;
            let (colour, d) = match marked.get(x, y) {
                m if m == WALL_MARK.1 => {
                    // Above the tip of the tree the cone has no width, so
                    // measure from the tip itself: that rounds the top of
                    // the halo off.
                    let from_cone = if y >= APEX {
                        (dx.abs() - half_width(y)) * 0.9
                    } else {
                        dx.hypot((APEX - y) as f32) - 2.0
                    };
                    let from_star = dx.hypot((y - STAR.1) as f32) - 10.0;
                    (WALL.0, from_cone.min(from_star))
                }
                m if m == FLOOR_MARK.1 => (FLOOR.0, ((dx / 80.0).hypot((y - 166) as f32 / 14.0) - 1.0) * 30.0),
                _ => continue,
            };
            // Half the cells, in a regular pattern, count as a little
            // further away. Each ring therefore ends in a band where only
            // every other cell is lit: a dithered edge, not a hard line.
            let d = d + if (x / 2 + y / 2) % 2 == 0 { 7.0 } else { 0.0 };
            let ring = if d < 14.0 {
                0
            } else if d < 27.0 {
                1
            } else if d < 40.0 {
                2
            } else {
                continue;
            };
            cells.push(GlowCell { at: marked.at(x, y).expect("on the picture"), ring, colour });
        }
    }
    cells
}

// ---------------------------------------------------------------------------
// The still picture
// ---------------------------------------------------------------------------

/// The tree itself, without its lights: boughs, a black outline, the wires
/// of the light strings, baubles and candy canes on the bough tips, and the
/// star.
fn tree(c: &mut Canvas, seed: i32) {
    // The trunk, lit on the window side.
    c.rect(CX - 4, FOOT - 6, CX + 4, FOOT + 12, flat(BROWN));
    c.rect(CX + 1, FOOT - 6, CX + 4, FOOT + 12, Paint(BROWN, BLACK));
    c.line(CX - 5, FOOT - 6, CX - 5, FOOT + 12, BLACK);
    c.line(CX + 5, FOOT - 6, CX + 5, FOOT + 12, BLACK);

    // The boughs, remembering which cells they cover so that an outline can
    // be put round them.
    let mut leafy = vec![false; (W * H) as usize];
    for y in APEX..=FOOT + 5 {
        for dx in -72..=72 {
            if let Some(level) = bough_shade(dx, y) {
                c.put(CX + dx, y, GREENS[level]);
                leafy[(y * W + CX + dx) as usize] = true;
            }
        }
    }
    // The outline: every cell that is not tree but touches it goes black.
    // Drawing it outside the tree keeps the bright tips of the boughs.
    let is_leafy = |x: i32, y: i32| x >= 0 && x < W && y >= 0 && y < H && leafy[(y * W + x) as usize];
    for y in APEX - 1..=FOOT + 6 {
        for x in CX - 74..=CX + 74 {
            if !is_leafy(x, y) && (is_leafy(x - 1, y) || is_leafy(x + 1, y) || is_leafy(x, y - 1) || is_leafy(x, y + 1)) {
                c.put(x, y, flat(BLACK));
            }
        }
    }

    // Baubles and candy canes hang from bough tips. A tip is where the saw
    // edge is lowest: every 12 cells. The seed picks which tips get what, so
    // the tree is dressed differently each time.
    const BAUBLES: [(u8, u8); 5] = [(RED, LRED), (BLUE, LBLUE), (MAGENTA, LMAGENTA), (BROWN, YELLOW), (CYAN, LCYAN)];
    for k in 1..TIERS {
        let w = half_width(tier_foot(k)) as i32 - 4;
        for m in -6..=6 {
            let dx = 12 * m - 3 * k;
            if dx.abs() > w {
                continue;
            }
            let (x, y) = (CX + dx, bough_edge(k, dx));
            let pick = hash(seed + k * 31, m);
            match pick % 7 {
                0 | 1 | 2 => {
                    let (dark, light) = BAUBLES[(pick >> 8) as usize % BAUBLES.len()];
                    c.rect(x, y + 1, x, y + 2, flat(YELLOW)); // the cap it hangs by
                    c.ellipse(x, y + 6, 4, 4, flat(BLACK));
                    c.ellipse(x, y + 6, 3, 3, flat(dark));
                    c.rect(x - 2, y + 4, x - 1, y + 6, flat(light));
                    c.put(x, y + 4, flat(light));
                    c.put(x - 2, y + 4, flat(WHITE));
                }
                3 => {
                    // A candy cane: a striped stick with a hook at the top.
                    for i in 0..7 {
                        c.put(x, y + 2 + i, flat(if i % 2 == 0 { WHITE } else { LRED }));
                    }
                    c.put(x + 1, y + 1, flat(LRED));
                    c.put(x + 2, y + 1, flat(WHITE));
                    c.put(x + 3, y + 2, flat(LRED));
                    c.put(x + 3, y + 3, flat(WHITE));
                }
                _ => {}
            }
        }
    }

    // The wires of the light strings. The bulbs themselves are drawn every
    // frame, over these.
    for k in 0..TIERS {
        let w = string_half_width(k);
        for dx in -w..=w {
            c.put(CX + dx, string_row(k, dx), flat(BLACK));
        }
    }

    // The star: five points, in yellow, outlined in brown so that it holds
    // its shape against the wall whether the wall is lit or not.
    let point = |i: i32, r: f32| {
        let ang = i as f32 * std::f32::consts::TAU / 10.0 - std::f32::consts::FRAC_PI_2;
        ((STAR.0 as f32 + 0.5 + ang.cos() * r).floor() as i32, (STAR.1 as f32 + 0.5 + ang.sin() * r).floor() as i32)
    };
    let star = |outer: f32, inner: f32| -> Vec<(i32, i32)> {
        (0..10).map(|i| point(i, if i % 2 == 0 { outer } else { inner })).collect()
    };
    c.poly(&star(10.5, 5.0), flat(BROWN));
    c.poly(&star(9.0, 4.0), flat(YELLOW));
    c.put(STAR.0, STAR.1, flat(WHITE));
}

/// A wrapped present: paper, a ribbon both ways, a bow on the lid, a darker
/// right-hand side away from the light, and a black outline.
fn present(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, paper: Paint, ribbon: u8) {
    c.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, flat(BLACK));
    c.rect(x0, y0, x1, y1, paper);
    c.rect(x1 - 3, y0, x1, y1, Paint(paper.0, BLACK));
    let mx = (x0 + x1) / 2;
    c.rect(mx - 1, y0, mx + 1, y1, flat(ribbon));
    let my = (y0 + y1) / 2;
    c.rect(x0, my - 1, x1, my + 1, flat(ribbon));
    // The bow: two loops and a knot.
    c.ellipse(mx - 4, y0 - 2, 3, 2, flat(ribbon));
    c.ellipse(mx + 4, y0 - 2, 3, 2, flat(ribbon));
    c.put(mx - 4, y0 - 2, flat(BLACK));
    c.put(mx + 4, y0 - 2, flat(BLACK));
    c.rect(mx - 1, y0 - 3, mx + 1, y0 - 1, flat(ribbon));
}

/// A paper chain hung in swags between the given rows of the wall: links of
/// coloured paper, alternately seen flat and edge on.
///
/// The pins are on row 15, just under the title bar of the old picture; on
/// a taller canvas the whole chain is drawn higher or lower with
/// `Canvas::shifted_by`.
fn paper_chain(c: &mut Canvas, x0: i32, x1: i32, swags: i32) {
    const PAPER: [u8; 5] = [LRED, YELLOW, LGREEN, LCYAN, LMAGENTA];
    let span = (x1 - x0) / swags;
    let mut n = 0;
    for x in (x0..=x1).step_by(4) {
        let along = ((x - x0) % span) as f32 / span as f32;
        let y = 15 + (4.0 * along * (1.0 - along) * 5.0) as i32;
        let colour = PAPER[n % PAPER.len()];
        if n % 2 == 0 {
            c.ellipse(x, y, 2, 1, flat(colour));
            c.put(x, y, flat(BLACK));
        } else {
            c.rect(x, y - 1, x, y + 1, flat(colour));
        }
        n += 1;
    }
    // A pin with a red bow where each swag is fastened.
    for i in 0..=swags {
        let x = x0 + i * span;
        c.ellipse(x, 15, 2, 2, flat(RED));
        c.put(x, 14, flat(LRED));
    }
}

/// One curtain: dark plum cloth hanging in folds from rings on the rod.
fn curtain(c: &mut Canvas, x0: i32, x1: i32) {
    c.rect(x0 - 1, 27, x1 + 1, 135, flat(BLACK));
    c.rect(x0, 28, x1, 134, Paint(MAGENTA, BLACK));
    for x in (x0 + 1..x1).step_by(4) {
        c.line(x, 29, x, 134, MAGENTA); // the crest of a fold
        c.line(x + 2, 29, x + 2, 134, BLACK); // and the hollow beside it
        c.put(x, 26, flat(YELLOW)); // the ring
    }
}

/// The window: a moonlit, snowy night with a cottage and two pines, seen
/// through six panes between two curtains.
///
/// The room's second window, further along the wall, looks out on the same
/// night but cannot have the moon in it as well: `moon` says which this is.
fn window(c: &mut Canvas, moon: bool) {
    let (gx0, gy0, gx1, gy1) = GLASS;
    c.rect(gx0 - 5, gy0 - 5, gx1 + 5, gy1 + 5, flat(BLACK));
    c.rect(gx0 - 4, gy0 - 4, gx1 + 4, gy1 + 4, flat(WHITE));
    c.rect(gx0 - 1, gy0 - 1, gx1 + 1, gy1 + 1, flat(LGRAY));
    // Sky: black overhead, a deep blue lower down, with stars.
    c.rect(gx0, gy0, gx1, gy1, flat(BLACK));
    c.rect(gx0, 78, gx1, gy1, Paint(BLUE, BLACK));
    c.rect(gx0, 90, gx1, gy1, flat(BLUE));
    for i in 0..24 {
        let h = hash(i, 11);
        let (x, y) = (gx0 + (h % 57) as i32, gy0 + ((h >> 8) % 52) as i32);
        c.put(x, y, flat(if h & 0x10000 == 0 { WHITE } else { LGRAY }));
    }
    // The moon, with two craters.
    if moon {
        c.ellipse(67, 47, 7, 7, flat(WHITE));
        c.ellipse(69, 45, 1, 1, flat(LGRAY));
        c.put(64, 50, flat(LGRAY));
    }
    c.put(66, 43, flat(LGRAY));
    // The far hill, in snow shadowed blue.
    c.poly(&[(gx0, 102), (38, 97), (58, 101), (gx1 + 1, 94), (gx1 + 1, gy1 + 1), (gx0, gy1 + 1)], Paint(WHITE, LBLUE));
    // A cottage on the hill: snow on the roof, a lamp in the window, smoke.
    c.rect(31, 95, 42, 101, flat(DGRAY));
    c.poly(&[(28, 95), (37, 87), (46, 95)], flat(WHITE));
    c.line(29, 95, 45, 95, LGRAY);
    c.rect(34, 97, 36, 99, flat(YELLOW));
    c.rect(39, 98, 40, 101, flat(BROWN));
    c.rect(41, 86, 42, 90, flat(DGRAY));
    for (x, y) in [(42, 84), (43, 82), (43, 80), (44, 78), (45, 76)] {
        c.put(x, y, flat(LGRAY));
    }
    // Two pines with snow on their boughs.
    for (px, base) in [(65, 104), (74, 108)] {
        for (i, half) in [2, 4, 6].iter().enumerate() {
            let top = base - 18 + i as i32 * 5;
            c.poly(&[(px, top), (px - half, top + 7), (px + half + 1, top + 7)], Paint(GREEN, BLACK));
            c.line(px - half + 1, top + 6, px - 1, top + 2, WHITE);
        }
        c.rect(px - 1, base - 1, px, base + 1, flat(BROWN));
    }
    // The near drift, and a fence half buried in it.
    c.poly(&[(gx0, 113), (46, 109), (gx1 + 1, 114), (gx1 + 1, gy1 + 1), (gx0, gy1 + 1)], flat(WHITE));
    for x in (26..50).step_by(6) {
        c.rect(x, 105, x, 111, flat(BROWN));
    }
    c.line(25, 107, 49, 107, BROWN);
    // Glazing bars, and snow caught in the bottom corners of each pane.
    c.rect(51, gy0, 53, gy1, flat(WHITE));
    c.rect(gx0, 62, gx1, 63, flat(WHITE));
    c.rect(gx0, 92, gx1, 93, flat(WHITE));
    for y in [61, 91, gy1] {
        for (x, dir) in [(gx0, 1), (50, -1), (54, 1), (gx1, -1)] {
            c.poly(&[(x, y - 4), (x + dir * 6, y + 1), (x, y + 1)], flat(WHITE));
            c.put(x, y - 3, flat(WHITE));
            c.put(x, y - 2, flat(WHITE));
        }
    }
    // The sill.
    c.rect(gx0 - 8, gy1 + 5, gx1 + 8, gy1 + 8, flat(WHITE));
    c.line(gx0 - 8, gy1 + 9, gx1 + 8, gy1 + 9, LGRAY);
    c.line(gx0 - 8, gy1 + 10, gx1 + 8, gy1 + 10, BLACK);
    // Curtains either side, on a brass rod with a knob at each end.
    curtain(c, 6, 21);
    curtain(c, 83, 98);
    c.line(3, 25, 101, 25, YELLOW);
    c.line(3, 26, 101, 26, BROWN);
    c.ellipse(2, 25, 2, 2, flat(YELLOW));
    c.ellipse(102, 25, 2, 2, flat(YELLOW));
}

/// The armchair, facing the tree, with a teddy bear left sitting in it, and
/// a picture on the wall above.
fn armchair(c: &mut Canvas) {
    // The picture: mountains under a moon, in a gilt frame, on a wire.
    c.line(283, 38, 270, 46, DGRAY);
    c.line(283, 38, 296, 46, DGRAY);
    c.put(283, 38, flat(LGRAY));
    c.rect(261, 45, 305, 77, flat(BLACK));
    c.rect(262, 46, 304, 76, flat(BROWN));
    c.line(262, 46, 304, 46, YELLOW);
    c.line(262, 46, 262, 76, YELLOW);
    c.rect(266, 50, 300, 72, Paint(CYAN, BLUE));
    c.poly(&[(266, 73), (277, 58), (284, 66), (292, 55), (301, 68), (301, 73)], flat(LGRAY));
    c.poly(&[(274, 62), (277, 58), (280, 62)], flat(WHITE));
    c.poly(&[(289, 59), (292, 55), (295, 59)], flat(WHITE));
    c.ellipse(271, 54, 2, 2, flat(WHITE));

    // The chair's shadow on the floor, then the chair in dark teal: the
    // back, the two arms, the seat cushion and the front below it.
    c.ellipse(282, 168, 38, 5, flat(BLACK));
    let cloth = Paint(CYAN, BLACK);
    c.ellipse(284, 104, 23, 9, flat(BLACK));
    c.rect(261, 104, 307, 152, flat(BLACK));
    c.ellipse(284, 105, 21, 8, cloth);
    c.rect(263, 105, 305, 150, cloth);
    // Buttons in the back, and the light from the tree down its near edge.
    for (x, y) in [(274, 112), (284, 112), (294, 112), (279, 124), (289, 124)] {
        c.put(x, y, flat(BLACK));
        c.put(x - 1, y - 1, flat(CYAN));
    }
    c.line(263, 106, 263, 128, CYAN);
    c.line(264, 103, 270, 99, CYAN);
    // Seat cushion and the front of the chair.
    c.rect(258, 142, 304, 152, flat(BLACK));
    c.rect(259, 143, 303, 150, cloth);
    c.line(259, 143, 303, 143, CYAN);
    c.rect(258, 153, 304, 165, flat(BLACK));
    c.rect(259, 153, 303, 163, Paint(BLUE, BLACK));
    // The arms: the near one catches the tree's light, the far one is dark.
    for (x0, lit) in [(248, true), (300, false)] {
        c.ellipse(x0 + 6, 130, 7, 5, flat(BLACK));
        c.rect(x0 - 1, 130, x0 + 13, 165, flat(BLACK));
        c.ellipse(x0 + 6, 130, 6, 4, cloth);
        c.rect(x0, 130, x0 + 12, 164, cloth);
        if lit {
            c.rect(x0, 130, x0 + 2, 164, flat(CYAN));
            c.line(x0 + 2, 127, x0 + 8, 126, CYAN);
            c.ellipse(x0 + 6, 134, 3, 3, flat(CYAN));
            c.ellipse(x0 + 6, 134, 2, 2, cloth);
        } else {
            c.rect(x0 + 8, 130, x0 + 12, 164, flat(BLACK));
        }
    }
    for x in [250, 308] {
        c.rect(x, 166, x + 3, 169, flat(BROWN));
        c.line(x + 4, 166, x + 4, 169, BLACK);
    }

    // The bear: sitting, arms out, with a red bow at its neck.
    let fur = flat(BROWN);
    c.ellipse(281, 135, 8, 9, flat(BLACK));
    c.ellipse(281, 121, 7, 7, flat(BLACK));
    c.ellipse(275, 115, 3, 3, flat(BLACK));
    c.ellipse(287, 115, 3, 3, flat(BLACK));
    c.ellipse(281, 135, 7, 8, fur);
    c.ellipse(281, 136, 4, 5, Paint(BROWN, YELLOW)); // tummy
    c.ellipse(275, 115, 2, 2, fur);
    c.ellipse(287, 115, 2, 2, fur);
    c.put(275, 115, flat(YELLOW));
    c.put(287, 115, flat(YELLOW));
    c.ellipse(281, 121, 6, 6, fur);
    c.ellipse(281, 123, 3, 2, flat(YELLOW)); // muzzle
    c.put(281, 122, flat(BLACK));
    c.put(281, 124, flat(BLACK));
    c.put(278, 119, flat(BLACK));
    c.put(284, 119, flat(BLACK));
    c.ellipse(272, 134, 3, 4, flat(BLACK)); // arms
    c.ellipse(290, 134, 3, 4, flat(BLACK));
    c.ellipse(272, 134, 2, 3, fur);
    c.ellipse(290, 134, 2, 3, fur);
    c.ellipse(275, 143, 4, 3, flat(BLACK)); // feet
    c.ellipse(287, 143, 4, 3, flat(BLACK));
    c.ellipse(275, 143, 3, 2, fur);
    c.ellipse(287, 143, 3, 2, fur);
    c.put(275, 143, flat(YELLOW));
    c.put(287, 143, flat(YELLOW));
    c.poly(&[(281, 128), (276, 126), (276, 131)], flat(LRED)); // the bow
    c.poly(&[(281, 128), (287, 126), (287, 131)], flat(LRED));
    c.put(281, 128, flat(RED));
}

/// A toy train on a length of track: an engine and two wagons.
fn train(c: &mut Canvas) {
    // Track: sleepers, then the rail on top of them.
    for x in (14..112).step_by(5) {
        c.rect(x, 194, x + 1, 195, flat(BROWN));
    }
    c.line(12, 193, 112, 193, LGRAY);
    c.line(12, 196, 112, 196, BLACK);
    let wheel = |c: &mut Canvas, x: i32, r: i32| {
        c.ellipse(x, 193 - r, r, r, flat(BLACK));
        c.ellipse(x, 193 - r, r - 1, r - 1, flat(LGRAY));
        c.put(x, 193 - r, flat(BLACK));
    };
    // Two wagons: an open one with parcels, and a closed one.
    for (x, paint, lid) in [(22, Paint(GREEN, LGREEN), LGREEN), (46, Paint(BLUE, LBLUE), LBLUE)] {
        c.rect(x - 1, 178, x + 19, 189, flat(BLACK));
        c.rect(x, 179, x + 18, 188, paint);
        c.line(x, 179, x + 18, 179, lid);
        c.line(x + 19, 186, x + 23, 186, LGRAY); // the coupling
        wheel(c, x + 4, 2);
        wheel(c, x + 14, 2);
    }
    c.rect(25, 174, 30, 178, flat(LRED)); // parcels in the open wagon
    c.rect(32, 172, 38, 178, flat(YELLOW));
    c.line(35, 172, 35, 178, LRED);
    c.line(25, 176, 30, 176, WHITE);
    c.rect(52, 182, 58, 186, flat(YELLOW)); // the closed wagon's door
    c.put(57, 184, flat(BLACK));
    // The engine: cab, boiler, funnel, dome, and a cowcatcher in front.
    c.rect(69, 169, 83, 189, flat(BLACK));
    c.rect(70, 170, 82, 188, flat(RED));
    c.rect(68, 168, 84, 169, flat(YELLOW)); // cab roof
    c.rect(73, 173, 79, 178, flat(YELLOW)); // cab window, lamp lit
    c.rect(83, 176, 101, 189, flat(BLACK));
    c.rect(83, 177, 100, 188, flat(RED));
    c.line(83, 177, 100, 177, LRED);
    c.line(83, 183, 100, 183, YELLOW); // a brass band along the boiler
    c.rect(94, 168, 98, 176, flat(BLACK)); // funnel
    c.rect(93, 167, 99, 168, flat(YELLOW));
    c.ellipse(88, 175, 2, 2, flat(YELLOW)); // dome
    c.poly(&[(101, 184), (108, 192), (101, 192)], flat(DGRAY));
    c.line(101, 184, 108, 192, LGRAY);
    c.put(101, 180, flat(YELLOW)); // headlamp
    c.put(102, 180, flat(WHITE));
    wheel(c, 75, 4);
    wheel(c, 87, 3);
    wheel(c, 96, 3);
    c.line(75, 189, 96, 190, LGRAY); // the rod joining the wheels
}

/// Four wooden alphabet blocks left on the floor, spelling a word.
fn blocks(c: &mut Canvas) {
    let faces = [("N", LRED, RED), ("O", YELLOW, BROWN), ("E", LGREEN, GREEN), ("L", LCYAN, CYAN)];
    for (i, (letter, face, side)) in faces.iter().enumerate() {
        // Not quite in a line: a child put them there.
        let (x, y) = (238 + i as i32 * 16, 180 + [1, 0, 2, 0][i]);
        c.rect(x - 1, y - 1, x + 14, y + 12, flat(BLACK));
        c.rect(x, y, x + 10, y + 11, flat(*face));
        c.rect(x + 11, y, x + 13, y + 11, flat(*side)); // the side in shadow
        c.line(x, y + 11, x + 10, y + 11, *side);
        c.text(x + 3, y + 2, letter, BLACK, 1);
    }
}

/// The whole still picture. `wall` and `floor` are the paints for bare wall
/// and bare floor: the real ones for the picture that is shown, stand-ins
/// when finding where the glow can fall (see `glow_cells`).

/// The rows where one floorboard meets the next, from the back of the room
/// to the bottom of the canvas: the first four as the old picture had them,
/// and on a taller canvas more, each board a little deeper than the last,
/// as they look coming towards the viewer. The last entry is the row just
/// below the picture, where the last board ends.
fn board_rows(first: [i32; 4], bottom: i32) -> Vec<i32> {
    let mut rows = first.to_vec();
    let mut deep = first[3] - first[2] + 2;
    while rows[rows.len() - 1] + deep <= bottom {
        rows.push(rows[rows.len() - 1] + deep);
        deep += 2;
    }
    rows.push(bottom + 1);
    rows
}

fn room(c: &mut Canvas, wall: Paint, floor: Paint, seed: i32) {
    let (left, right) = (c.left(), c.right());
    let (top, bottom, tall) = (c.top(), c.bottom(), c.h > H);
    // ---- Wall, skirting board and floor --------------------------------------
    c.rect(left, top + TOP, right, 136, wall);
    // Wallpaper: a small pale-blue flower on the dark blue, in offset rows.
    // (Row 0 of them is at y = 20; on a tall wall they go on up from there.)
    for row in (top + TOP - 20).div_euclid(13) + 1..9 {
        let y = 20 + row * 13;
        let shift = if row.rem_euclid(2) == 0 { 4 } else { 12 };
        for x in (left.div_euclid(16) * 16 + shift..=right).step_by(16) {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                c.put(x + dx, y + dy, flat(BLUE));
            }
            c.put(x, y, flat(LBLUE));
        }
    }
    c.rect(left, 137, right, 141, Paint(DGRAY, BLACK));
    c.line(left, 137, right, 137, DGRAY);
    c.line(left, 142, right, 142, BLACK);
    c.rect(left, 143, right, bottom, floor);
    // Moonlight through the two columns of panes, lying across the boards.
    // (And through the second window's, on a screen wide enough to show it.)
    for dx in [0, SECOND_WINDOW] {
        c.shifted(dx, |c| {
            // (Each beam keeps its slant on down to the bottom of a taller
            // canvas: `at` is where an edge that is at `a` on row 150 and
            // at `b` on row 200 has got to by the last row.)
            let at = |a: i32, b: i32| a + (b - a) * (bottom + 1 - 150) / 50;
            c.poly(&[(30, 150), (52, 150), (at(52, 70), bottom + 1), (at(30, 40), bottom + 1)], Paint(BROWN, LGRAY));
            c.poly(&[(58, 150), (80, 150), (at(80, 106), bottom + 1), (at(58, 76), bottom + 1)], Paint(BROWN, LGRAY));
        });
    }
    // Floorboards: the joins get further apart towards the viewer.
    #[allow(non_snake_case)]
    let BOARDS = board_rows([151, 161, 173, 187], bottom);
    for i in 0..BOARDS.len() - 1 {
        let y = BOARDS[i];
        c.line(left, y, right, y, BLACK);
        // The ends of the boards: rightwards from the left of the old
        // picture, then leftwards from there.
        let first = 14 + (i as i32 * 41) % 60;
        let mut x = first;
        while x <= right {
            c.line(x, y, x, BOARDS[i + 1], BLACK);
            x += 64 + (hash(x, i as i32) % 30) as i32;
        }
        let mut x = first;
        while x > left {
            x -= 64 + (hash(x, i as i32 + 10) % 30) as i32;
            c.line(x, y, x, BOARDS[i + 1], BLACK);
        }
    }

    // ---- Round the walls -------------------------------------------------------
    // Paper chains either side of the star, which needs the room between.
    // On a tall screen the star is a long way below the ceiling, so the
    // chains go right across, up where the wall ends, with a second and
    // deeper swag under them. (`top` is even, so the shifts are.)
    if tall {
        let top = top.div_euclid(2) * 2;
        c.shifted_by(0, top, |c| paper_chain(c, -64, W + 64, 7));
        c.shifted_by(0, top + 14, |c| paper_chain(c, 52, 268, 2));
    } else {
        paper_chain(c, 0, 128, 2);
        paper_chain(c, 192, W, 2);
    }
    // On a wide screen the chains run on along the wall, both ways.
    let mut k = 0;
    while -128 * k > left {
        paper_chain(c, -128 * (k + 1), -128 * k, 2);
        paper_chain(c, W + 128 * k, W + 128 * (k + 1), 2);
        k += 1;
    }
    window(c, true);
    // (A tall screen is too narrow to show more than the arm of the chair.)
    if !tall {
        armchair(c);
    }
    wings(c, floor);

    // ---- The tree and what is under it -----------------------------------------
    // The tree skirt: a round red cloth with a white fur edge, seen from the
    // side so that it is a flat ellipse.
    c.ellipse(CX, 172, 62, 11, flat(BLACK));
    c.ellipse(CX, 171, 60, 10, flat(WHITE));
    for i in 0..40 {
        let ang = i as f32 * std::f32::consts::TAU / 40.0;
        c.put(CX + (ang.cos() * 58.0) as i32, 171 + (ang.sin() * 9.0) as i32, flat(LGRAY));
    }
    c.ellipse(CX, 170, 55, 7, Paint(RED, LRED));
    c.ellipse(CX, 169, 30, 3, flat(RED));
    tree(c, seed);

    // Presents, the ones at the back first.
    present(c, 100, 152, 126, 176, Paint(RED, LRED), YELLOW);
    present(c, 198, 150, 226, 174, Paint(BROWN, YELLOW), LRED);
    present(c, 124, 164, 146, 184, Paint(BLUE, LBLUE), WHITE);
    present(c, 176, 162, 200, 182, Paint(MAGENTA, LMAGENTA), LCYAN);
    present(c, 150, 174, 172, 190, Paint(CYAN, LCYAN), LMAGENTA);
    present(c, 208, 178, 222, 190, Paint(GREEN, LGREEN), WHITE);
    // The easter egg: in some showings, two more presents.
    if egg(seed, 2) {
        eighties_presents(c);
    }

    // The train and the blocks: where they always were, or on a tall
    // screen (too narrow to show the whole of either there) set out on the
    // boards nearer to us.
    if tall {
        c.shifted_by(46, 38, train);
        c.shifted_by(-64, 44, blocks);
    } else {
        train(c);
        blocks(c);
    }
}

// ---------------------------------------------------------------------------
// The rest of the room, which only a wide screen shows
// ---------------------------------------------------------------------------

/// How far along the wall from the first window the second one is: to the
/// left, so below nothing. (Even, so that the dithering of the copy lines
/// up with the wall's: see `Canvas::shifted`.)
const SECOND_WINDOW: i32 = -200;

/// The furniture to the left and right of the old picture: going left, a
/// rocking horse and a second window; going right, a door with a wreath on
/// it and an upright piano with a carol open on its stand. `floor` is the
/// paint of the bare floor (see `room`).
fn wings(c: &mut Canvas, floor: Paint) {
    c.shifted(SECOND_WINDOW, |c| window(c, false));

    // ---- The rocking horse, facing the tree ----------------------------------
    let x = -52;
    // The rockers: a red crescent, made by cutting the top off an ellipse.
    c.ellipse(x, 169, 31, 10, flat(BLACK));
    c.ellipse(x, 168, 30, 10, flat(RED));
    c.ellipse(x, 165, 30, 10, floor);
    // Legs, splayed to the rockers.
    for (top, foot) in [(x - 10, x - 20), (x - 6, x - 12), (x + 8, x + 14), (x + 12, x + 22)] {
        c.line(top - 1, 150, foot - 1, 172, BLACK);
        c.line(top + 2, 150, foot + 2, 172, BLACK);
        c.line(top, 150, foot, 172, WHITE);
        c.line(top + 1, 150, foot + 1, 172, LGRAY);
    }
    // The tail, the body, the neck and the head.
    c.line(x - 17, 143, x - 23, 157, BROWN);
    c.line(x - 16, 144, x - 21, 158, BROWN);
    c.ellipse(x, 146, 18, 8, flat(BLACK));
    c.ellipse(x, 146, 17, 7, flat(WHITE));
    c.ellipse(x + 2, 149, 14, 4, Paint(WHITE, LGRAY));
    for (dx, dy) in [(-9, -2), (-4, 2), (5, -3), (9, 1)] {
        c.ellipse(x + dx, 146 + dy, 1, 1, flat(LGRAY)); // dapples
    }
    c.poly(&[(x + 8, 143), (x + 15, 124), (x + 25, 127), (x + 18, 148)], flat(BLACK));
    c.poly(&[(x + 10, 143), (x + 16, 126), (x + 23, 128), (x + 17, 146)], flat(WHITE));
    c.ellipse(x + 24, 126, 8, 5, flat(BLACK));
    c.ellipse(x + 24, 126, 7, 4, flat(WHITE));
    c.poly(&[(x + 17, 122), (x + 18, 117), (x + 21, 122)], flat(BLACK)); // ear
    c.put(x + 25, 124, flat(BLACK)); // eye
    c.put(x + 30, 127, flat(DGRAY)); // nostril
    c.line(x + 20, 123, x + 23, 130, RED); // bridle
    c.line(x + 23, 130, x + 30, 128, RED);
    c.line(x + 9, 142, x + 15, 124, BROWN); // mane
    c.line(x + 10, 142, x + 16, 123, BROWN);
    // Saddle and girth.
    c.rect(x - 7, 137, x + 6, 140, flat(RED));
    c.line(x - 7, 137, x + 6, 137, YELLOW);
    c.line(x, 141, x, 153, RED);

    // ---- The door, with a wreath ---------------------------------------------
    c.rect(338, 38, 390, 142, flat(BLACK));
    c.rect(340, 40, 388, 142, flat(BROWN));
    c.rect(343, 43, 385, 142, Paint(BROWN, BLACK));
    for (x0, x1) in [(347, 362), (366, 381)] {
        for (y0, y1) in [(47, 88), (94, 136)] {
            c.rect(x0, y0, x1, y1, flat(BLACK));
            c.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, Paint(BROWN, BLACK));
            c.line(x0 + 1, y0 + 1, x1 - 1, y0 + 1, BROWN);
        }
    }
    c.ellipse(346, 92, 1, 1, flat(YELLOW)); // the knob
    for a in 0..24 {
        let ang = a as f32 * std::f32::consts::TAU / 24.0;
        let p = if a % 3 == 0 { flat(LGREEN) } else { flat(GREEN) };
        c.ellipse(364 + (ang.cos() * 8.0).round() as i32, 66 + (ang.sin() * 8.0).round() as i32, 2, 2, p);
    }
    for (dx, dy) in [(-6, -5), (7, -3), (-7, 4), (4, 7), (0, -8)] {
        c.put(364 + dx, 66 + dy, flat(LRED));
    }
    c.poly(&[(364, 75), (358, 72), (358, 79)], flat(RED));
    c.poly(&[(364, 75), (370, 72), (370, 79)], flat(RED));
    c.rect(363, 74, 365, 76, flat(LRED));

    // ---- The upright piano ------------------------------------------------------
    let (x0, x1) = (410, 500);
    c.rect(x0 - 3, 86, x1 + 3, 91, flat(BLACK)); // the lid
    c.rect(x0 - 2, 87, x1 + 2, 90, flat(BROWN));
    c.line(x0 - 2, 87, x1 + 2, 87, YELLOW);
    c.rect(x0 - 1, 91, x1 + 1, 152, flat(BLACK)); // the case
    c.rect(x0, 92, x1, 151, Paint(BROWN, BLACK));
    c.rect(x0 + 3, 126, x1 - 3, 148, flat(BLACK));
    c.rect(x0 + 4, 127, x1 - 4, 147, Paint(BROWN, BLACK));
    c.line(x0 + 4, 127, x1 - 4, 127, BROWN);
    // The keyboard: white keys with the black ones in their twos and threes.
    c.rect(x0 - 4, 114, x1 + 4, 125, flat(BLACK));
    c.rect(x0 - 3, 115, x1 + 3, 116, flat(BROWN));
    c.rect(x0 - 2, 117, x1 + 2, 121, flat(WHITE));
    for (i, x) in (x0 - 2..=x1 + 2).step_by(3).enumerate() {
        c.line(x, 117, x, 121, LGRAY);
        if !matches!(i % 7, 2 | 6) {
            c.rect(x + 2, 117, x + 3, 119, flat(BLACK));
        }
    }
    c.rect(x0 - 3, 122, x1 + 3, 124, flat(BROWN));
    for x in [x0 - 3, x1 - 1] {
        c.rect(x, 125, x + 4, 152, flat(BLACK)); // the legs under the keys
        c.rect(x + 1, 125, x + 3, 151, flat(BROWN));
    }
    // The music stand, with a carol open on it.
    c.rect(437, 95, 473, 112, flat(BLACK));
    c.rect(439, 96, 471, 111, flat(WHITE));
    c.line(455, 96, 455, 111, LGRAY);
    for y in [99, 103, 107] {
        c.line(441, y, 453, y, LGRAY);
        c.line(457, y, 469, y, LGRAY);
        for x in (442..469).step_by(3) {
            if x != 454 && hash(x, y) % 3 != 0 {
                c.put(x, y - (hash(x, y + 1) % 2) as i32, flat(BLACK));
            }
        }
    }
    // A brass candlestick at each end of the lid, and the pedals.
    for x in [x0 + 8, x1 - 8] {
        c.rect(x - 3, 85, x + 3, 86, flat(YELLOW));
        c.rect(x - 1, 74, x + 1, 84, flat(RED));
        c.line(x - 1, 74, x - 1, 84, LRED);
        c.line(x, 71, x, 73, BLACK);
        c.ellipse(x, 69, 1, 2, flat(YELLOW));
        c.put(x, 70, flat(WHITE));
    }
    c.rect(450, 149, 452, 150, flat(YELLOW));
    c.rect(458, 149, 460, 150, flat(YELLOW));
    // The stool, pulled out a little.
    c.rect(438, 154, 472, 160, flat(BLACK));
    c.rect(439, 155, 471, 159, Paint(RED, BLACK));
    c.line(439, 155, 471, 155, RED);
    for x in [441, 467] {
        c.rect(x, 161, x + 2, 180, flat(BROWN));
        c.line(x + 3, 161, x + 3, 180, BLACK);
    }
    c.line(444, 172, 466, 172, BROWN);
}

// ---------------------------------------------------------------------------
// Easter eggs: two presents from the 1980s
// ---------------------------------------------------------------------------

/// Where the car stands: the column of the front corner furthest from us,
/// and the row of its roof. Everything about it is measured from here.
const CAR: (i32, i32) = (100, 181);

/// The slot across the car's nose that its scanner runs in: the cells, in
/// order from one end to the other. The nose is seen at an angle, so the
/// slot drops a row part of the way along.
fn scanner_slot() -> impl Iterator<Item = (i32, i32)> {
    let (x, y) = CAR;
    (0..11).map(move |k| (x + 3 + k, y + 11 + (k + 2) / 5))
}

/// THE EASTER EGG (see `egg` in ega.rs for how often). In about three
/// showings in ten there are two more things under the tree, both of the
/// year this picture pretends to be from: a home computer, the beige
/// "breadbin" kind with its keyboard built in, and a toy of a black sports
/// car, seen three-quarters on, that has a red light sweeping to and fro
/// across its nose (the light is a moving part: see `scanner`).
fn eighties_presents(c: &mut Canvas) {
    // ---- The computer, behind the presents on the right ---------------------
    // A wedge seen from the front and a little above: the top slopes back.
    c.poly(&[(229, 159), (257, 159), (260, 171), (226, 171)], flat(BLACK));
    c.poly(&[(230, 160), (256, 160), (258, 170), (228, 170)], Paint(LGRAY, BROWN));
    c.rect(227, 171, 259, 173, flat(BROWN));
    c.rect(227, 174, 259, 174, flat(BLACK));
    // The keyboard: dark keys in four rows, and the four wide function
    // keys in a column of their own at the right.
    c.rect(231, 162, 250, 169, flat(BLACK));
    for (row, y) in [163, 165, 167].into_iter().enumerate() {
        for x in (232 + row as i32 % 2..250).step_by(2) {
            c.put(x, y, flat(BROWN));
        }
    }
    c.rect(235, 169, 246, 169, flat(BROWN)); // the space bar
    c.rect(252, 162, 255, 169, flat(BLACK));
    for y in [163, 165, 167, 169] {
        c.rect(253, y, 254, y, flat(LGRAY));
    }
    // The maker's rainbow stripes at the top left, the power light at the
    // top right, and a red ribbon tied round it.
    for (i, colour) in [LRED, YELLOW, LGREEN, LBLUE].into_iter().enumerate() {
        c.put(232 + i as i32, 160, flat(colour));
    }
    c.put(254, 160, flat(LRED));
    c.rect(242, 160, 243, 173, flat(RED));
    c.ellipse(240, 158, 2, 1, flat(RED));
    c.ellipse(245, 158, 2, 1, flat(RED));
    c.rect(242, 158, 243, 159, flat(LRED));

    // ---- The car, in front of everything ------------------------------------
    // Seen from in front and to one side, a little above: its nose is the
    // short slanting face at the left, its side runs away to the right and
    // slightly upward. Each part is a four-cornered shape; (x, y) is `CAR`.
    let (x, y) = CAR;
    let at = |dx: i32, dy: i32| (x + dx, y + dy);
    c.ellipse(x + 28, y + 17, 27, 2, flat(BLACK)); // its shadow
    // The side, from the near front corner back to the tail.
    c.poly(&[at(16, 11), at(52, 6), at(52, 12), at(16, 17)], flat(BLACK));
    // The nose.
    c.poly(&[at(0, 9), at(16, 11), at(16, 17), at(0, 14)], flat(BLACK));
    // The bonnet, long and flat, with a dull sheen on it.
    c.poly(&[at(0, 9), at(16, 11), at(31, 7), at(15, 5)], Paint(DGRAY, BLACK));
    // The windscreen, raked well back, and the roof.
    c.poly(&[at(14, 5), at(31, 8), at(36, 2), at(21, 0)], flat(LGRAY));
    c.poly(&[at(15, 5), at(31, 7), at(35, 2), at(22, 1)], Paint(BLUE, BLACK));
    c.line(x + 18, y + 4, x + 23, y + 2, WHITE);
    c.poly(&[at(22, 1), at(35, 2), at(46, 1), at(34, 0)], flat(BLACK));
    // The side glass, in two panes, under the roof.
    c.poly(&[at(32, 7), at(35, 3), at(40, 2), at(40, 6)], Paint(BLUE, BLACK));
    c.poly(&[at(42, 6), at(42, 2), at(46, 2), at(50, 5)], Paint(BLUE, BLACK));
    // Light along every edge that faces up, so that a black car shows
    // against a dark floor: the front of the bonnet, the line of the side
    // under the glass, the roof, and the corner where nose meets side.
    c.line(x, y + 9, x + 16, y + 11, LGRAY);
    c.line(x + 16, y + 11, x + 31, y + 7, DGRAY);
    c.line(x + 31, y + 8, x + 52, y + 6, LGRAY);
    c.line(x + 23, y, x + 45, y, DGRAY);
    c.line(x + 16, y + 12, x + 16, y + 16, DGRAY);
    // The nose: the scanner's slot, a lamp low down at each end, the bumper.
    for (sx, sy) in scanner_slot() {
        c.put(sx, sy, flat(RED));
    }
    c.rect(x + 1, y + 12, x + 3, y + 13, flat(YELLOW));
    c.rect(x + 12, y + 14, x + 14, y + 15, flat(YELLOW));
    c.line(x, y + 14, x + 16, y + 17, DGRAY);
    // The two wheels on this side, with bright hubs.
    for (wx, wy) in [(23, 15), (45, 11)] {
        c.ellipse(x + wx, y + wy, 4, 3, flat(BLACK));
        c.ellipse(x + wx, y + wy, 3, 2, flat(DGRAY));
        c.rect(x + wx - 1, y + wy, x + wx + 1, y + wy, flat(LGRAY));
    }
    // A red tail lamp just showing at the far end.
    c.rect(x + 51, y + 8, x + 52, y + 9, flat(LRED));
}

/// The car's scanner: one bright cell that runs from one end of the slot to
/// the other and back, about once a second, with dimmer cells trailing it.
fn scanner(c: &mut Canvas, t: f32) {
    let slot: Vec<(i32, i32)> = scanner_slot().collect();
    let n = slot.len() as i32;
    let step = tick(t, 20.0).rem_euclid(2 * n - 2);
    let (at, came_from) = if step < n { (step, -1) } else { (2 * n - 2 - step, 1) };
    for trail in (0..=2).rev() {
        if let Some(&(x, y)) = slot.get((at + came_from * trail) as usize) {
            c.put(x, y, flat(if trail == 0 { WHITE } else { LRED }));
        }
    }
}
