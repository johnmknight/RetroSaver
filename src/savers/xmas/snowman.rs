//! The snowman: a moonlit field on Christmas Eve, a snowman in a woolly hat
//! holding a lantern and a broom, a cottage with its windows lit, a fence
//! half buried, a sledge left out, and a robin keeping him company.
//!
//! What moves: the falling snow, the loose end of his scarf in the wind, the
//! smoke from the cottage chimney, the light in the windows and the lantern,
//! the stars (and now and then a shooting star), and the robin, who hops
//! from one fence post to another. Everything else is drawn once and kept.
//!
//! HOW THE PICTURE IS LIT
//!   The moon is up on the left, so everything is bright on its left and
//!   upper side and in shadow on its right and lower side. EGA has no pale
//!   blue-white for snow in shadow, so the shadow is white and light blue
//!   dithered (`SHADE`), and the far hills are light blue and blue. Keeping
//!   to that one rule is what makes flat shapes read as round and solid.
//!
//! ON A WIDE SCREEN
//!   The snowman, the cottage, the moon, the fence and the sledge are the
//!   picture as it was composed for the old 320-cell screen, and stay at the
//!   same places (x from 0 to 319: see `Canvas` in ega.rs). A wider screen
//!   shows more of the same countryside either side: the three lines of the
//!   land carry on (`Lines`), with the ridge wood and the hill's pines along
//!   them; the fence runs on to the left past a frozen pond; a chapel stands
//!   on the hill to the right; and two more big pines frame the far ends.
//!   Where each thing stands does not depend on the width of the screen, so
//!   a wider screen simply sees further.
//!
//! ON A MONITOR TURNED ON ITS SIDE
//!   The screen is narrower than the old picture and nearly twice as tall.
//!   It shows the snowman, the cottage, the fence and the sledge as drawn
//!   (the columns round x = 150), under a tall sky that takes most of the
//!   rows to spare, darker towards the top. The moon, which the narrow
//!   screen would cut in half where it was, rides high in that sky instead
//!   (`moon_of`); the field runs on down to the bottom of the screen.

use super::ega::*;
use super::Scene;

pub fn new(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    let s = seed as i32;
    // On a tall screen: the columns round the snowman and the cottage, with
    // seven tenths of the rows to spare given to the sky.
    let mut still = if height > H { Canvas::fit(width, height, 150, 0.7) } else { Canvas::wide(width) };
    let (left, right) = (still.left(), still.right());
    let (top, bottom, cells) = (still.top(), still.bottom(), still.px.len());
    let lines = Lines::new(left, right);
    picture(&mut still, s, &lines);
    // The stars are found AFTER the picture is drawn, by looking for cells
    // of it that are still untouched sky: see `find_stars`.
    let stars = find_stars(&still, s);
    Box::new(SnowmanScene {
        still,
        stars,
        near: lines.near,
        t: 0.0,
        seed: s,
        // This scene is all outdoors, so the snow falls over the whole of it.
        snow: Snow::new(seed, (70.0 * snow * cells as f32 / (W * H) as f32) as usize, left, top + TOP, right, bottom),
    })
}

struct SnowmanScene {
    /// Everything that does not move.
    still: Canvas,
    /// Where the stars are: x, y, and whether it is one of the big ones.
    stars: Vec<(i32, i32, bool)>,
    /// The line of the foreground field, which the fence posts stand on.
    near: Vec<(i32, i32)>,
    t: f32,
    seed: i32,
    snow: Snow,
}

impl Scene for SnowmanScene {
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
        stars(c, &self.stars, self.t, self.seed);
        shooting_star(c, &self.still, self.t, self.seed);
        if egg(self.seed, 1) {
            spacecraft(c, &self.still, self.t);
        }
        smoke(c, self.t, self.seed);
        windows(c, self.t, self.seed);
        lantern(c, self.t, self.seed);
        scarf_tail(c, self.t);
        robin(c, self.t, self.seed, &self.near);
        // Last, so the flakes fall in front of everything, except his face
        // and hat: a flake landing on a coal eye would look like a mistake.
        self.snow.draw(c, clear_of_face);
    }
}

// ---------------------------------------------------------------------------
// Where things are
// ---------------------------------------------------------------------------

/// Snow in shadow: white and light blue, cell by cell.
const SHADE: Paint = Paint(WHITE, LBLUE);

/// The middle of the moon, in the old picture and on a wide screen.
const OLD_MOON: (i32, i32) = (46, 40);

/// The middle of the moon in this canvas. A tall, narrow one (a monitor on
/// its side) would cut the moon in half where the old picture has it, and
/// has a great deal of sky to put it in: there it is high up, over the
/// cottage.
fn moon_of(c: &Canvas) -> (i32, i32) {
    if c.h > H {
        (98, c.top() + 64)
    } else {
        OLD_MOON
    }
}

/// The snowman's centre line. He stands right of the middle, so the cottage
/// and the moon have the left of the picture to themselves.
const MAN: i32 = 205;
/// The middles of his three snowballs, top to bottom.
const HEAD_Y: i32 = 83;
const CHEST_Y: i32 = 116;
const BELLY_Y: i32 = 160;

/// The top of the cottage chimney, where the smoke starts.
const CHIMNEY: (i32, i32) = (115, 80);

/// The lantern hangs from his left hand; this is the middle of its glass.
const LAMP: (i32, i32) = (163, 109);

/// Where the chapel's tower stands, on the hill to the right of the old
/// picture; and the middle of the frozen pond, in the field to its left.
const CHAPEL: i32 = 392;
const POND: (i32, i32) = (-84, 172);

/// The big foreground pines that only a wide screen shows: x, the row each
/// stands on, height, half-width and number of tiers.
const WING_PINES: [(i32, i32, i32, i32, i32); 2] = [(-160, 188, 132, 30, 6), (480, 187, 118, 27, 5)];

/// The three lines of the land, back to front, each a row of points from the
/// left edge of the old picture to its right: the far ridge, the middle hill
/// the cottage stands on, and the field in the foreground. `Lines` carries
/// each of them on, both ways, for a wider screen.
const RIDGE: [(i32, i32); 7] = [(0, 106), (40, 100), (90, 104), (140, 98), (200, 103), (260, 96), (320, 102)];
const MID: [(i32, i32); 7] = [(0, 122), (50, 116), (110, 120), (170, 128), (230, 122), (280, 126), (320, 120)];
const NEAR: [(i32, i32); 6] = [(0, 152), (60, 146), (130, 153), (200, 148), (260, 152), (320, 146)];

/// How high one of those lines is at `x`: the row of the ground there. Used
/// to stand trees, fence posts and footprints on the land wherever they are.
fn height(edge: &[(i32, i32)], x: i32) -> i32 {
    for pair in edge.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    edge[edge.len() - 1].1
}

/// Fill everything below one of those lines.
fn land(c: &mut Canvas, edge: &[(i32, i32)], p: Paint) {
    let mut pts = edge.to_vec();
    pts.push((edge[edge.len() - 1].0, c.bottom() + 1));
    pts.push((edge[0].0, c.bottom() + 1));
    c.poly(&pts, p);
}

/// The three lines of the land, carried on past both edges of the old
/// picture as far as the canvas goes.
struct Lines {
    ridge: Vec<(i32, i32)>,
    mid: Vec<(i32, i32)>,
    near: Vec<(i32, i32)>,
}

