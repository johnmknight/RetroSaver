//! The cathedral window: seen from inside a dark church at night, a great
//! gothic window of stained glass glowing over an altar with lit candles.
//!
//! What moves: panes of glass brightening a few at a time (as if candlelight
//! were wavering behind them), the rays of the star in the rose window
//! pulsing, the candle flames, and the pool of coloured light on the floor.
//! Everything else is drawn once and kept.
//!
//! HOW THIS PICTURE IS DRAWN
//!   The fireplace scene is a list of shapes. A window like this is easier
//!   to describe the other way round: for every cell of the picture, ask
//!   "what is here?" (stone, a lead line, or glass of some colour) and
//!   answer with a little arithmetic. Two things fall out of that for free:
//!     * Symmetry. A church window is the same left and right, so every
//!       question is asked about the cell FOLDED onto the left half (see
//!       `fold`). The right half cannot then differ from the left.
//!     * The panes. Once the glass is painted, the picture itself says where
//!       each pane is: a pane is a patch of one colour fenced in by black
//!       lead. `find_panes` walks the picture and collects them, and the
//!       shimmer then lights whole panes, never stray cells.

//!
//! ON A WIDE SCREEN
//!   The great window, the altar and the pillar and small window either
//!   side of it are the picture as it was composed for the old 320-cell
//!   screen, and stay where they were (x from 0 to 319: see `Canvas` in
//!   ega.rs). A wider screen shows more of the same wall, and it comes from
//!   the same folding that makes the picture symmetric: beyond the old
//!   edges, `fold` goes on folding the columns back and forth over the
//!   outermost strip of the old picture (the pillar and the small window),
//!   so the aisle carries on as pairs of small windows between clustered
//!   pillars for as far as the screen goes. Each of those windows has its
//!   own sanctuary lamp and standing candle, and its glass shimmers with
//!   the rest.
//!
//! ON A MONITOR TURNED ON ITS SIDE
//!   The screen is narrower than the old picture and nearly twice as tall.
//!   It shows the great window and the altar as drawn, and since every
//!   "what is here?" question can be asked of any row as well as any
//!   column, the church simply goes on: the wall rises to a round window
//!   (`oculus`) high above the great one, the lamps hang on long chains
//!   from the top of the screen, and the tiled floor and the pool of
//!   coloured light on it come on towards us.

use super::ega::*;
use super::Scene;

pub fn new(seed: u64, _snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    // No snow in this one: the glass is coloured, so nothing outside could
    // be seen through it. The argument is accepted because every scene is
    // made the same way.
    // The picture's line of symmetry stays in the middle of any screen. On a
    // tall one, six tenths of the rows to spare go to the wall above.
    let mut still = Canvas::fit(width.max(if height > H { 0 } else { W }), height, W / 2, 0.6);
    let panes = cathedral(&mut still, egg(seed as i32, 3));
    let sides = wing_sides(&still);
    Box::new(Window { still, panes, sides, t: 0.0, seed: seed as i32 })
}

struct Window {
    /// Everything that does not move.
    still: Canvas,
    /// Every pane of glass, as the list of cells it covers (each cell as its
    /// place in `Canvas::px`). Found once, from the finished still picture.
    panes: Vec<Vec<usize>>,
    /// The stretches of wall beyond the old picture, each with a standing
    /// candle whose flame moves.
    sides: Vec<Side>,
    t: f32,
    seed: i32,
}

impl Scene for Window {
    fn width(&self) -> i32 {
        self.still.w
    }

    fn canvas(&self) -> Canvas {
        self.still.blank()
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
    }

    fn draw(&self, c: &mut Canvas) {
        c.copy_from(&self.still);
        self.shimmer(c);
        star_rays(c, self.t);
        light_pool(c, self.t, self.seed);
        for (n, &(x, top)) in FLAMES.iter().enumerate() {
            // Each candle and its twin on the other side get their own
            // number, so no two flames lean together.
            flame(c, x, top, self.t, self.seed + n as i32 * 2);
            flame(c, W - 1 - x, top, self.t, self.seed + n as i32 * 2 + 1);
        }
        // The standing candles along the aisle, on a wide screen.
        for (n, side) in self.sides.iter().enumerate() {
            flame(c, side.x(FLAMES[0].0), FLAMES[0].1, self.t, self.seed + 20 + n as i32);
        }
    }
}

// ---------------------------------------------------------------------------
// Geometry everything shares
// ---------------------------------------------------------------------------

/// The picture's line of symmetry runs BETWEEN columns 159 and 160, so that
/// the 320 columns split into two equal halves.
const CX: f32 = 159.5;

/// How wide the strip at each edge of the old picture is that the wall
/// beyond the edge is made of: the pillar and the small window, up to just
/// short of the great window's sill.
const BAY: i32 = 82;

/// A column's twin on the left half. Asking every "what is here?" question
/// about the folded column is what makes the building symmetric.
///
/// A column beyond the old picture's edge is folded again, back and forth
/// over the outermost `BAY` columns: the first 82 columns outside the edge
/// are those 82 in a mirror, the next 82 are the mirror's mirror, and so
/// on. That is what carries the aisle on across a wide screen.
fn fold(x: i32) -> i32 {
    let fx = x.min(W - 1 - x);
    if fx >= 0 {
        return fx;
    }
    let t = (-1 - fx) % (2 * BAY);
    if t < BAY {
        t
    } else {
        2 * BAY - 1 - t
    }
}

/// Is (x, y) inside a gothic (pointed) arch?
///
/// The arch is a doorway shape: straight sides from `bottom` up to the row
/// `spring`, then two curves leaning in to meet at a point. Each curve is
/// part of a circle whose centre sits on the spring row, `d` cells beyond
/// the middle of the arch on the far side. A bigger `d` makes a taller,
/// sharper point; `d` = 0 would be a plain round arch.
///
/// Because the curves are circles, an arch with `half` made 1 smaller sits
/// exactly one cell inside this one all the way round. That is how the
/// mouldings and lead borders below are drawn: as one arch inside another.
fn arch(x: f32, y: i32, cx: f32, half: f32, d: f32, spring: i32, bottom: i32) -> bool {
    let dx = (x - cx).abs();
    if y > bottom {
        false
    } else if y >= spring {
        dx <= half
    } else {
        let (a, b, r) = (dx + d, (spring - y) as f32, half + d);
        a * a + b * b <= r * r
    }
}

/// Distance from a cell to a point.
fn dist(x: f32, y: f32, cx: f32, cy: f32) -> f32 {
    ((x - cx) * (x - cx) + (y - cy) * (y - cy)).sqrt()
}

/// A four-pointed star with hollow sides, like a compass rose: is the cell
/// `dx` across and `dy` down from its centre inside it, if its points reach
/// `rx` sideways and `ry` up and down? Taking square roots before adding is
/// what pulls the sides inward; without them this would be a plain diamond.
fn star(dx: f32, dy: f32, rx: f32, ry: f32) -> bool {
    // The centre is between two columns: treat both as "no distance".
    let dx = (dx.abs() - 0.5).max(0.0);
    (dx / rx).sqrt() + (dy.abs() / ry).sqrt() <= 1.0
}

// The main window: one big arch holding a rose (round) window above two
// lancets (tall narrow lights), as the builders of about 1250 did it.
const SPRING: i32 = 110; // row where the big arch starts to curve
const FOOT: i32 = 136; // its bottom row
const ROSE_Y: f32 = 52.0; // centre row of the rose
const LANCET_X: f32 = 128.5; // middle of the left lancet (its twin: 190.5)
const MEDAL_Y: i32 = 108; // centre row of the round picture in each lancet
const SIDE_X: f32 = 58.5; // middle of the small window off to the left
const SIDE_Y: i32 = 92; // centre row of its roundel

fn in_big_arch(x: i32, y: i32, grow: f32) -> bool {
    arch(x as f32, y, CX, 63.5 + grow, 35.0, SPRING, FOOT)
}

fn in_lancet(fx: i32, y: i32, shrink: f32) -> bool {
    arch(fx as f32, y, LANCET_X, 28.5 - shrink, 11.0, 106, 134 - shrink as i32)
}

fn in_side_light(fx: i32, y: i32, grow: f32) -> bool {
    arch(fx as f32, y, SIDE_X, 13.5 + grow, 8.0, 72, 128)
}

// ---------------------------------------------------------------------------
// The glass
// ---------------------------------------------------------------------------

const LEAD: Paint = Paint(BLACK, BLACK);

/// What glass is at this cell: `None` for stone, black for a lead line,
/// otherwise the colour of the pane.
///
/// Glass is never black and never dark grey, and never dithers two
/// DIFFERENT hues together: `find_panes` relies on a pane being one hue
/// with lead all round it.
fn glass(x: i32, y: i32) -> Option<Paint> {
    let fx = fold(x);
    let (px, py) = (fx as f32, y as f32);

    // The rose.
    let d = dist(px, py, CX, ROSE_Y);
    if d <= 26.0 {
        return Some(rose(CX - px, py - ROSE_Y, d));
    }
    // The round window high in the wall, which only a tall screen sees.
    let d = dist(px, py, CX, OCULUS_Y);
    if d <= 22.0 {
        return Some(oculus(CX - px, py - OCULUS_Y, d));
    }
    // A little roundel in the stone below the rose, between the lancets.
    let d = dist(px, py, CX, 86.0);
    if d <= 5.0 {
        return Some(flat(if d <= 1.7 { YELLOW } else { GREEN }));
    }
    // A quatrefoil (four-leafed opening) either side of the rose: four
    // small circles round a middle one.
    let (ex, ey) = (px - 120.5, py - 61.0);
    let lobes = [(3.5, 0.0), (-3.5, 0.0), (0.0, 3.5), (0.0, -3.5)];
    if dist(ex, ey, 0.0, 0.0) <= 3.0 || lobes.iter().any(|&(lx, ly)| dist(ex, ey, lx, ly) <= 3.5) {
        return Some(flat(if dist(ex, ey, 0.0, 0.0) <= 2.2 { YELLOW } else { GREEN }));
    }
    if in_lancet(fx, y, 0.0) {
        return Some(lancet(fx, y));
    }
    if in_side_light(fx, y, 0.0) {
        return Some(side_light(fx, y));
    }
    None
}

/// The centre row of the round window high above the great one. It is far
/// above the old picture: only a monitor turned on its side shows it.
const OCULUS_Y: f32 = -56.0;