impl Lines {
    fn new(left: i32, right: i32) -> Lines {
        Lines {
            ridge: carry_on(&RIDGE, left, right, 96, 9, 1),
            mid: carry_on(&MID, left, right, 116, 9, 2),
            near: carry_on(&NEAR, left, right, 146, 7, 3),
        }
    }
}

/// One line of the land with more points added before and after it, one
/// every 55 cells, until it reaches from `left` to `right`. Each new point
/// is at a row from `lo` up to (not including) `lo + span`, settled by where
/// it is and not by how wide the screen is (there is always one point beyond
/// each edge, even on the old screen), so the hills are the same hills
/// on every screen. `key` makes the three lines differ.
fn carry_on(edge: &[(i32, i32)], left: i32, right: i32, lo: i32, span: u32, key: i32) -> Vec<(i32, i32)> {
    let row = |x: i32| lo + (hash(x, key + 300) % span) as i32;
    let mut before = Vec::new();
    let mut x = edge[0].0;
    while x > left - 55 {
        x -= 55;
        before.push((x, row(x)));
    }
    let mut pts: Vec<(i32, i32)> = before.into_iter().rev().chain(edge.iter().copied()).collect();
    let mut x = edge[edge.len() - 1].0;
    while x < right + 55 {
        x += 55;
        pts.push((x, row(x)));
    }
    pts
}

/// The colour of the bare sky at a cell.
///
/// The sky is only ever blue or black, but in four strengths: a quarter of
/// the cells blue at the top, half in the middle, three quarters near the
/// horizon, and all of them in the glow round the moon. That is an ORDERED
/// dither: a fixed pattern chosen by the cell's position, the trick the old
/// artists used to get a gradient out of two colours.
///
/// It is a function, not just a drawing step, so that later the stars can
/// ask "is this cell still sky?" by comparing the picture with it.
///
/// `moon` is where the moon is (see `moon_of`). Far above the old picture,
/// where only a tall screen looks, the sky is darker still: one cell in
/// sixteen blue.
fn sky_at(x: i32, y: i32, moon: (i32, i32)) -> u8 {
    let base = if y < -50 {
        0
    } else if y < 44 {
        1
    } else if y < 84 {
        2
    } else {
        3
    };
    let d2 = (x - moon.0).pow(2) + (y - moon.1).pow(2);
    let halo = if d2 <= 17 * 17 {
        2
    } else if d2 <= 22 * 22 {
        1
    } else {
        0
    };
    // One cell in every two-by-two block.
    let dot = x & 1 == 0 && y & 1 == 0;
    let blue = match (base + halo).min(4) {
        0 => x & 3 == 0 && y & 3 == 0,
        1 => dot,
        2 => (x + y) & 1 == 0,
        3 => !dot,
        _ => true,
    };
    if blue {
        BLUE
    } else {
        BLACK
    }
}

/// Can a snowflake be drawn at this cell? Anywhere but on his face and hat.
fn clear_of_face(x: i32, y: i32) -> bool {
    let (fx, fy) = ((x - MAN) as f32 / 17.0, (y - HEAD_Y) as f32 / 16.0);
    let on_head = fx * fx + fy * fy <= 1.0;
    let on_hat = (188..=222).contains(&x) && (48..=76).contains(&y);
    !on_head && !on_hat
}

/// A see-through patch of one colour: only every other cell is painted, so
/// what is underneath shows between. This is how light falling on snow, a
/// glow in the air and thin smoke are done with no colours to spare. With
/// `thin`, only one cell in four is painted, for the faint outer edge.
fn veil(c: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, colour: u8, thin: bool) {
    for y in -ry..=ry {
        for x in -rx..=rx {
            let (fx, fy) = (x as f32 / (rx as f32 + 0.5), y as f32 / (ry as f32 + 0.5));
            let (px, py) = (cx + x, cy + y);
            let on = if thin { px & 1 == 0 && py & 1 == 0 } else { (px + py) & 1 == 0 };
            if on && fx * fx + fy * fy <= 1.0 {
                c.put(px, py, flat(colour));
            }
        }
    }
}

/// One fence post: where it stands and the row of its top. The posts are
/// not all the same height (the seed decides), as on any old fence.
///
/// `near` is the line of the field the post stands on.
fn post(i: i32, seed: i32, near: &[(i32, i32)]) -> (i32, i32) {
    let x = 8 + i * 28;
    (x, height(near, x) - 14 - (hash(i, seed + 40) % 4) as i32)
}

/// How many posts stand in the old picture, counting from its left edge.
/// The fence runs on to the left as far as the screen goes (and one post
/// beyond, so the rails run out of the picture); the robin keeps to these
/// four, by the snowman.
const POSTS: i32 = 4;

// ---------------------------------------------------------------------------
// The moving parts
// ---------------------------------------------------------------------------

/// Pick the stars' places: scatter candidates over the sky, and keep those
/// whose cell and all eight neighbours are still exactly the bare sky, so no
/// star ever shines through a tree, the hat or the moon's glow.
fn find_stars(still: &Canvas, seed: i32) -> Vec<(i32, i32, bool)> {
    let moon = moon_of(still);
    let (top, deep) = (still.top(), 78 - still.top());
    let bare = |x: i32, y: i32| {
        (-1..=1).all(|dy| (-1..=1).all(|dx| still.get(x + dx, y + dy) == sky_at(x + dx, y + dy, moon)))
    };
    // The first 110 tries are the old picture's, over its 320 columns; a
    // wider sky gets more in proportion, out in the wings.
    // (A tall sky is sprinkled afresh, from under the title bar down.)
    (0..110 * still.w / W * deep / 78)
        .filter_map(|i| {
            let x = if top < 0 {
                still.left() + (hash(i, seed + 11) % still.w as u32) as i32
            } else if i < 110 {
                (hash(i, seed + 11) % W as u32) as i32
            } else {
                wing_column(still.left(), still.w, hash(i, seed + 11))
            };
            let y = top + TOP + 2 + (hash(i, seed + 12) % deep as u32) as i32;
            let by_moon = (x - moon.0).pow(2) + (y - moon.1).pow(2) < 24 * 24;
            (bare(x, y) && !by_moon).then_some((x, y, i % 8 == 0))
        })
        .collect()
}

/// The stars, twinkling: twice a second each has a one in five chance of
/// being dim. The big ones are a small cross that shrinks to a dot.
fn stars(c: &mut Canvas, list: &[(i32, i32, bool)], t: f32, seed: i32) {
    let frame = tick(t, 2.0);
    for (i, &(x, y, big)) in list.iter().enumerate() {
        let dim = hash(i as i32 + frame * 31, seed + 13) % 5 == 0;
        if big {
            c.put(x, y, flat(if dim { LGRAY } else { WHITE }));
            if !dim {
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    c.put(x + dx, y + dy, flat(LCYAN));
                }
            }
        } else {
            let bright = if i % 4 == 3 { LCYAN } else { WHITE };
            c.put(x, y, flat(if dim { DGRAY } else { bright }));
        }
    }
}

/// Every so often a shooting star crosses the top of the sky: a bright head
/// and a tail that fades behind it. It is drawn only on cells that are bare
/// sky, so it passes BEHIND the trees and the snowman.
fn shooting_star(c: &mut Canvas, still: &Canvas, t: f32, seed: i32) {
    const EVERY: f32 = 19.0;
    const AFTER: f32 = 7.0;
    let n = (t / EVERY).floor() as i32;
    let since = t - n as f32 * EVERY - AFTER;
    let frame = tick(since, 12.0);
    if since < 0.0 || frame >= 9 {
        return;
    }
    // Anywhere across the sky that leaves it room to fall.
    let x0 = still.left() + 96 + (hash(n, seed + 60) % (still.w as u32 - 170)) as i32;
    let y0 = still.top() + 15 + (hash(n, seed + 61) % 9) as i32;
    let moon = moon_of(still);
    for k in 0..8 {
        let (x, y) = (x0 + frame * 5 - k, y0 + frame * 2 - k * 2 / 5);
        if still.get(x, y) == sky_at(x, y, moon) {
            c.put(x, y, flat(if k < 2 { WHITE } else if k < 5 { LGRAY } else { DGRAY }));
        }
    }
}

/// Chimney smoke: six puffs, each rising, growing and thinning as it is
/// carried off to the right, then starting again at the chimney. Time is
/// stepped four times a second, so the puffs move in small jumps.
fn smoke(c: &mut Canvas, t: f32, seed: i32) {
    const LIFE: f32 = 6.0;
    let now = tick(t, 4.0) as f32 / 4.0;
    // Oldest first, so a young, solid puff is drawn over an old thin one.
    for n in (0..6).rev() {
        let clock = now + n as f32;
        let (age, birth) = (clock % LIFE, (clock / LIFE).floor() as i32);
        let wander = (hash(birth, seed + 70 + n) % 5) as i32 - 2;
        // The wind has more hold the higher the puff is, so the drift
        // sideways grows with the square of its age.
        let x = CHIMNEY.0 + (age * age * 0.9) as i32 + (wander as f32 * age / LIFE) as i32;
        let y = CHIMNEY.1 - 1 - (age * 6.0) as i32;
        let r = 1 + (age * 0.8) as i32;
        if age < 1.5 {
            c.ellipse(x, y, r, r, flat(LGRAY));
        } else if age < 3.2 {
            c.ellipse(x, y, r, r - 1, Paint(LGRAY, DGRAY));
        } else if age < 4.8 {
            veil(c, x, y, r, r - 1, LGRAY, false);
        } else {
            veil(c, x, y, r, r - 2, DGRAY, false);
        }
    }
}

/// The two cottage windows, lit from inside by a fire we cannot see: mostly
/// yellow, now and then dipping to orange or flaring up paler.
fn windows(c: &mut Canvas, t: f32, seed: i32) {
    let frame = tick(t, 3.0);
    for x in [85, 113] {
        let glass = match hash(frame, seed + x) % 7 {
            0 => Paint(YELLOW, LRED),
            1 => Paint(YELLOW, WHITE),
            _ => flat(YELLOW),
        };
        c.rect(x, 113, x + 8, 120, glass);
        // The glazing bars, dark against the light.
        c.line(x + 4, 113, x + 4, 120, BROWN);
        c.line(x, 116, x + 8, 116, BROWN);
    }
}

/// The lantern and its glow. The glow is two veils of yellow, the outer one
/// coming and going as the flame gutters; the lantern is drawn over them.
fn lantern(c: &mut Canvas, t: f32, seed: i32) {
    let (x, y) = LAMP;
    let flick = hash(tick(t, 4.0), seed + 80) % 4;
    if flick != 0 {
        veil(c, x, y, 13, 11, YELLOW, true);
    }
    veil(c, x, y, 8 + (flick == 3) as i32, 7, YELLOW, false);
    // The ring it hangs by, the cap, the glass in its frame, and the base.
    c.line(x, y - 10, x, y - 7, LGRAY);
    c.rect(x - 2, y - 7, x + 2, y - 6, flat(DGRAY));
    c.rect(x - 4, y - 5, x + 4, y + 4, flat(BLACK));
    c.rect(x - 3, y - 4, x + 3, y + 3, flat(YELLOW));
    c.rect(x - 4, y + 4, x + 4, y + 5, flat(DGRAY));
    c.line(x - 3, y - 5, x + 3, y - 5, DGRAY);
    // The flame: a white heart with a red tip that leans as it flickers.
    let lean = flick as i32 % 3 - 1;
    c.rect(x, y, x, y + 2, flat(WHITE));
    c.put(x - 1, y + 2, flat(WHITE));
    c.put(x + 1, y + 2, flat(WHITE));
    c.put(x + lean, y - 1, flat(LRED));
    c.put(x + lean, y - 2, flat(LRED));
}

/// The two colours of the scarf, in bands four cells wide.
fn stripe(i: i32) -> u8 {
    if (i.rem_euclid(8)) < 4 {
        RED
    } else {
        YELLOW
    }
}

/// The loose end of the scarf, streaming out to the right in the wind. It
/// is a ribbon five cells deep whose height along its length follows a
/// wave; the wave has three positions and the scarf goes through them there
/// and back, five times a second. The far end swings widest, as a real
/// scarf's does, because nothing holds it.
fn scarf_tail(c: &mut Canvas, t: f32) {
    const LENGTH: i32 = 22;
    let pose = [0.0, 1.0, 2.0, 1.0][tick(t, 5.0).rem_euclid(4) as usize];
    let row = |i: i32| {
        let along = i as f32;
        let wave = (along * 0.42 - pose * 1.5).sin() * (0.5 + along * 0.13);
        97 - i / 6 + wave.round() as i32
    };
    for i in 0..LENGTH {
        let (x, y) = (222 + i, row(i));
        c.put(x, y - 1, flat(BLACK));
        for k in 0..5 {
            c.put(x, y + k, flat(stripe(i + 2)));
        }
        c.put(x, y + 5, flat(BLACK));
    }
    // The end of it: a dark edge and a fringe of tassels.
    let (x, y) = (222 + LENGTH, row(LENGTH - 1));
    c.line(x, y, x, y + 4, BLACK);
    for k in [0, 2, 4] {
        c.put(x + 1, y + k, flat(YELLOW));
        c.put(x + 2, y + k, flat(YELLOW));
    }
}

/// The robin. He sits on a fence post, and every few seconds flutters to
/// another one (or stays, if the dice pick the same post). While sitting he
/// now and then bobs down.
fn robin(c: &mut Canvas, t: f32, seed: i32, near: &[(i32, i32)]) {
    const EVERY: f32 = 6.5;
    const HOP: f32 = 0.7;
    let n = (t / EVERY).floor() as i32;
    let since = t - n as f32 * EVERY;
    let perch = |n: i32| {
        let (x, top) = post((hash(n, seed + 90) % POSTS as u32) as i32, seed, near);
        (x, top - 4)
    };
    let (from, to) = (perch(n - 1), perch(n));
    if from != to && since < HOP {
        // In the air: along a straight line from post to post, lifted into
        // an arc, in a few stepped positions.
        let f = (tick(since, 10.0) as f32 + 0.5) / (HOP * 10.0);
        let x = from.0 as f32 + (to.0 - from.0) as f32 * f;
        let y = from.1 as f32 + (to.1 - from.1) as f32 * f - 4.0 * f * (1.0 - f) * 12.0;
        bird(c, x as i32, y as i32, if to.0 > from.0 { 1 } else { -1 }, true);
    } else {
        // Sitting: he looks towards the snowman most of the time.
        let look = if hash(tick(t, 0.5), seed + 91) % 4 == 0 { -1 } else { 1 };
        let bob = (hash(tick(t, 3.0), seed + 92) % 6 == 0) as i32;
        bird(c, to.0, to.1 + bob, look, false);
    }
}