/// The round window's glass: a gold boss, eight petals of blue and purple
/// by turns round it, and an outer ring of sixteen small panes, green and
/// cyan by turns, with lead between them all. `dx` and `dy` are how far the
/// cell is from the centre, `d` the distance.
fn oculus(dx: f32, dy: f32, d: f32) -> Paint {
    if d <= 4.5 {
        return flat(YELLOW);
    }
    if d <= 5.6 || (d > 14.0 && d <= 15.2) {
        return LEAD;
    }
    // Which pane round the ring, and how far (in cells, along the ring)
    // from the middle of the lead line between it and the next.
    let turn = dy.atan2(dx) / std::f32::consts::TAU + 0.5;
    let panes = if d <= 14.0 { 8.0 } else { 16.0 };
    let along = turn * panes + if d <= 14.0 { 0.5 } else { 0.0 };
    let from_line = (along - along.round()).abs() / panes * std::f32::consts::TAU * d;
    if from_line < 0.6 {
        return LEAD;
    }
    let n = along.floor() as i32;
    match (d <= 14.0, n.rem_euclid(2) == 0) {
        (true, true) => flat(BLUE),
        (true, false) => flat(MAGENTA),
        (false, true) => flat(GREEN),
        (false, false) => flat(CYAN),
    }
}

/// The glass with the lead that holds it in the stone: the outermost cell
/// of every opening is lead.
fn leaded(x: i32, y: i32) -> Option<Paint> {
    let pane = glass(x, y)?;
    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(i, j)| glass(x + i, y + j).is_none());
    Some(if edge { LEAD } else { pane })
}

/// The rose window: a ring of twelve petals, red and gold by turns, round a
/// blue disc with the star of Bethlehem on it. `dx` is how far the cell is
/// from the centre line (never negative, the picture being folded), `dy`
/// how far below the centre, `d` the distance from the centre.
fn rose(dx: f32, dy: f32, d: f32) -> Paint {
    if d > 16.0 {
        // The spokes of lead between petals. A cell is on a spoke if it is
        // within about half a cell of the line from the centre at that
        // angle. Half a cell each side is just enough that no cell on one
        // side of the spoke touches a cell on the other.
        for deg in [-75.0f32, -45.0, -15.0, 15.0, 45.0, 75.0] {
            let (sin, cos) = deg.to_radians().sin_cos();
            if (dx * sin - dy * cos).abs() < 0.55 {
                return LEAD;
            }
        }
        // Which petal: 0 at the top, 6 at the bottom, 30 degrees each.
        let petal = ((dy.atan2(dx).to_degrees() + 90.0) / 30.0).round() as i32;
        let hue = if petal % 2 == 0 { RED } else { BROWN };
        // A band of lighter glass round the inside of the ring.
        return if d > 21.0 {
            flat(hue)
        } else if d > 20.0 {
            LEAD
        } else {
            flat(if hue == RED { MAGENTA } else { YELLOW })
        };
    }
    if d > 15.0 {
        return LEAD;
    }
    // The star: longer below than above, as the star of Bethlehem is drawn,
    // with a white heart.
    if d <= 1.6 {
        flat(WHITE)
    } else if d <= 3.6 || star(dx, dy, 11.5, if dy < 0.0 { 12.5 } else { 14.5 }) {
        flat(YELLOW)
    } else {
        flat(BLUE)
    }
}

/// Diamond-shaped panes ("quarries"), the everyday glazing of an old church
/// window: two sets of slanting lead lines crossing.
///
/// `u2` is twice the distance across from the middle of the light and `w2`
/// twice the distance down from its centre row. Working in doubled numbers
/// lets the middle fall between two columns and still be a whole number.
/// `size` is twice the width of a diamond. Returns `None` on a lead line,
/// otherwise which diamond: (its row down the window, a number that differs
/// from diamond to diamond).
fn quarry(u2: i32, w2: i32, size: i32) -> Option<(i32, i32)> {
    if (u2 + w2).rem_euclid(size) == 1 || (u2 - w2).rem_euclid(size) == size - 1 {
        return None;
    }
    let i = (u2 + w2 - 1).div_euclid(size);
    let j = (u2 - w2 + 1).div_euclid(size);
    Some((i - j, hash(i, j * 31 + 7) as i32 & 0xFFFF))
}

/// The colour of one diamond: rows of blue and purple by turns, with the
/// odd pane of sea-green, and some panes a lighter mix of their own colour
/// so the field is not flat.
fn quarry_paint(row: i32, n: i32) -> Paint {
    let hue = if n % 7 == 0 {
        CYAN
    } else if row & 1 == 0 {
        BLUE
    } else {
        MAGENTA
    };
    if n % 4 == 1 {
        Paint(hue, brighter(hue))
    } else {
        flat(hue)
    }
}

/// One of the two tall lights. From the outside in: a border of gold and
/// green pieces, a lead line, then diamond panes with a gold lozenge at the
/// top and a round medallion (blue, ringed with gold) in the middle. The
/// pictures inside the medallions are added afterwards, as shapes: see
/// `candle_emblem` and `dove_emblem`.
fn lancet(fx: i32, y: i32) -> Paint {
    let dx = (fx as f32 - LANCET_X).abs();
    // The border, cut into pieces by a lead line every eighth row (or, along
    // the bottom, every eighth column).
    if !in_lancet(fx, y, 4.0) {
        let along = if y > 130 { fx - 100 + 4 } else { y + 6 };
        return if along % 8 == 0 {
            LEAD
        } else if (along / 8) % 2 == 0 {
            flat(BROWN)
        } else {
            flat(GREEN)
        };
    }
    if !in_lancet(fx, y, 5.0) {
        return LEAD;
    }
    // The lozenge in the head of the light. `v` grows from 0 at its centre
    // to 40 at its edge.
    let v = dx * 8.0 + (y - 83).abs() as f32 * 6.0;
    if v <= 40.0 {
        return if v > 32.0 {
            LEAD
        } else if v <= 10.0 {
            flat(RED)
        } else {
            flat(YELLOW)
        };
    }
    // The medallion.
    let d = dist(fx as f32, y as f32, LANCET_X, MEDAL_Y as f32);
    if d <= 17.0 {
        return if d > 16.0 || (d > 12.0 && d <= 13.0) {
            LEAD
        } else if d > 13.0 {
            flat(BROWN)
        } else {
            flat(BLUE)
        };
    }
    match quarry((2 * fx - 257).abs(), 2 * (y - MEDAL_Y), 24) {
        Some((row, n)) => quarry_paint(row, n),
        None => LEAD,
    }
}