/// The robin himself, his feet at (x, y), facing right (`dir` 1) or left
/// (-1). He is only nine cells long, so every cell counts: the red breast
/// is what says "robin".
fn bird(c: &mut Canvas, x: i32, y: i32, dir: i32, flying: bool) {
    c.ellipse(x, y - 3, 3, 2, flat(BROWN));
    c.ellipse(x + 2 * dir, y - 6, 1, 1, flat(BROWN));
    // Breast and face.
    for (dx, dy) in [(1, -4), (2, -4), (3, -4), (1, -3), (2, -3), (3, -3), (1, -2), (2, -2), (3, -5)] {
        c.put(x + dx * dir, y + dy, flat(LRED));
    }
    c.put(x, y - 1, flat(WHITE));
    c.put(x + dir, y - 1, flat(WHITE));
    c.put(x + 2 * dir, y - 6, flat(BLACK)); // eye
    c.put(x + 4 * dir, y - 6, flat(YELLOW)); // beak
    c.put(x - 4 * dir, y - 4, flat(BROWN)); // tail
    c.put(x - 5 * dir, y - 5, flat(BROWN));
    if flying {
        // Wings up.
        c.line(x - dir, y - 5, x - 2 * dir, y - 9, BROWN);
        c.line(x, y - 5, x - dir, y - 9, DGRAY);
    } else {
        c.put(x - dir, y - 3, flat(DGRAY)); // folded wing
        c.put(x - 2 * dir, y - 3, flat(DGRAY));
        c.put(x, y, flat(BLACK)); // legs
        c.put(x + dir, y, flat(BLACK));
    }
}

// ---------------------------------------------------------------------------
// The still picture
// ---------------------------------------------------------------------------

/// A pine with snow on its boughs, standing on row `base`. It is a stack of
/// triangles, each wider than the one above; `half` is half the width of
/// the lowest. A `near` tree gets a lit left side; far ones are all in the
/// dark dither, which pushes them back.
fn pine(c: &mut Canvas, x: i32, base: i32, tall: i32, half: i32, tiers: i32, near: bool) {
    let stem = near as i32;
    c.rect(x - 1 - stem, base - 8, x + 1 + stem, base + 2, flat(BROWN));
    c.rect(x + 1, base - 8, x + 1 + stem, base + 2, Paint(BROWN, BLACK));
    let (top, step) = (base - tall, (tall - 5) / (tiers + 1));
    // Lowest tier first, so each tier's skirt hangs over the one below.
    for k in (0..tiers).rev() {
        let (t, h, hw) = (top + k * step, step * 2, half * (k + 1) / tiers + 1);
        // A black triangle one row lower leaves a line of shadow under the
        // skirt, which is what separates one tier from the next.
        c.poly(&[(x, t), (x - hw - 1, t + h + 1), (x + hw + 2, t + h + 1)], flat(BLACK));
        c.poly(&[(x, t), (x - hw, t + h), (x + hw + 1, t + h)], Paint(GREEN, BLACK));
        if near {
            c.poly(&[(x, t), (x - hw, t + h), (x - hw / 5, t + h)], flat(GREEN));
        }
        // The snow lying on the tier: a cap with a ragged lower edge, white
        // on the moon's side and in shadow on the other. A point is given
        // as how far down the tier it is and how far out, in hundredths.
        let at = |down: i32, out: i32| (x + hw * out / 100, t + h * down / 100);
        // (The tier above will cover the top half of it, leaving a ragged
        // band of snow along the boughs.)
        c.poly(&[(x, t - 1), at(76, -76), at(58, -42), at(80, -20), at(60, 0)], flat(WHITE));
        c.poly(&[(x, t - 1), at(60, 0), at(80, 20), at(58, 42), at(76, 76)], SHADE);
    }
    c.rect(x, top - 2, x, top, flat(WHITE));
}

/// A snowball: a white disc made round by shading. Each cell is coloured by
/// how far it is from the bright spot, which sits up and to the left of the
/// middle, towards the moon: white, then white and grey, then white and
/// blue, then grey and blue along the far edge. A black ring goes round it
/// first, or white snow on white snow would simply vanish.
fn ball(c: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32) {
    c.ellipse(cx, cy, rx + 1, ry + 1, flat(BLACK));
    for dy in -ry..=ry {
        for dx in -rx..=rx {
            let (fx, fy) = (dx as f32 / (rx as f32 + 0.5), dy as f32 / (ry as f32 + 0.5));
            if fx * fx + fy * fy > 1.0 {
                continue;
            }
            let (u, v) = (fx + 0.35, fy + 0.35);
            let d = u * u + v * v;
            let p = if d < 1.0 {
                flat(WHITE)
            } else if d < 1.28 {
                Paint(WHITE, LGRAY)
            } else if d < 1.75 {
                SHADE
            } else {
                Paint(LGRAY, LBLUE)
            };
            c.put(cx + dx, cy + dy, p);
        }
    }
}

/// A twig: a brown line two cells thick.
fn twig(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32) {
    c.line(x0, y0 + 1, x1, y1 + 1, BLACK);
    c.line(x0, y0, x1, y1, BROWN);
}

/// The snowman, all of him that does not move. `wool` is the dark and light
/// colour of his hat, which the seed chooses.
fn snowman(c: &mut Canvas, wool: (u8, u8)) {
    // His shadow, thrown to the right across the field, away from the moon.
    c.ellipse(MAN + 34, 184, 40, 6, SHADE);
    c.ellipse(MAN + 22, 185, 24, 4, Paint(LBLUE, LGRAY));

    // ---- The broom, standing in the snow beside him ------------------------
    c.line(251, 78, 247, 174, BLACK);
    c.line(250, 78, 246, 174, BROWN);
    c.line(249, 78, 245, 174, BROWN);
    c.poly(&[(243, 58), (259, 58), (255, 77), (246, 77)], flat(YELLOW));
    for x in 243..=258 {
        // A ragged top, and darker straws among the yellow.
        let top = 54 + (hash(x, 31) % 5) as i32;
        c.line(x, top, x, 58, YELLOW);
        if hash(x, 32) % 3 == 0 {
            let foot = 246 + (x - 243) * 9 / 15;
            c.line(x, top + 2, foot, 76, BROWN);
        }
    }
    c.rect(245, 75, 255, 78, flat(BLACK));
    c.rect(246, 76, 254, 77, flat(RED));
    c.ellipse(246, 175, 5, 2, SHADE);

    // ---- The three snowballs ------------------------------------------------
    ball(c, MAN, BELLY_Y, 31, 27);
    // The chest throws a shadow on the top of the belly before it is drawn.
    c.ellipse(MAN + 3, BELLY_Y - 22, 17, 3, Paint(LGRAY, LBLUE));
    ball(c, MAN, CHEST_Y, 22, 20);
    ball(c, MAN, HEAD_Y, 15, 14);
    // Snow heaped round his foot, so he sits IN the field and not on it.
    c.ellipse(MAN - 2, 189, 38, 5, flat(WHITE));
    c.ellipse(MAN + 14, 190, 22, 4, SHADE);

    // Coal buttons, each with a glint.
    for y in [CHEST_Y - 6, CHEST_Y + 3, CHEST_Y + 12] {
        c.ellipse(MAN, y, 2, 2, flat(BLACK));
        c.put(MAN - 1, y - 1, flat(LGRAY));
    }

    // ---- Twig arms -----------------------------------------------------------
    // Left: raised, holding the lantern up.
    twig(c, 186, 113, 164, 98);
    twig(c, 175, 105, 172, 97); // a side shoot
    twig(c, 164, 98, 159, 96); // fingers
    twig(c, 164, 98, 161, 93);
    twig(c, 164, 98, 166, 93);
    // Right: out to the broom, fingers round the stick.
    twig(c, 225, 119, 246, 113);
    twig(c, 235, 116, 239, 110);
    twig(c, 246, 113, 252, 110);
    twig(c, 246, 113, 252, 115);

    // ---- The face -------------------------------------------------------------
    for x in [MAN - 6, MAN + 6] {
        c.ellipse(x, HEAD_Y - 3, 1, 1, flat(BLACK));
        c.put(x - 1, HEAD_Y - 4, flat(WHITE));
    }
    // Eyebrows of a sort: a little tilt makes him look pleased.
    c.line(MAN - 8, HEAD_Y - 6, MAN - 5, HEAD_Y - 7, DGRAY);
    c.line(MAN + 5, HEAD_Y - 7, MAN + 8, HEAD_Y - 6, DGRAY);
    // A smile of small coals.
    for (dx, dy) in [(-8, 4), (-6, 6), (-3, 8), (1, 9), (5, 9), (8, 7)] {
        c.rect(MAN + dx, HEAD_Y + dy, MAN + dx + 1, HEAD_Y + dy, flat(BLACK));
    }
    // The carrot: orange is light red and yellow dithered. It points a
    // little to the right and pokes out past the edge of his head.
    c.poly(&[(MAN, HEAD_Y - 1), (MAN, HEAD_Y + 5), (MAN + 17, HEAD_Y + 4)], flat(BLACK));
    c.poly(&[(MAN, HEAD_Y), (MAN, HEAD_Y + 4), (MAN + 16, HEAD_Y + 3)], Paint(LRED, YELLOW));
    c.line(MAN + 1, HEAD_Y + 4, MAN + 14, HEAD_Y + 4, RED);
    c.put(MAN + 4, HEAD_Y + 1, flat(RED));
    c.put(MAN + 8, HEAD_Y + 2, flat(RED));

    // ---- The scarf round his neck ----------------------------------------------
    // (Its loose end is one of the moving parts: see `scarf_tail`.)
    c.ellipse(MAN, 100, 18, 5, flat(BLACK));
    for y in 96..=104 {
        for x in MAN - 17..=MAN + 17 {
            let (fx, fy) = ((x - MAN) as f32 / 17.5, (y - 100) as f32 / 4.5);
            if fx * fx + fy * fy <= 1.0 {
                // The bands lean, as they do on cloth wrapped round.
                c.put(x, y, flat(stripe(x - MAN + (y - 100) / 2 + 64)));
            }
        }
    }
    // The knot at the side, which the loose end streams from.
    c.ellipse(221, 99, 4, 4, flat(BLACK));
    c.ellipse(221, 99, 3, 3, flat(RED));
    c.put(220, 98, flat(LRED));

    // ---- The woolly hat ----------------------------------------------------------
    let (dark, light) = wool;
    // Only the top half of an ellipse is wanted (the dome above the band),
    // so it is filled cell by cell here and stopped at the band's row.
    for y in 54..=68 {
        for x in MAN - 15..=MAN + 15 {
            let (fx, fy) = ((x - MAN) as f32, (y - 70) as f32);
            let inside = |rx: f32, ry: f32| (fx / rx).powi(2) + (fy / ry).powi(2) <= 1.0;
            if inside(13.5, 14.5) {
                c.put(x, y, flat(dark));
            } else if inside(14.5, 15.5) {
                c.put(x, y, flat(BLACK));
            }
        }
    }
    // Ribs of the knitting, and the moonlight on its left.
    for x in [MAN - 8, MAN - 4, MAN, MAN + 4, MAN + 8] {
        for y in 56..68 {
            if c.get(x, y) == dark {
                c.put(x, y, flat(light));
            }
        }
    }
    c.ellipse(MAN - 6, 62, 2, 3, flat(light));
    // The turned-up band, wider than the head, with a knitted pattern.
    c.rect(MAN - 16, 67, MAN + 16, 75, flat(BLACK));
    c.rect(MAN - 15, 68, MAN + 15, 74, flat(RED));
    c.line(MAN - 15, 68, MAN + 15, 68, LRED);
    for x in (MAN - 14..=MAN + 14).step_by(4) {
        c.put(x, 71, flat(WHITE));
        c.put(x + 2, 72, flat(WHITE));
    }
    // The bobble on top, and a dusting of snow that has settled on the wool.
    c.ellipse(MAN, 53, 4, 4, flat(BLACK));
    c.ellipse(MAN, 53, 3, 3, flat(YELLOW));
    c.put(MAN - 1, 52, flat(WHITE));
    c.put(MAN + 1, 55, flat(BROWN));
    c.put(MAN + 2, 54, flat(BROWN));
    for (dx, dy) in [(-9, -9), (-8, -10), (-6, -12), (5, -12), (9, -9)] {
        c.put(MAN + dx, 70 + dy, flat(WHITE));
        c.put(MAN + dx + 1, 70 + dy, flat(WHITE));
    }
}