/// The small window off to each side: diamond panes round a red roundel
/// with a gold lozenge in it.
fn side_light(fx: i32, y: i32) -> Paint {
    let d = dist(fx as f32, y as f32, SIDE_X, SIDE_Y as f32);
    if d <= 9.0 {
        let v = (fx as f32 - SIDE_X).abs() + (y - SIDE_Y).abs() as f32;
        return if d > 8.0 {
            LEAD
        } else if d > 6.0 {
            flat(BROWN)
        } else if d > 5.0 {
            LEAD
        } else if v <= 3.0 {
            flat(YELLOW)
        } else {
            flat(RED)
        };
    }
    match quarry((2 * fx - 117).abs(), 2 * (y - SIDE_Y), 20) {
        Some((row, n)) => quarry_paint(row + 1, n),
        None => LEAD,
    }
}

/// The lighter glass of the same hue. The EGA card's colours come in two
/// rows of eight, dark then bright, in the same order: so the bright twin
/// of a dark colour is always 8 further on. Yellow, already bright, goes to
/// white.
fn brighter(c: u8) -> u8 {
    match c {
        BLUE..=LGRAY => c + 8,
        YELLOW => WHITE,
        _ => c,
    }
}

/// Which hue a colour belongs to: a dark colour and its bright twin are the
/// same glass in different light. 0 means "not glass" (black, dark grey).
fn hue_of(c: u8) -> u8 {
    c & 7
}