/// The cottage on the middle hill. Its windows are a moving part (see
/// `windows`); only their dark frames are drawn here.
fn cottage(c: &mut Canvas) {
    // Chimney first, so the snow on the roof lies against its foot.
    c.rect(111, 82, 119, 96, flat(BLACK));
    c.rect(112, 83, 118, 96, flat(RED));
    c.line(112, 86, 118, 86, BLACK);
    c.line(112, 90, 118, 90, BLACK);
    c.put(115, 84, flat(BLACK));
    c.put(113, 88, flat(BLACK));
    c.put(117, 88, flat(BLACK));
    c.rect(110, 80, 120, 82, flat(WHITE));
    c.line(117, 82, 120, 82, LBLUE);
    // Log walls, darker under the eaves.
    c.rect(79, 106, 127, 126, flat(BLACK));
    c.rect(80, 107, 126, 125, flat(BROWN));
    c.rect(80, 107, 126, 111, Paint(BROWN, BLACK));
    for y in [114, 118, 122] {
        c.line(80, y, 126, y, BLACK);
    }
    // The roof, deep in snow: white towards the moon, shadowed on the
    // right, with a dark line under the eave and icicles hanging from it.
    c.poly(&[(72, 111), (84, 91), (123, 91), (135, 111)], flat(BLACK));
    c.poly(&[(74, 109), (85, 92), (122, 92), (133, 109)], flat(WHITE));
    c.poly(&[(108, 92), (122, 92), (133, 109), (116, 109)], SHADE);
    c.line(86, 104, 104, 104, LBLUE);
    c.line(92, 98, 100, 98, LBLUE);
    for x in (77..132).step_by(4) {
        c.line(x, 110, x, 110 + (hash(x, 33) % 3) as i32, WHITE);
    }
    // Window frames and the door, with a wreath on it.
    for x in [84, 112] {
        c.rect(x, 112, x + 10, 121, flat(BLACK));
        c.line(x, 122, x + 10, 122, WHITE); // snow on the sill
    }
    c.rect(99, 112, 107, 126, flat(BLACK));
    c.rect(100, 113, 106, 125, flat(RED));
    c.put(105, 120, flat(YELLOW));
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
        c.put(103 + dx, 116 + dy, flat(LGREEN));
    }
    c.put(103, 117, flat(LRED));
    // Snow drifted against the walls, and the window light lying on it.
    c.ellipse(81, 127, 8, 2, flat(WHITE));
    c.ellipse(124, 127, 9, 2, flat(WHITE));
    c.rect(86, 126, 120, 127, flat(WHITE));
    veil(c, 89, 130, 8, 3, YELLOW, false);
    veil(c, 117, 130, 8, 3, YELLOW, false);
}

/// The fence: rails first, then the posts over their ends. It is drawn
/// before the foreground field, which then buries its feet.
fn fence(c: &mut Canvas, seed: i32, near: &[(i32, i32)]) {
    // The first post is the one just off the left edge of the picture.
    let first = (c.left() - 8).div_euclid(28);
    for i in first..POSTS - 1 {
        let ((x0, t0), (x1, t1)) = (post(i, seed, near), post(i + 1, seed, near));
        for drop in [4, 10] {
            c.line(x0, t0 + drop - 1, x1, t1 + drop - 1, WHITE); // snow along the rail
            c.line(x0, t0 + drop, x1, t1 + drop, BROWN);
            c.line(x0, t0 + drop + 1, x1, t1 + drop + 1, BROWN);
            c.line(x0, t0 + drop + 2, x1, t1 + drop + 2, BLACK);
        }
    }
    // Past the last post one rail has come loose and droops into the snow.
    let (x, top) = post(POSTS - 1, seed, near);
    c.line(x, top + 3, x + 17, top + 13, WHITE);
    c.line(x, top + 4, x + 17, top + 14, BROWN);
    c.line(x, top + 5, x + 17, top + 15, BROWN);
    c.line(x, top + 6, x + 17, top + 16, BLACK);
    for i in first..POSTS {
        let (x, top) = post(i, seed, near);
        c.rect(x - 3, top, x + 3, top + 24, flat(BLACK));
        c.rect(x - 2, top + 1, x + 2, top + 24, flat(BROWN));
        c.rect(x + 1, top + 1, x + 2, top + 24, Paint(BROWN, BLACK));
        c.put(x - 1, top + 6 + (hash(i, seed + 41) % 6) as i32, flat(BLACK)); // a knot in the wood
        // A cap of snow on top.
        c.rect(x - 3, top - 2, x + 3, top, flat(WHITE));
        c.rect(x - 2, top - 3, x + 1, top - 3, flat(WHITE));
        c.line(x + 2, top, x + 3, top, LBLUE);
    }
}

/// The sledge left out in the snow, and the tracks it made coming in.
fn sledge(c: &mut Canvas) {
    c.line(38, 185, 0, 192, LBLUE);
    c.line(34, 181, 0, 187, LBLUE);
    // (On a wide screen the tracks run on to the bottom of the picture.)
    c.line(-1, 192, -43, 200, LBLUE);
    c.line(-1, 187, -73, 200, LBLUE);
    c.ellipse(58, 185, 24, 2, SHADE);
    // Runners, curling up at the front.
    c.line(38, 184, 72, 184, BLACK);
    c.line(38, 183, 72, 183, BROWN);
    c.line(72, 183, 77, 179, BROWN);
    c.line(77, 179, 77, 175, BROWN);
    c.line(77, 175, 73, 173, BROWN);
    for x in [44, 62] {
        c.rect(x, 176, x + 1, 182, flat(BROWN));
        c.line(x + 2, 176, x + 2, 182, BLACK);
    }
    // The seat: red boards with the light along the top.
    c.rect(37, 171, 72, 176, flat(BLACK));
    c.rect(38, 172, 71, 175, flat(RED));
    c.line(38, 172, 71, 172, LRED);
    c.line(38, 174, 71, 174, BLACK);
    // The rope, lying where it was dropped.
    c.line(76, 176, 82, 186, BROWN);
    c.line(82, 186, 92, 188, BROWN);
    c.line(92, 188, 97, 185, BROWN);
}

/// A tuft of dry grass poking through the snow.
fn tuft(c: &mut Canvas, x: i32, y: i32) {
    c.line(x, y, x - 3, y - 6, BROWN);
    c.line(x, y, x, y - 8, BROWN);
    c.line(x + 1, y, x + 4, y - 5, BROWN);
    c.put(x, y - 9, flat(YELLOW));
    c.put(x - 3, y - 7, flat(YELLOW));
}

/// One tree of the wood along the far ridge: tree number `i`, standing at
/// column `x`.
fn ridge_tree(c: &mut Canvas, ridge: &[(i32, i32)], x: i32, i: i32, seed: i32) {
    let tall = 10 + (hash(i, seed + 20) % 10) as i32;
    let (base, hw) = (height(ridge, x.clamp(c.left(), c.right())) + 4, 3 + tall / 5);
    // Every third tree is plain black: a tree further back still.
    let far = i.rem_euclid(3) == 0;
    let p = if far { flat(BLACK) } else { Paint(GREEN, BLACK) };
    c.poly(&[(x, base - tall), (x - hw, base), (x + hw + 1, base)], p);
    if !far {
        c.put(x, base - tall, flat(WHITE));
        c.put(x - 1, base - tall + 2, flat(WHITE));
        c.put(x - 2, base - tall + 5, flat(LGRAY));
    }
}

/// How far apart tree `i` of the ridge wood stands from the next.
fn ridge_gap(i: i32, seed: i32) -> i32 {
    5 + (hash(i, seed + 21) % 5) as i32
}

/// A chapel on the middle hill, away to the right of the old picture: a
/// short tower with a spire, a nave beside it, and candlelight in its
/// narrow windows. `x` is the middle of the tower. Like everything else it
/// is lit from the left, where the moon is.
fn chapel(c: &mut Canvas, x: i32) {
    // The nave: stone walls, a steep roof deep in snow, three lancets.
    c.rect(x + 6, 105, x + 43, 125, flat(BLACK));
    c.rect(x + 7, 106, x + 42, 125, flat(DGRAY));
    c.rect(x + 7, 106, x + 42, 109, Paint(DGRAY, BLACK));
    c.poly(&[(x + 3, 107), (x + 11, 93), (x + 41, 93), (x + 47, 107)], flat(BLACK));
    c.poly(&[(x + 5, 105), (x + 12, 94), (x + 40, 94), (x + 45, 105)], flat(WHITE));
    c.poly(&[(x + 28, 94), (x + 40, 94), (x + 45, 105), (x + 33, 105)], SHADE);
    for ix in (x + 8..x + 45).step_by(4) {
        c.line(ix, 106, ix, 106 + (hash(ix, 34) % 3) as i32, WHITE); // icicles
    }
    for wx in [x + 13, x + 23, x + 33] {
        c.rect(wx - 1, 110, wx + 4, 121, flat(BLACK));
        c.rect(wx, 111, wx + 3, 120, flat(YELLOW));
        c.put(wx, 110, flat(BLACK));
        c.put(wx + 3, 110, flat(BLACK));
        c.rect(wx + 1, 110, wx + 2, 110, flat(YELLOW));
        // A touch of coloured glass at the head of each window.
        c.rect(wx + 1, 112, wx + 2, 113, flat(if wx == x + 23 { LRED } else { LCYAN }));
        c.line(wx, 116, wx + 3, 116, BROWN);
    }

    // The tower in front of the nave's end, and its spire.
    c.rect(x - 8, 92, x + 8, 126, flat(BLACK));
    c.rect(x - 7, 93, x + 7, 126, flat(DGRAY));
    c.rect(x - 7, 93, x - 5, 126, flat(LGRAY));
    c.rect(x + 5, 93, x + 7, 126, Paint(DGRAY, BLACK));
    c.poly(&[(x - 10, 93), (x, 66), (x + 1, 66), (x + 11, 93)], flat(BLACK));
    c.poly(&[(x - 8, 92), (x, 68), (x, 92)], flat(WHITE));
    c.poly(&[(x + 1, 68), (x + 9, 92), (x + 1, 92)], SHADE);
    c.line(x, 59, x, 66, LGRAY);
    c.line(x - 2, 62, x + 2, 62, LGRAY);
    // The belfry opening, a lit window under it, and the door.
    c.rect(x - 2, 97, x + 2, 102, flat(BLACK));
    c.line(x - 1, 99, x + 1, 99, DGRAY);
    c.line(x - 1, 101, x + 1, 101, DGRAY);
    c.rect(x - 1, 106, x + 1, 111, flat(YELLOW));
    c.put(x, 105, flat(YELLOW));
    c.rect(x - 3, 116, x + 3, 126, flat(BLACK));
    c.rect(x - 2, 117, x + 2, 126, flat(BROWN));
    c.put(x, 115, flat(BLACK));
    c.put(x + 1, 121, flat(YELLOW));
    // Snow against the walls, and the window light lying on it.
    c.ellipse(x - 6, 127, 8, 2, flat(WHITE));
    c.ellipse(x + 40, 127, 9, 2, flat(WHITE));
    c.rect(x - 2, 126, x + 38, 127, flat(WHITE));
    for wx in [x + 14, x + 24, x + 34] {
        veil(c, wx, 130, 5, 2, YELLOW, false);
    }
}

/// A frozen pond in the near field, away to the left of the old picture:
/// ice is light cyan and light blue dithered, with white where the moon
/// catches it and a rim of shadowed snow.
fn pond(c: &mut Canvas, x: i32, y: i32) {
    c.ellipse(x, y, 37, 8, SHADE);
    c.ellipse(x, y, 35, 7, Paint(LCYAN, LBLUE));
    c.ellipse(x - 6, y - 1, 22, 3, Paint(LCYAN, WHITE));
    c.line(x - 24, y - 2, x - 8, y - 2, WHITE);
    c.line(x + 2, y + 3, x + 20, y + 3, WHITE);
    c.line(x - 14, y + 4, x - 6, y + 4, LBLUE);
    // The marks of somebody's skates.
    c.line(x - 10, y + 1, x + 12, y - 3, LBLUE);
    c.line(x - 4, y + 2, x + 16, y, LBLUE);
}