/// Find every pane: a patch of glass cells of one hue, joined edge to edge.
/// This is a flood fill, the same idea as the paint bucket in a drawing
/// program: start at a cell, spread to its four neighbours of the same hue,
/// and stop at lead.
fn find_panes(c: &Canvas, is_glass: &[bool]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; is_glass.len()];
    let mut panes = Vec::new();
    let mut todo = Vec::new();
    for start in 0..is_glass.len() {
        let hue = hue_of(c.px[start]);
        if seen[start] || !is_glass[start] || hue == 0 {
            continue;
        }
        let mut pane = Vec::new();
        seen[start] = true;
        todo.push(start);
        while let Some(i) = todo.pop() {
            pane.push(i);
            // (Columns counted from the canvas's own left edge here: this
            // only walks from cell to neighbouring cell.)
            let (x, y) = (i as i32 % c.w, i as i32 / c.w);
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if nx < 0 || nx >= c.w || ny < 0 || ny >= c.h {
                    continue;
                }
                let j = (ny * c.w + nx) as usize;
                if !seen[j] && is_glass[j] && hue_of(c.px[j]) == hue {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
        // Slivers of two or three cells would only sparkle like noise, and
        // the big blue grounds behind the star and the emblems are left out
        // too: so much glass changing at once would be a flash, not a
        // shimmer.
        if (4..=300).contains(&pane.len()) {
            panes.push(pane);
        }
    }
    panes
}

// ---------------------------------------------------------------------------
// The moving parts
// ---------------------------------------------------------------------------

/// How many times a second a pane may change. Slow on purpose: this is
/// candlelight wavering, not a flashing sign.
const SHIMMER_RATE: f32 = 1.5;

impl Window {
    /// Light a few panes. Each pane throws its own dice every two thirds of
    /// a second, and each at its own moment (its `phase`), so the window
    /// never changes all at once. Most throws leave the pane alone; some
    /// give it a half-lit look (its colour dithered with the brighter one);
    /// a small pane now and then goes fully bright.
    fn shimmer(&self, c: &mut Canvas) {
        for (n, pane) in self.panes.iter().enumerate() {
            let n = n as i32;
            let phase = hash01(n, self.seed ^ 0x51);
            let frame = tick(self.t + phase / SHIMMER_RATE, SHIMMER_RATE);
            let full = match hash(frame, self.seed.wrapping_add(n.wrapping_mul(7919))) % 14 {
                0 | 1 => false,
                2 if pane.len() < 70 => true,
                _ => continue,
            };
            for &i in pane {
                let (x, y) = (c.left() + i as i32 % c.w, c.top() + i as i32 / c.w);
                if full || (x + y) & 1 == 0 {
                    c.px[i] = brighter(self.still.px[i]);
                }
            }
        }
    }
}

/// The star's slanting rays, growing and shrinking: out over about a second
/// and a half, back over the next. At full stretch their tips and the tips
/// of the star's four points turn white.
fn star_rays(c: &mut Canvas, t: f32) {
    const REACH: [i32; 8] = [3, 4, 5, 6, 7, 6, 5, 4];
    let reach = REACH[tick(t, 2.5).rem_euclid(8) as usize];
    let y = ROSE_Y as i32;
    for k in 3..=reach {
        let p = flat(if k == 7 { WHITE } else { YELLOW });
        for (x, y) in [(159 - k, y - k), (160 + k, y - k), (159 - k, y + k), (160 + k, y + k)] {
            c.put(x, y, p);
        }
    }
    if reach >= 6 {
        for (x, y) in [(159, y - 12), (160, y - 12), (148, y), (171, y), (159, y + 14), (160, y + 14)] {
            c.put(x, y, flat(WHITE));
        }
    }
}

/// Where the candle flames are, on the left half: (column, top row of the
/// candle). Each has a twin on the right. The first is the tall standing
/// candlestick; the rest are on the altar.
const FLAMES: [(i32, i32); 4] = [(58, 144), (116, 154), (132, 152), (148, 150)];

/// A candle's flame, leaning one way or the other, or standing tall.
fn flame(c: &mut Canvas, x: i32, top: i32, t: f32, seed: i32) {
    let lean = match hash(tick(t, 5.0), seed + x) % 4 {
        0 => -1,
        1 => 1,
        _ => 0,
    };
    c.ellipse(x, top - 3, 1, 2, flat(YELLOW));
    c.put(x + lean, top - 6, flat(YELLOW));
    c.put(x + lean, top - 7, flat(LRED));
    c.rect(x, top - 3, x, top - 2, flat(WHITE));
}

/// Which floor tile a cell is on: (column, row). Column 0 is the tile on
/// the centre line, negative columns are to its left. The tiles get wider
/// toward the bottom of the picture (toward the viewer), which is all the
/// perspective a floor needs.
fn tile(x: i32, y: i32) -> (i32, i32) {
    let near = (y - 120) as f32 / 60.0;
    let col = ((x as f32 - CX) / near / 14.0 + 0.5).floor() as i32;
    let row = match y {
        ..=180 => 0,
        181..=184 => 1,
        185..=188 => 2,
        189..=193 => 3,
        194..=199 => 4,
        // Below the old picture, on a tall screen: a row every seven cells.
        _ => 5 + (y - 200) / 7,
    };
    (col, row)
}

/// The floor's own chequer of dark grey and darker.
fn floor(x: i32, y: i32) -> Paint {
    let (col, row) = tile(x, y);
    if (col.abs() + row) & 1 == 0 {
        flat(DGRAY)
    } else {
        Paint(DGRAY, BLACK)
    }
}

/// The colours the window throws on the floor in front of the altar: each
/// tile in a spreading patch takes a tint of one of the glass colours, and
/// every couple of seconds a tile here or there slips to the next colour,
/// as the light behind the glass shifts.
fn light_pool(c: &mut Canvas, t: f32, seed: i32) {
    const TINTS: [u8; 6] = [BLUE, MAGENTA, RED, BLUE, MAGENTA, RED];
    for y in 181..=c.bottom() {
        for x in c.left()..=c.right() {
            let (col, row) = tile(x, y);
            // Wider the nearer it comes: two tiles more in every row.
            if col.abs() > row + 1 {
                continue;
            }
            // The same tint both sides of the centre line, like the window.
            let n = col.abs() * 8 + row;
            let slipped = hash(tick(t + hash01(n, seed) * 2.0, 0.5), seed + n) % 3 == 0;
            let tint = TINTS[(hash(n, 5) as usize + slipped as usize) % TINTS.len()];
            let dark = (col.abs() + row) & 1 == 1;
            c.put(x, y, Paint(tint, if dark { BLACK } else { DGRAY }));
        }
    }
}

// ---------------------------------------------------------------------------
// The still picture
// ---------------------------------------------------------------------------

/// The stonework and furniture that is the same left and right, cell by
/// cell: pillars, the frames round the windows, sills, the altar, the wall
/// and the floor. Whatever is glass has already been dealt with.
fn masonry(x: i32, y: i32) -> Paint {
    let fx = fold(x);
    let stone = Paint(LGRAY, DGRAY);

    // ---- The altar: a white cloth over a dark red frontal with gold bands.
    if (162..=180).contains(&y) && fx >= 101 {
        if y <= 163 {
            return flat(if y == 162 { WHITE } else { LGRAY });
        }
        if fx >= 104 {
            // The cloth's lace edge: a white row, then teeth.
            if y == 164 || (y == 165 && fx % 4 < 2) {
                return flat(WHITE);
            }
            if y == 180 || fx == 104 {
                return LEAD;
            }
            if y == 179 {
                // Fringe.
                return if fx & 1 == 0 { flat(YELLOW) } else { LEAD };
            }
            let gold = Paint(YELLOW, BROWN);
            if y == 178 || (129..=131).contains(&fx) {
                return gold;
            }
            // A gold star in the middle, echoing the one in the rose.
            if star(x as f32 - CX, (y - 171) as f32, 9.0, 6.0) || dist(x as f32, y as f32, CX, 171.0) <= 2.3 {
                return flat(YELLOW);
            }
            return Paint(RED, BLACK);
        }
    }

    // ---- The floor.
    if y >= 177 {
        return floor(x, y);
    }

    // ---- A pillar at each edge: three round shafts side by side, each
    // lit on the side facing the window and in shadow on the other.
    if fx <= 29 && ((40..=47).contains(&y) || (169..=176).contains(&y)) {
        // The capital at the top and the base at the bottom: a wider block.
        let top = if y < 100 { 40 } else { 169 };
        return if y == top || y == top + 7 || fx == 29 {
            LEAD
        } else if y == top + 1 {
            flat(LGRAY)
        } else {
            stone
        };
    }
    if fx <= 27 {
        return match fx % 9 {
            0 => LEAD,
            1 | 2 => Paint(DGRAY, BLACK),
            3..=6 => flat(DGRAY),
            7 => stone,
            _ => flat(LGRAY),
        };
    }

    // ---- The big window's stone: a moulding round the arch, and inside it
    // the tracery, the stone left standing between the openings.
    if in_big_arch(x, y, 6.0) {
        return if !in_big_arch(x, y, 5.0) || (in_big_arch(x, y, 1.0) && !in_big_arch(x, y, 0.0)) {
            LEAD
        } else if !in_big_arch(x, y, 3.0) {
            stone
        } else {
            flat(DGRAY)
        };
    }
    if in_side_light(fx, y, 4.0) {
        return if in_side_light(fx, y, 3.0) { stone } else { LEAD };
    }
    // The round window's stone: a moulding like the great window's.
    let d = dist(x as f32, y as f32, CX, OCULUS_Y);
    if d <= 28.0 {
        return if d > 27.0 || d <= 23.5 {
            LEAD
        } else if d > 25.0 {
            stone
        } else {
            flat(DGRAY)
        };
    }

    // ---- Sills: a lit top edge, a shadow line beneath.
    for (from, top) in [(86, 137), (40, 129)] {
        let to = if from == 40 { 77 } else { W };
        if (from..=to).contains(&fx) && (top..=top + 4).contains(&y) {
            return if y == top {
                flat(LGRAY)
            } else if y == top + 4 {
                LEAD
            } else {
                stone
            };
        }
    }

    // ---- The wall: courses of big blocks, dark grey dithered with black
    // so it is night in here but not a black void. Every other course is
    // shifted half a block, as a mason lays them.
    // (`div_euclid` and `rem_euclid`, so the courses go on evenly above
    // y = 0, where a tall screen looks.)
    let course = y.div_euclid(8);
    let along = fx + if course & 1 == 0 { 0 } else { 10 };
    if y.rem_euclid(8) == 0 || along % 20 == 0 {
        return LEAD; // mortar, in shadow
    }
    match hash(along / 20, course) % 9 {
        // Some blocks catch a little light along their top edge, so the
        // wall is not one even grid.
        0 | 1 if y.rem_euclid(8) == 1 => flat(DGRAY),
        _ => Paint(DGRAY, BLACK),
    }
}

/// Draws things that come in pairs, one each side of the centre line. The
/// shapes are given as for the left one; `Side(true)` flips them across.
///
/// The second number is which stretch of wall: 0 is the old picture, and 1,
/// 2, 3... are the `BAY`-wide stretches beyond its edge, counting outwards,
/// each the mirror image of the one before (see `fold`). A shape given for
/// the old picture's left edge lands in the matching place in any of them.
#[derive(Clone, Copy)]
struct Side(bool, i32);

impl Side {
    fn x(self, x: i32) -> i32 {
        let x = match self.1 {
            0 => x,
            // How far outside the old left edge: odd stretches are a mirror
            // of the old edge strip, even ones the right way round again.
            k if k % 2 == 1 => -1 - (BAY * (k - 1) + x),
            k => -1 - (BAY * k - 1 - x),
        };
        if self.0 {
            W - 1 - x
        } else {
            x
        }
    }

    fn put(self, c: &mut Canvas, x: i32, y: i32, p: Paint) {
        c.put(self.x(x), y, p);
    }

    fn rect(self, c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, p: Paint) {
        let (a, b) = (self.x(x0), self.x(x1));
        c.rect(a.min(b), y0, a.max(b), y1, p);
    }

    fn ellipse(self, c: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, p: Paint) {
        c.ellipse(self.x(cx), cy, rx, ry, p);
    }

    /// The glow a flame throws on the wall behind it: a warm disc, brighter
    /// close in. Only rows from `y0` to `y1` are touched, so the glow does
    /// not paint over a sill or the altar.
    fn glow(self, c: &mut Canvas, cx: i32, cy: i32, y0: i32, y1: i32, hue: u8) {
        for y in (cy - 8).max(y0)..=(cy + 8).min(y1) {
            for x in cx - 8..=cx + 8 {
                let d = dist(x as f32, y as f32, cx as f32, cy as f32);
                if d <= 3.5 {
                    self.put(c, x, y, Paint(hue, RED));
                } else if d <= 7.5 {
                    self.put(c, x, y, Paint(hue, BLACK));
                }
            }
        }
    }
}

/// The picture in the left medallion: a lit candle with holly at its foot.
/// Drawn twice over: first in black, nudged one cell each way, which leaves
/// a black line all round it (the lead a glazier would put there), then in
/// its colours on top. `lead` says which of the two this call is.
fn candle_emblem(c: &mut Canvas, dx: i32, dy: i32, lead: bool) {
    let ink = |col: u8| if lead { LEAD } else { flat(col) };
    c.rect(128 + dx, 98 + dy, 129 + dx, 99 + dy, ink(YELLOW)); // flame
    c.rect(127 + dx, 100 + dy, 130 + dx, 103 + dy, ink(YELLOW));
    c.rect(128 + dx, 104 + dy, 129 + dx, 104 + dy, ink(YELLOW));
    c.rect(127 + dx, 107 + dy, 130 + dx, 114 + dy, ink(WHITE)); // candle
    c.rect(124 + dx, 115 + dy, 133 + dx, 116 + dy, ink(BROWN)); // holder
    c.ellipse(121 + dx, 112 + dy, 2, 1, ink(LGREEN)); // holly leaves
    c.ellipse(136 + dx, 112 + dy, 2, 1, ink(LGREEN));
    if !lead {
        c.rect(128, 101, 129, 103, flat(WHITE)); // the flame's heart
        c.rect(130, 107, 130, 114, flat(LGRAY)); // the candle's shaded side
        c.rect(124, 115, 133, 115, flat(YELLOW));
        for (x, y) in [(125, 112), (132, 112), (124, 110), (133, 110)] {
            c.put(x, y, flat(LRED)); // berries
        }
    }
}

/// The picture in the right medallion: a white dove flying toward the
/// middle of the window with a green sprig in its beak. Outlined the same
/// way as the candle.
fn dove_emblem(c: &mut Canvas, dx: i32, dy: i32, lead: bool) {
    let ink = |col: u8| if lead { LEAD } else { flat(col) };
    c.ellipse(191 + dx, 110 + dy, 6, 3, ink(WHITE)); // body
    c.ellipse(184 + dx, 106 + dy, 2, 2, ink(WHITE)); // head
    c.poly(&[(189 + dx, 109 + dy), (193 + dx, 99 + dy), (197 + dx, 109 + dy)], ink(WHITE)); // wing
    c.poly(&[(195 + dx, 109 + dy), (201 + dx, 106 + dy), (201 + dx, 113 + dy)], ink(WHITE)); // tail
    if !lead {
        c.put(181, 106, flat(YELLOW)); // beak
        c.put(184, 105, LEAD); // eye
        c.line(191, 108, 194, 102, LGRAY); // a feather line on the wing
        for (x, y) in [(180, 107), (180, 108), (181, 108), (179, 109)] {
            c.put(x, y, flat(LGREEN)); // the sprig
        }
    }
}

/// THE EASTER EGG. In about three showings in ten the two medallions hold
/// not the candle and the dove but two droids, done as a glazier would do
/// them: a small domed one in white and blue on the left, and the head and
/// shoulders of a tall golden one on the right. Outlined in lead the same
/// way as the candle.
fn small_droid_emblem(c: &mut Canvas, dx: i32, dy: i32, lead: bool) {
    let ink = |col: u8| if lead { LEAD } else { flat(col) };
    // Its two legs, and the feet they end in.
    for x in [120, 135] {
        c.rect(x + dx, 104 + dy, x + 2 + dx, 114 + dy, ink(WHITE));
        c.rect(x - 1 + dx, 115 + dy, x + 3 + dx, 116 + dy, ink(LGRAY));
    }
    // The dome, the barrel of its body, and the foot in the middle.
    c.ellipse(128 + dx, 102 + dy, 5, 4, ink(LGRAY));
    c.ellipse(129 + dx, 102 + dy, 5, 4, ink(LGRAY));
    c.rect(124 + dx, 103 + dy, 133 + dx, 113 + dy, ink(WHITE));
    c.rect(126 + dx, 114 + dy, 131 + dx, 116 + dy, ink(LGRAY));
    if !lead {
        c.rect(125, 100, 132, 100, flat(BLUE)); // the band round the dome
        c.rect(127, 98, 128, 99, flat(BLUE));
        c.rect(130, 101, 131, 102, flat(BLACK)); // its eye
        c.put(127, 102, flat(LRED)); // and the little red light
        c.rect(124, 103, 133, 103, flat(LGRAY)); // where dome meets body
        c.rect(125, 105, 127, 106, flat(BLUE)); // panels down the front
        c.rect(130, 105, 132, 106, flat(BLUE));
        c.rect(128, 108, 129, 112, flat(BLUE));
        c.rect(125, 109, 126, 111, flat(LGRAY));
        c.rect(131, 109, 132, 111, flat(LGRAY));
        for x in [121, 136] {
            c.rect(x, 106, x, 112, flat(BLUE)); // a stripe down each leg
        }
    }
}

fn tall_droid_emblem(c: &mut Canvas, dx: i32, dy: i32, lead: bool) {
    let ink = |col: u8| if lead { LEAD } else { flat(col) };
    // Shoulders and chest, the neck, and the head.
    c.poly(&[(181 + dx, 117 + dy), (184 + dx, 110 + dy), (197 + dx, 110 + dy), (200 + dx, 117 + dy)], ink(YELLOW));
    c.rect(189 + dx, 107 + dy, 192 + dx, 110 + dy, ink(BROWN));
    c.ellipse(190 + dx, 102 + dy, 4, 5, ink(YELLOW));
    c.ellipse(191 + dx, 102 + dy, 4, 5, ink(YELLOW));
    if !lead {
        // Round eyes, each a white light in a dark ring; a slot of a mouth.
        for x in [188, 192] {
            c.rect(x, 101, x + 1, 102, flat(BROWN));
            c.put(x, 101, flat(WHITE));
        }
        c.rect(189, 105, 192, 105, flat(BROWN));
        c.rect(194, 99, 195, 105, Paint(YELLOW, BROWN)); // the shaded side of the head
        c.rect(186, 98, 195, 98, flat(BROWN)); // a band across the brow
        c.rect(189, 108, 192, 108, flat(BLACK)); // the wires of the neck
        // The chest: a ring in the middle, shading at the right.
        c.ellipse(190, 114, 2, 2, flat(BROWN));
        c.rect(190, 113, 191, 114, flat(YELLOW));
        c.poly(&[(195, 111), (197, 111), (199, 116), (196, 116)], Paint(YELLOW, BROWN));
        c.rect(184, 111, 196, 111, flat(WHITE)); // light along the shoulders
    }
}

/// Draw the whole still picture, and return the panes of glass found in it.
/// `droids` says whether this is one of the showings with the easter egg in
/// its medallions.
fn cathedral(c: &mut Canvas, droids: bool) -> Vec<Vec<usize>> {
    // ---- Stone and glass, cell by cell -------------------------------------
    let mut is_glass = vec![false; c.px.len()];
    for y in c.top()..=c.bottom() {
        for x in c.left()..=c.right() {
            if let Some(p) = leaded(x, y) {
                c.put(x, y, p);
                is_glass[c.at(x, y).expect("on the picture")] = true;
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(i, j)| glass(x + i, y + j).is_some()) {
                // Stone right at the edge of an opening catches the light
                // coming through it: a pale rim that makes the tracery read
                // as carved stone.
                c.put(x, y, flat(LGRAY));
            } else {
                c.put(x, y, masonry(x, y));
            }
        }
    }

    // ---- The pictures in the two medallions --------------------------------
    let (left, right): (fn(&mut Canvas, i32, i32, bool), fn(&mut Canvas, i32, i32, bool)) =
        if droids { (small_droid_emblem, tall_droid_emblem) } else { (candle_emblem, dove_emblem) };
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        left(c, dx, dy, true);
        right(c, dx, dy, true);
    }
    left(c, 0, 0, false);
    right(c, 0, 0, false);

    // The glass is finished: find the panes before anything else is drawn.
    let panes = find_panes(c, &is_glass);

    // ---- Everything that comes in pairs ------------------------------------
    for side in [Side(false, 0), Side(true, 0)] {
        // A wreath hung on each pillar, with a red bow.
        for a in 0..24 {
            let ang = a as f32 * std::f32::consts::TAU / 24.0;
            let p = if a % 3 == 0 { Paint(LGREEN, GREEN) } else { flat(GREEN) };
            side.ellipse(c, (14.0 + ang.cos() * 7.0).round() as i32, (80.0 + ang.sin() * 7.0).round() as i32, 2, 2, p);
        }
        for a in [1, 5, 9, 15, 19, 22] {
            let ang = a as f32 * std::f32::consts::TAU / 24.0;
            side.put(c, (14.0 + ang.cos() * 7.0).round() as i32, (80.0 + ang.sin() * 7.0).round() as i32, flat(LRED));
        }
        side.rect(c, 10, 87, 18, 89, flat(RED));
        side.rect(c, 10, 90, 11, 94, flat(RED));
        side.rect(c, 17, 90, 18, 94, flat(RED));
        side.rect(c, 13, 87, 15, 89, flat(LRED));

        sanctuary_lamp(c, side);

        // Evergreen laid along the big window's sill, with berries.
        for x in 88..=159 {
            let top = 136 - (hash(x / 2, 11) % 3) as i32;
            for y in top..=138 {
                let p = if y == top { Paint(LGREEN, GREEN) } else { flat(GREEN) };
                side.put(c, x, y, p);
            }
            if hash(x, 9) % 8 == 0 {
                side.put(c, x, 137, flat(LRED));
            }
        }

        candlestick(c, side);

        // Three candles on each half of the altar, taller toward the middle.
        for &(x, top) in &FLAMES[1..] {
            side.glow(c, x, top - 3, 142, 161, BROWN);
        }
        for &(x, top) in &FLAMES[1..] {
            side.rect(c, x - 1, top, x + 1, 159, flat(WHITE));
            side.rect(c, x - 1, top, x - 1, 159, flat(LGRAY));
            side.rect(c, x - 2, 160, x + 2, 161, flat(YELLOW));
            side.rect(c, x - 2, 161, x + 2, 161, flat(BROWN));
        }
    }

    // ---- The aisle beyond the old picture, on a wide screen -----------------
    for side in wing_sides(c) {
        sanctuary_lamp(c, side);
        candlestick(c, side);
    }
    panes
}