fn picture(c: &mut Canvas, seed: i32, lines: &Lines) {
    let (left, right, w) = (c.left(), c.right(), c.w);
    let (top, bottom) = (c.top(), c.bottom());
    let moon = moon_of(c);

    // ---- Sky and moon ---------------------------------------------------------
    for y in top..=bottom {
        for x in left..=right {
            c.put(x, y, flat(sky_at(x, y, moon)));
        }
    }
    // The moon: shaded first, then the lit face a little up and left of it,
    // leaving a grey limb on the lower right, and a few grey seas.
    c.ellipse(moon.0, moon.1, 13, 13, Paint(WHITE, LGRAY));
    c.ellipse(moon.0 - 1, moon.1 - 1, 11, 11, flat(WHITE));
    c.ellipse(moon.0 - 5, moon.1 - 4, 3, 2, flat(LGRAY));
    c.ellipse(moon.0 + 3, moon.1 + 4, 2, 2, flat(LGRAY));
    c.ellipse(moon.0 + 5, moon.1 - 6, 1, 1, flat(LGRAY));
    c.put(moon.0 - 3, moon.1 + 6, flat(LGRAY));
    c.put(moon.0 - 2, moon.1 + 6, flat(LGRAY));

    // ---- The far ridge and the wood along it ---------------------------------
    // The trees are counted rightwards from the old picture's left edge and
    // then leftwards from there, so the wood over the middle is the same on
    // every screen.
    land(c, &lines.ridge, Paint(LBLUE, BLUE));
    let (mut x, mut i) = (-2, 0);
    while x < right + 6 {
        ridge_tree(c, &lines.ridge, x, i, seed);
        x += ridge_gap(i, seed);
        i += 1;
    }
    let (mut x, mut i) = (-2, -1);
    while x > left - 6 {
        x -= ridge_gap(i, seed);
        ridge_tree(c, &lines.ridge, x, i, seed);
        i -= 1;
    }

    // ---- The middle hill, its pines, the cottage and the chapel --------------
    land(c, &lines.mid, SHADE);
    // The moon catches the crest of the hill.
    for pair in lines.mid.windows(2) {
        c.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, WHITE);
        c.line(pair[0].0, pair[0].1 + 1, pair[1].0, pair[1].1 + 1, WHITE);
    }
    // Pines along the hill beyond the old picture, both ways: each a
    // different size, and none where the chapel stands.
    for side in [1, -1] {
        let (mut x, mut n) = (if side > 0 { 342 } else { -34 }, side);
        while x >= left - 20 && x <= right + 20 {
            if !(CHAPEL - 22..=CHAPEL + 58).contains(&x) {
                let tall = 28 + (hash(n, 22) % 24) as i32;
                pine(c, x, height(&lines.mid, x) + 9, tall, tall * 3 / 10, if tall > 40 { 4 } else { 3 }, false);
            }
            x += side * (36 + (hash(n, 23) % 30) as i32);
            n += side;
        }
    }
    pine(c, 138, 132, 44, 13, 4, false);
    pine(c, 54, 126, 34, 10, 3, false);
    pine(c, 24, 131, 52, 15, 4, false);
    pine(c, 262, 132, 30, 9, 3, false);
    cottage(c);
    chapel(c, CHAPEL);

    // ---- The fence, then the field in front that buries its feet -------------
    fence(c, seed, &lines.near);
    land(c, &lines.near, flat(WHITE));
    // Where the field falls away from the moon it is in shadow.
    for pair in lines.near.windows(2) {
        if pair[1].1 > pair[0].1 {
            let (a, b) = (pair[0], pair[1]);
            c.poly(&[a, b, (b.0, b.1 + 7), (a.0 + 12, a.1 + 5)], SHADE);
        }
    }
    // Hollows and ripples in the snow. The first 16 ripples are the old
    // picture's; a wider one has more in proportion, out in its wings.
    c.ellipse(128, 170, 26, 3, SHADE);
    c.ellipse(20, 168, 18, 2, SHADE);
    c.ellipse(150, 194, 30, 3, SHADE);
    pond(c, POND.0, POND.1);
    for i in 0..16 * w / W {
        let x = if i < 16 {
            (hash(i, seed + 50) % (W as u32 - 10)) as i32
        } else {
            wing_column(left, w, hash(i, seed + 50))
        };
        let y = 160 + (hash(i, seed + 51) % 38) as i32;
        let long = 3 + (hash(i, seed + 52) % 4) as i32;
        if (x..=x + long).all(|x| c.get(x, y) == WHITE && c.get(x, y - 1) == WHITE && c.get(x, y + 1) == WHITE) {
            c.line(x, y, x + long, y, LBLUE);
        }
    }
    // On a tall screen the field runs on below the old picture: ripples
    // and a few tufts there too.
    for i in 0..(bottom - H + 1).max(0) / 3 {
        let x = left + (hash(i, seed + 53) % w as u32) as i32;
        let y = H - 4 + (hash(i, seed + 54) % (bottom - H) as u32) as i32;
        let long = 3 + (hash(i, seed + 55) % 5) as i32;
        if (x..=x + long).all(|x| c.get(x, y) == WHITE && c.get(x, y - 1) == WHITE && c.get(x, y + 1) == WHITE) {
            c.line(x, y, x + long, y, LBLUE);
        }
    }

    // Footprints from the cottage door down to where he was built: small
    // and close together far away, bigger and wider apart as they come
    // nearer, which is all the perspective a row of dots needs.
    for i in 0..17 {
        let s = i as f32 / 16.0;
        let wobble = (s * 5.0 + (seed % 7) as f32).sin() * 6.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 } * (1.0 + s * 2.5);
        let x = (107.0 + 62.0 * s + wobble + side) as i32;
        let y = (130.0 + 52.0 * s) as i32;
        let (w, h) = ((1.0 + s * 2.5) as i32, (s * 1.6) as i32);
        c.rect(x, y, x + w, y + h, flat(LBLUE));
        if s > 0.15 {
            c.line(x, y + h + 1, x + w, y + h + 1, BLUE); // the deep side of the print
        }
    }

    sledge(c);
    for k in 0..(bottom - H + 1).max(0) / 14 {
        let x = left + 8 + (hash(k, 58) % (w - 16) as u32) as i32;
        let y = H + 10 + (hash(k, 59) % (bottom - H - 12) as u32) as i32;
        if (-5..=5).all(|d| c.get(x + d, y) == WHITE && c.get(x + d, y - 8) == WHITE) {
            tuft(c, x, y);
        }
    }
    tuft(c, 112, 188);
    tuft(c, 14, 180);
    tuft(c, 268, 172);
    // More tufts out in the wings, where the snow is clean and there is no
    // ice under them.
    for k in 0..(w - W) / 60 {
        let x = left + (hash(k, 56) % w as u32) as i32;
        let y = 166 + (hash(k, 57) % 24) as i32;
        let clean = (-5..=5).all(|d| c.get(x + d, y) == WHITE && c.get(x + d, y - 8) == WHITE);
        if !(0..W).contains(&x) && clean {
            tuft(c, x, y);
        }
    }

    // ---- The big pines of the foreground, and the snowman ---------------------
    // One stands at the right edge of the old picture; a wide screen shows
    // all of it, and two more further off each way.
    for &(x, base, tall, half, tiers) in &WING_PINES {
        if x + half + 8 >= left && x - half - 8 <= right {
            c.ellipse(x + 2, base, half - 4, 4, SHADE);
            pine(c, x, base, tall, half, tiers, true);
        }
    }
    c.ellipse(300, 186, 30, 4, SHADE);
    pine(c, 298, 186, 150, 34, 6, true);
    let wool = [(GREEN, LGREEN), (MAGENTA, LMAGENTA), (CYAN, LCYAN)][(hash(seed, 5) % 3) as usize];
    snowman(c, wool);
}

// ---------------------------------------------------------------------------
// An easter egg: the spacecraft
// ---------------------------------------------------------------------------

/// Seconds into the scene at which the spacecraft comes into view, and how
/// long it takes to cross the sky.
const CRAFT_FROM: f32 = 3.0;
const CRAFT_CROSSING: f32 = 24.0;

/// THE EASTER EGG (see `egg` in ega.rs for how often). In about three
/// showings in ten a spacecraft passes over, high up and far off, the shape
/// of NASA's Orion. It is drawn after the one in Flying Orions, a little
/// smaller: seen three-quarters on, the pale capsule nearest with its blunt
/// nose down and to the left, the service module behind it, and four dark
/// blue solar-panel wings standing out from that like a windmill's sails.
/// It crosses from left to right in a shallow arc, and like the shooting
/// star it is drawn only where the sky is bare, so it goes behind the trees
/// and the snowman's hat.
///
/// One letter a cell: W white, G light grey, C light cyan (the capsule's
/// shaded side), D dark grey (a window, and the service module's shadow),
/// B the wings' panels in light blue, T their tips catching the sun.
const CRAFT: [&str; 11] = [
    "......T....",
    "......B....",
    "T.....B....",
    ".BB..GBD...",
    "...WWGGD...",
    "..WDWWG.B..",
    "..WWDWB..BT",
    "..CWWCB....",
    "...CC.B....",
    "......T....",
    "...........",
];

fn spacecraft(c: &mut Canvas, still: &Canvas, t: f32) {
    // Stepped six times a second, like everything else that moves.
    let along = (tick(t - CRAFT_FROM, 6.0) as f32 / 6.0) / CRAFT_CROSSING;
    if !(0.0..=1.0).contains(&along) {
        return;
    }
    let moon = moon_of(still);
    let (left, right) = (still.left() - 12, still.right() + 12);
    let x = left + ((right - left) as f32 * along) as i32;
    // Highest in the middle of its pass: 8 rows above where it comes in.
    let y = still.top() + 34 - (8.0 * (along * std::f32::consts::PI).sin()) as i32;
    let mut dot = |dx: i32, dy: i32, colour: u8| {
        if still.get(x + dx, y + dy) == sky_at(x + dx, y + dy, moon) {
            c.put(x + dx, y + dy, flat(colour));
        }
    };
    for (row, line) in CRAFT.iter().enumerate() {
        for (col, cell) in line.bytes().enumerate() {
            let colour = match cell {
                b'W' => WHITE,
                b'G' => LGRAY,
                b'C' => LCYAN,
                b'D' => DGRAY,
                b'B' => LBLUE,
                b'T' => LCYAN,
                _ => continue,
            };
            dot(col as i32 - 5, row as i32 - 5, colour);
        }
    }
    // A thruster firing now and then, at the back of the service module.
    if hash(tick(t, 3.0), 61) % 5 == 0 {
        dot(3, -3, YELLOW);
    }
}