/// The stretches of wall beyond the old picture's edges that this canvas is
/// wide enough to show any of, left and right.
fn wing_sides(c: &Canvas) -> Vec<Side> {
    let mut sides = Vec::new();
    let mut k = 1;
    while BAY * (k - 1) < -c.left() {
        sides.push(Side(false, k));
        sides.push(Side(true, k));
        k += 1;
    }
    sides
}

fn sanctuary_lamp(c: &mut Canvas, side: Side) {
    // A sanctuary lamp hanging on its chain above each small window:
    // red glass with a flame inside, and its glow on the wall.
    // (Its chain comes down from the top of the picture, however far up
    // that is.)
    side.glow(c, 58, 33, TOP, 43, RED);
    for y in c.top() + TOP..28 {
        side.put(c, 58, y, flat(if y & 1 == 0 { LGRAY } else { DGRAY }));
    }
    side.rect(c, 56, 28, 60, 29, flat(YELLOW));
    side.rect(c, 55, 30, 61, 35, Paint(LRED, RED));
    side.rect(c, 56, 36, 60, 36, Paint(LRED, RED));
    side.rect(c, 57, 37, 59, 38, flat(YELLOW));
    side.put(c, 58, 39, flat(BROWN));
    side.rect(c, 58, 31, 58, 34, flat(YELLOW));
    side.put(c, 58, 33, flat(WHITE));
}

fn candlestick(c: &mut Canvas, side: Side) {
    // The tall standing candlestick under each small window.
    side.glow(c, 58, 141, 134, 176, BROWN);
    side.rect(c, 57, 156, 59, 180, flat(BROWN)); // shaft
    side.rect(c, 59, 156, 59, 180, flat(YELLOW));
    side.ellipse(c, 58, 167, 3, 2, flat(YELLOW)); // knob
    side.rect(c, 57, 167, 57, 167, flat(BROWN));
    side.rect(c, 54, 154, 62, 155, flat(YELLOW)); // drip pan
    side.rect(c, 54, 155, 62, 155, flat(BROWN));
    side.rect(c, 55, 179, 61, 180, flat(BROWN)); // foot
    side.rect(c, 52, 181, 64, 182, flat(YELLOW));
    side.rect(c, 52, 183, 64, 183, LEAD);
    side.rect(c, 57, 144, 59, 153, flat(WHITE)); // candle
    side.rect(c, 57, 144, 57, 153, flat(LGRAY));
}

