//! The fireplace: a stone hearth on Christmas Eve, stockings hung, a cat
//! asleep on the rug, snow falling past the window.
//!
//! What moves: the fire, the two candle flames, sparks going up the chimney,
//! and the snow outside. Everything else is drawn once and kept.
//!
//! ON A WIDE SCREEN
//!   The hearth, the window and the presents are the picture as it was
//!   composed for the old 320-cell screen and stay where they were (x from
//!   0 to 319: see `Canvas` in ega.rs). A wider screen shows more of the
//!   same room (`wings`): to the left a framed picture, a grandfather clock
//!   whose pendulum swings, and a bookcase; to the right an armchair drawn
//!   up to the fire and a second window with snow falling past it.
//!
//! THE PAINTING, AND AN EASTER EGG
//!   The gilt frame holds one of five paintings, a different one from
//!   showing to showing (`framed`). And in some showings the bookcase is
//!   not what it seems (`SecretDoor`).
//!
//! ON A MONITOR TURNED ON ITS SIDE
//!   The screen is narrower than the old picture and nearly twice as tall.
//!   It shows the hearth as drawn (the columns round x = 200, the middle of
//!   the fireplace), in a taller room: the wall goes on up past the wreath
//!   to a cornice hung with a garland, with a painting in a gilt frame over
//!   the mantel; and the floor comes on towards us, with two more presents
//!   on the boards.

use super::ega::*;
use super::title::holly;
use super::Scene;

pub fn new(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    // On a tall screen: the columns round the fireplace, with a little
    // more than half the rows to spare given to the wall above.
    let mut still = if height > H { Canvas::fit(width, height, 200, 0.55) } else { Canvas::wide(width) };
    // Which painting hangs in the frame this time, and whether this is one
    // of the showings in which the bookcase is a door.
    let picture = (hash(seed as i32, 780) % PAINTINGS as u32) as usize;
    let door = SecretDoor::for_showing(seed as i32);
    room(&mut still, picture, door.is_some());
    let flakes = (26.0 * snow) as usize;
    let dx = SECOND_WINDOW;
    Box::new(Fireplace {
        still,
        t: 0.0,
        seed: seed as i32,
        // The snow lives in the windows' glass: see `GLASS`.
        snow: Snow::new(seed, flakes, GLASS.0, GLASS.1, GLASS.2, GLASS.3),
        snow2: Snow::new(seed ^ 0x5EED, flakes, GLASS.0 + dx, GLASS.1, GLASS.2 + dx, GLASS.3),
        door,
    })
}

struct Fireplace {
    /// Everything that does not move.
    still: Canvas,
    t: f32,
    seed: i32,
    snow: Snow,
    /// The snow outside the second window, which only a wide screen shows.
    snow2: Snow,
    /// In the showings where the bookcase is a door: when it opens. The
    /// bookcase is then a moving part, drawn every frame.
    door: Option<SecretDoor>,
}

/// The first window's glass: left, top, right, bottom.
const GLASS: (i32, i32, i32, i32) = (20, 28, 84, 100);

/// Can falling snow be seen at this cell? Only through the glass: not on
/// the glazing bars, and not in front of the snow already lying outside.
///
/// `dx` is 0 for the first window and `SECOND_WINDOW` for the second.
fn through_glass(still: &Canvas, x: i32, y: i32, dx: i32) -> bool {
    let bar = (51..=53).contains(&(x - dx)) || (62..=64).contains(&y);
    !bar && matches!(still.get(x, y), BLUE | BLACK)
}

impl Scene for Fireplace {
    fn width(&self) -> i32 {
        self.still.w
    }

    fn canvas(&self) -> Canvas {
        self.still.blank()
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        self.snow.step(dt);
        self.snow2.step(dt);
    }

    fn draw(&self, c: &mut Canvas) {
        c.copy_from(&self.still);
        self.snow.draw(c, |x, y| through_glass(&self.still, x, y, 0));
        self.snow2.draw(c, |x, y| through_glass(&self.still, x, y, SECOND_WINDOW));
        pendulum(c, self.t);
        if let Some(door) = &self.door {
            c.shifted(-door.aside(self.t), bookcase);
        }
        fire(c, self.t, self.seed);
        logs(c);
        candle_flame(c, 136, self.t, self.seed);
        candle_flame(c, 264, self.t, self.seed + 1);
    }
}

// ---------------------------------------------------------------------------
// The moving parts
// ---------------------------------------------------------------------------

/// The fire, redrawn eight times a second with each tongue of flame at a
/// new height: red outside, then orange (red and yellow dithered), yellow,
/// and white at the heart.
fn fire(c: &mut Canvas, t: f32, seed: i32) {
    let frame = tick(t, 8.0);
    // How far a tongue's tip is from its resting place this frame.
    let sway = |n: i32, reach: f32| ((hash01(frame, seed + n) - 0.5) * 2.0 * reach) as i32;
    let mut tongue = |n: i32, x: i32, half: i32, px: i32, py: i32, reach: f32, p: Paint| {
        let tip = (px + sway(n, 2.0), (py + sway(n + 50, reach)).max(98));
        c.poly(&[(x - half, 134), tip, (x + half, 134)], p);
    };
    tongue(0, 186, 9, 183, 113, 5.0, flat(RED));
    tongue(1, 199, 11, 201, 103, 5.0, flat(RED));
    tongue(2, 213, 9, 217, 110, 5.0, flat(RED));
    tongue(3, 187, 7, 185, 118, 4.0, Paint(LRED, YELLOW));
    tongue(4, 199, 9, 200, 108, 4.0, Paint(LRED, YELLOW));
    tongue(5, 212, 7, 215, 115, 4.0, Paint(LRED, YELLOW));
    tongue(6, 192, 5, 190, 122, 3.0, flat(YELLOW));
    tongue(7, 201, 6, 202, 115, 3.0, flat(YELLOW));
    tongue(8, 209, 5, 211, 121, 3.0, flat(YELLOW));
    tongue(9, 200, 3, 200, 124, 2.0, flat(WHITE));
    // Sparks: each rises from the fire, drifting, and goes out; then another
    // starts somewhere else.
    for n in 0..4 {
        let life = 1.6 + n as f32 * 0.37;
        let age = (t + n as f32 * 0.9) % life;
        let birth = ((t + n as f32 * 0.9) / life).floor() as i32;
        let x = 184 + (hash(birth, seed + 70 + n) % 32) as i32 + (age * 3.0).sin() as i32;
        let y = 118 - (age * 14.0) as i32;
        if y > 97 {
            c.put(x, y, flat(if age < life * 0.5 { YELLOW } else { LRED }));
        }
    }
}

/// The logs and the fire-dogs holding them, drawn over the foot of the fire.
fn logs(c: &mut Canvas) {
    c.rect(180, 131, 222, 136, flat(BROWN));
    c.line(180, 133, 222, 133, BLACK);
    c.ellipse(180, 133, 2, 3, flat(YELLOW));
    c.ellipse(222, 133, 2, 3, flat(YELLOW));
    c.put(180, 133, flat(BROWN));
    c.put(222, 133, flat(BROWN));
    c.rect(186, 127, 216, 130, Paint(BROWN, BLACK));
    for x in [176, 226] {
        c.rect(x, 120, x + 1, 139, flat(DGRAY));
        c.ellipse(x, 118, 2, 2, flat(YELLOW));
        c.rect(x - 3, 138, x + 4, 139, flat(DGRAY));
    }
}

/// A candle's flame, leaning one way or the other, or standing tall.
fn candle_flame(c: &mut Canvas, x: i32, t: f32, seed: i32) {
    let lean = match hash(tick(t, 5.0), seed + x) % 4 {
        0 => -1,
        1 => 1,
        _ => 0,
    };
    c.ellipse(x, 32, 2, 3, flat(YELLOW));
    c.put(x + lean, 28, flat(YELLOW));
    c.put(x + lean, 27, flat(LRED));
    c.rect(x, 32, x, 34, flat(WHITE));
}

// ---------------------------------------------------------------------------
// The still picture
// ---------------------------------------------------------------------------

fn stocking(c: &mut Canvas, x: i32, dark: u8, light: u8) {
    // The loop it hangs by, the white cuff, the leg, then the foot.
    c.line(x, 61, x, 63, BLACK);
    c.rect(x - 5, 63, x + 5, 67, flat(WHITE));
    c.rect(x - 5, 67, x + 5, 67, flat(LGRAY));
    c.rect(x - 4, 68, x + 3, 82, flat(dark));
    c.rect(x - 4, 68, x - 3, 82, flat(light));
    c.ellipse(x + 3, 84, 8, 4, flat(dark));
    c.rect(x - 4, 80, x + 2, 86, flat(dark));
    c.ellipse(x + 9, 84, 2, 3, flat(WHITE)); // toe
    c.rect(x - 4, 84, x - 2, 87, flat(WHITE)); // heel
    c.rect(x - 2, 72, x + 3, 73, flat(light)); // a stripe
}

fn candle(c: &mut Canvas, x: i32) {
    c.rect(x - 2, 38, x + 2, 52, flat(RED));
    c.rect(x - 2, 38, x - 1, 52, flat(LRED));
    c.rect(x - 4, 52, x + 4, 53, flat(YELLOW)); // brass holder
    c.line(x, 35, x, 37, BLACK); // wick
}

fn present(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, paper: Paint, ribbon: u8) {
    c.rect(x0, y0, x1, y1, paper);
    let mx = (x0 + x1) / 2;
    c.rect(mx - 1, y0, mx + 1, y1, flat(ribbon));
    let my = (y0 + y1) / 2;
    c.rect(x0, my - 1, x1, my + 1, flat(ribbon));
    // The bow: two loops and a knot on the lid.
    c.ellipse(mx - 4, y0 - 2, 3, 2, flat(ribbon));
    c.ellipse(mx + 4, y0 - 2, 3, 2, flat(ribbon));
    c.rect(mx - 1, y0 - 2, mx + 1, y0, flat(ribbon));
    c.line(x0, y1 + 1, x1, y1 + 1, BLACK);
    c.line(x1 + 1, y0, x1 + 1, y1 + 1, BLACK);
    c.line(x0 - 1, y0, x0 - 1, y1 + 1, BLACK);
}

/// A window, with the night outside: stars (placed by `key`), the moon if
/// `moon`, a far hill, a pine and the near drift, behind white glazing bars
/// with snow caught in the corners of each pane.
fn window(c: &mut Canvas, key: i32, moon: bool) {
    c.rect(16, 24, 88, 104, flat(WHITE));
    c.rect(GLASS.0, GLASS.1, GLASS.2, GLASS.3, Paint(BLUE, BLACK));
    for i in 0..26 {
        let h = hash(i, key);
        let (x, y) = (21 + (h % 62) as i32, 29 + ((h >> 8) % 44) as i32);
        c.put(x, y, flat(if h & 0x10000 == 0 { WHITE } else { LGRAY }));
    }
    if moon {
        c.ellipse(70, 42, 6, 6, flat(WHITE));
        c.ellipse(72, 40, 1, 1, flat(LGRAY));
        c.put(68, 45, flat(LGRAY));
    }
    // Far hill, a pine, then the near drift.
    c.poly(&[(20, 84), (38, 78), (58, 83), (84, 76), (84, 100), (20, 100)], Paint(WHITE, LBLUE));
    for (i, half) in [3, 5, 7, 9].iter().enumerate() {
        let top = 62 + i as i32 * 6;
        c.poly(&[(36, top), (36 - half, top + 8), (36 + half + 1, top + 8)], Paint(GREEN, BLACK));
        c.line(36 - half + 1, top + 7, 36 - 1, top + 2, WHITE); // snow on the boughs
    }
    c.rect(35, 86, 37, 89, flat(BROWN));
    c.poly(&[(20, 92), (50, 89), (84, 93), (84, 100), (20, 100)], flat(WHITE));
    // Glazing bars, snow caught in the corners of each pane, bevel, sill.
    c.rect(51, 28, 53, 100, flat(WHITE));
    c.rect(20, 62, 84, 64, flat(WHITE));
    for (x, y) in [(20, 61), (50, 61), (54, 61), (84, 61), (20, 99), (50, 99), (54, 99), (84, 99)] {
        let dir = if x == 20 || x == 54 { 1 } else { -1 };
        c.poly(&[(x, y - 5), (x + dir * 7, y + 1), (x, y + 1)], flat(WHITE));
    }
    c.line(16, 104, 88, 104, LGRAY);
    c.line(88, 24, 88, 104, LGRAY);
    c.rect(12, 105, 92, 108, flat(WHITE));
    c.line(12, 109, 92, 109, LGRAY);
    c.line(15, 23, 89, 23, BLACK);
    c.line(15, 23, 15, 104, BLACK);
    c.line(89, 23, 89, 104, BLACK);
}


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

///
/// `picture` is which painting hangs in the frame, and `door` whether the
/// bookcase is a door in this showing (see `SecretDoor`).
fn room(c: &mut Canvas, picture: usize, door: bool) {
    let (left, right) = (c.left(), c.right());
    let (top, bottom) = (c.top(), c.bottom());
    // ---- Walls and floor ----------------------------------------------------
    // Wallpaper: dark red (red and black dithered) with a small brown sprig.
    c.rect(left, top + TOP, right, 109, Paint(RED, BLACK));
    for y in ((top + TOP - 6).div_euclid(10) * 10 + 16..108).step_by(10) {
        let shift = if y.div_euclid(10) % 2 == 0 { 0 } else { 7 };
        for x in (left.div_euclid(14) * 14 + shift..=right).step_by(14) {
            c.put(x, y, flat(BROWN));
            c.put(x + 1, y + 1, flat(BROWN));
            c.put(x - 1, y + 1, flat(BROWN));
        }
    }
    // Wood panelling below a rail.
    c.rect(left, 110, right, 139, Paint(BROWN, BLACK));
    c.rect(left, 108, right, 110, flat(BROWN));
    c.line(left, 111, right, 111, BLACK);
    for x in (left.div_euclid(26) * 26 + 10..=right).step_by(26) {
        c.line(x, 113, x, 137, BLACK);
        c.line(x + 1, 113, x + 1, 137, BROWN);
    }
    // Floorboards.
    c.rect(left, 140, right, bottom, Paint(BROWN, RED));
    c.line(left, 139, right, 139, BLACK);
    #[allow(non_snake_case)]
    let BOARDS = board_rows([149, 160, 173, 188], bottom);
    for i in 0..BOARDS.len() - 1 {
        let y = BOARDS[i];
        c.line(left, y, right, y, BLACK);
        // The ends of the boards: rightwards from the left of the old
        // picture, then leftwards from there.
        let first = 20 + (i as i32 * 37) % 60;
        let mut x = first;
        while x <= right {
            c.line(x, y, x, BOARDS[i + 1], BLACK);
            x += 70 + (hash(x, i as i32) % 30) as i32;
        }
        let mut x = first;
        while x > left {
            x -= 70 + (hash(x, i as i32 + 10) % 30) as i32;
            c.line(x, y, x, BOARDS[i + 1], BLACK);
        }
    }

    // ---- The window, with the night outside --------------------------------
    window(c, 7, true);

    // ---- The fireplace ------------------------------------------------------
    // A black shadow thrown on the wall.
    c.poly(&[(270, 66), (288, 70), (288, 139), (270, 139)], flat(BLACK));
    // Stone surround: courses of grey stone with darker mortar.
    c.rect(130, 60, 270, 139, flat(LGRAY));
    for row in 0..8 {
        let y = 60 + row * 10;
        c.line(130, y, 270, y, DGRAY);
        let shift = if row % 2 == 0 { 0 } else { 11 };
        let mut x = 130 + shift;
        while x < 270 {
            c.line(x, y, x, y + 10, DGRAY);
            let w = 18 + (hash(x, row) % 9) as i32;
            // Some stones darker, some lit along the top, so it is not a
            // grid of one grey.
            match hash(row, x) % 5 {
                0 => c.rect(x + 1, y + 1, (x + w - 1).min(269), y + 9, Paint(LGRAY, DGRAY)),
                1 => c.rect(x + 1, y + 1, (x + w - 1).min(269), y + 2, flat(WHITE)),
                _ => {}
            }
            x += w;
        }
    }
    c.line(129, 60, 129, 139, BLACK);
    c.line(271, 60, 271, 139, BLACK);
    // The opening: an arch, its back wall lit by the fire.
    c.ellipse(200, 106, 33, 13, flat(BLACK));
    c.rect(167, 106, 233, 139, flat(BLACK));
    c.ellipse(200, 106, 31, 11, Paint(RED, BLACK));
    c.rect(169, 106, 231, 139, Paint(RED, BLACK));
    c.rect(169, 106, 176, 139, flat(BLACK));
    c.rect(224, 106, 231, 139, flat(BLACK));
    // Hearth slab on the floor, and firelight on the boards in front of it.
    c.poly(&[(124, 140), (276, 140), (284, 148), (116, 148)], flat(DGRAY));
    c.line(124, 140, 276, 140, LGRAY);
    c.line(116, 149, 284, 149, BLACK);
    c.ellipse(200, 158, 84, 9, Paint(BROWN, LRED));

    // Mantel shelf, candles, and a garland in three swags with berries.
    c.rect(122, 54, 278, 60, flat(BROWN));
    c.line(122, 54, 278, 54, YELLOW);
    c.line(122, 61, 278, 61, BLACK);
    c.line(121, 54, 121, 60, BLACK);
    c.line(279, 54, 279, 60, BLACK);
    candle(c, 136);
    candle(c, 264);
    for i in 0..=150 {
        let x = 125 + i;
        let along = (i % 50) as f32 / 50.0;
        let y = 53 + (4.0 * along * (1.0 - along) * 5.0) as i32;
        let p = if hash(x, 3) % 3 == 0 { Paint(LGREEN, GREEN) } else { flat(GREEN) };
        c.rect(x, y - 2, x, y + 1 + (hash(x, 5) % 2) as i32, p);
        if hash(x, 9) % 9 == 0 {
            c.put(x, y, flat(LRED));
        }
    }
    for x in [125, 175, 225, 275] {
        c.ellipse(x, 53, 2, 2, flat(RED));
        c.put(x, 52, flat(LRED));
    }
    stocking(c, 150, RED, LRED);
    stocking(c, 197, GREEN, LGREEN);
    stocking(c, 244, BLUE, LBLUE);

    // ---- The wreath above ---------------------------------------------------
    for a in 0..72 {
        let ang = a as f32 * std::f32::consts::TAU / 72.0;
        let p = if a % 3 == 0 { Paint(LGREEN, GREEN) } else { flat(GREEN) };
        c.ellipse((200.0 + ang.cos() * 11.0) as i32, (30.0 + ang.sin() * 11.0) as i32, 3, 3, p);
    }
    for a in [5, 14, 23, 41, 50, 59, 68] {
        let ang = a as f32 * std::f32::consts::TAU / 72.0;
        c.put((200.0 + ang.cos() * 11.0) as i32, (30.0 + ang.sin() * 11.0) as i32, flat(LRED));
    }
    c.poly(&[(200, 41), (192, 37), (192, 45)], flat(RED)); // the bow
    c.poly(&[(200, 41), (208, 37), (208, 45)], flat(RED));
    c.poly(&[(199, 42), (195, 51), (198, 51)], flat(RED));
    c.poly(&[(201, 42), (205, 51), (202, 51)], flat(RED));
    c.rect(199, 40, 201, 42, flat(LRED));

    // ---- Things in the room -------------------------------------------------
    // The hearth rug and the cat asleep on it.
    c.ellipse(200, 174, 58, 9, flat(BLACK));
    c.ellipse(200, 173, 57, 8, Paint(RED, LRED));
    c.ellipse(200, 173, 44, 5, Paint(RED, MAGENTA));
    for i in (0..9).step_by(2) {
        c.line(139, 169 + i, 144, 169 + i, YELLOW); // fringe
        c.line(256, 169 + i, 261, 169 + i, YELLOW);
    }
    c.ellipse(208, 170, 15, 5, flat(BLACK)); // body, curled
    c.ellipse(194, 171, 5, 4, flat(BLACK)); // head
    c.poly(&[(190, 168), (191, 163), (194, 167)], flat(BLACK)); // ears
    c.poly(&[(195, 167), (198, 163), (199, 168)], flat(BLACK));
    c.line(198, 175, 218, 176, BLACK); // tail wrapped round
    c.line(197, 174, 199, 176, BLACK);
    c.line(200, 166, 216, 166, DGRAY); // firelight along its back
    c.put(192, 171, flat(DGRAY));
    c.put(196, 171, flat(DGRAY));

    // Presents under the window.
    present(c, 40, 126, 66, 147, Paint(GREEN, LGREEN), LRED);
    present(c, 24, 150, 58, 178, Paint(BLUE, LBLUE), YELLOW);
    present(c, 62, 160, 92, 184, Paint(MAGENTA, LMAGENTA), WHITE);

    // A side table with milk and biscuits left out.
    c.rect(290, 112, 316, 114, flat(BROWN));
    c.line(290, 112, 316, 112, YELLOW);
    c.line(290, 115, 316, 115, BLACK);
    c.rect(293, 116, 294, 150, flat(BROWN));
    c.rect(312, 116, 313, 150, flat(BROWN));
    c.line(295, 116, 295, 150, BLACK);
    c.line(314, 116, 314, 150, BLACK);
    c.rect(294, 130, 313, 131, Paint(BROWN, BLACK));
    c.rect(296, 103, 300, 111, flat(WHITE)); // the glass
    c.line(296, 103, 300, 103, LGRAY);
    c.line(301, 104, 301, 111, LGRAY);
    c.ellipse(308, 110, 5, 1, flat(LGRAY)); // the plate
    c.rect(305, 108, 307, 109, flat(BROWN));
    c.rect(308, 107, 311, 109, Paint(BROWN, YELLOW));

    wings(c, picture, door);
    if c.h > H {
        tall_room(c, picture);
    }
}

/// What a tall screen shows above and below the old picture: a cornice and
/// a garland where the wall meets the ceiling, a painting over the mantel,
/// and two more presents on the boards in front of the rug.
fn tall_room(c: &mut Canvas, picture: usize) {
    let (left, right, top) = (c.left(), c.right(), c.top() + TOP);

    // ---- The cornice, and a garland in swags beneath it ---------------------
    c.rect(left, top, right, top + 1, flat(WHITE));
    c.rect(left, top + 2, right, top + 4, Paint(WHITE, LGRAY));
    c.rect(left, top + 5, right, top + 5, flat(LGRAY));
    c.rect(left, top + 6, right, top + 6, flat(BLACK));
    for x in left..=right {
        let along = (x - 20).rem_euclid(60) as f32 / 60.0;
        let y = top + 10 + (4.0 * along * (1.0 - along) * 9.0) as i32;
        let p = if hash(x, 3) % 3 == 0 { Paint(LGREEN, GREEN) } else { flat(GREEN) };
        c.rect(x, y - 2, x, y + 1 + (hash(x, 5) % 2) as i32, p);
        if hash(x, 9) % 9 == 0 {
            c.put(x, y, flat(LRED));
        }
        if (x - 20).rem_euclid(60) == 0 {
            c.ellipse(x, top + 10, 2, 2, flat(RED));
            c.put(x, top + 9, flat(LRED));
        }
    }

    // ---- The painting over the mantel: the same one of five -------------------
    framed(c, picture, 178, -62);

    // ---- Two more presents, nearer to us ------------------------------------
    present(c, 112, 212, 150, 242, Paint(RED, LRED), YELLOW);
    present(c, 236, 222, 266, 246, Paint(CYAN, LCYAN), LMAGENTA);
}

// ---------------------------------------------------------------------------
// The rest of the room, which only a wide screen shows
// ---------------------------------------------------------------------------

/// How far right of the first window the second one is. (Even, so that the
/// dithering of the copy lines up with the wall's: see `Canvas::shifted`.)
const SECOND_WINDOW: i32 = 400;

/// The middle of the grandfather clock.
const CLOCK: i32 = -86;

/// The furniture to the left and right of the old picture: going left, a
/// framed picture, a grandfather clock and a bookcase; going right, an
/// armchair drawn up to the fire and a second window.
fn wings(c: &mut Canvas, picture: usize, door: bool) {
    // ---- A painting on the wall, in a gilt frame: one of five ----------------
    framed(c, picture, -52, 38);

    // ---- The grandfather clock ----------------------------------------------
    // Its pendulum is a moving part: see `pendulum`.
    let x = CLOCK;
    c.rect(x - 20, 44, x - 15, 152, flat(BLACK)); // its shadow, away from the fire
    c.poly(&[(x - 17, 28), (x, 17), (x + 1, 17), (x + 18, 28)], flat(BLACK));
    c.poly(&[(x - 14, 28), (x, 19), (x + 1, 19), (x + 15, 28)], flat(BROWN));
    c.ellipse(x, 15, 2, 2, flat(YELLOW));
    c.rect(x - 15, 28, x + 15, 60, flat(BLACK)); // the hood
    c.rect(x - 14, 29, x + 14, 59, flat(BROWN));
    c.rect(x + 12, 29, x + 14, 59, Paint(BROWN, YELLOW));
    c.ellipse(x, 44, 11, 11, flat(BLACK));
    c.ellipse(x, 44, 10, 10, flat(YELLOW));
    c.ellipse(x, 44, 8, 8, flat(WHITE));
    for (dx, dy) in [(0, -7), (7, 0), (0, 7), (-7, 0)] {
        c.put(x + dx, 44 + dy, flat(BLACK));
    }
    // Five to midnight, on Christmas Eve.
    c.line(x, 44, x, 39, BLACK);
    c.line(x, 44, x - 3, 38, BLACK);
    c.put(x, 44, flat(RED));
    c.rect(x - 12, 60, x + 12, 128, flat(BLACK)); // the trunk
    c.rect(x - 11, 61, x + 11, 127, Paint(BROWN, BLACK));
    c.rect(x + 9, 61, x + 11, 127, flat(BROWN));
    c.rect(x - 7, 68, x + 7, 120, flat(BROWN)); // the door, and its glass
    c.rect(x - 5, 70, x + 5, 118, flat(BLACK));
    c.rect(x - 4, 72, x - 3, 84, flat(YELLOW)); // the two weights
    c.rect(x + 3, 72, x + 4, 90, flat(YELLOW));
    c.rect(x - 15, 128, x + 15, 153, flat(BLACK)); // the plinth
    c.rect(x - 14, 129, x + 14, 152, flat(BROWN));
    c.rect(x - 10, 133, x + 10, 148, Paint(BROWN, BLACK));
    c.rect(x + 12, 129, x + 14, 152, Paint(BROWN, YELLOW));

    // ---- The bookcase -------------------------------------------------------
    // In a showing where it is a door, what is behind it goes into the
    // still picture and the bookcase itself is drawn each frame, wherever
    // it has got to. Otherwise it is part of the still picture.
    if door {
        secret_stairs(c);
    } else {
        bookcase(c);
    }

    // ---- The armchair, drawn up to the fire ---------------------------------
    // Seen from the side, facing left. The fire lights its front edges.
    c.ellipse(366, 163, 30, 3, flat(BLACK)); // its shadow on the boards
    c.ellipse(381, 99, 11, 7, flat(BLACK)); // the back
    c.rect(370, 99, 392, 158, flat(BLACK));
    c.ellipse(381, 100, 9, 5, Paint(GREEN, BLACK));
    c.rect(372, 100, 390, 156, Paint(GREEN, BLACK));
    c.rect(372, 100, 373, 130, flat(GREEN));
    for y in [110, 122] {
        c.put(381, y, flat(YELLOW)); // buttons
    }
    c.rect(340, 130, 372, 158, flat(BLACK)); // the seat
    c.rect(342, 132, 371, 156, Paint(GREEN, BLACK));
    c.rect(342, 132, 371, 138, flat(GREEN));
    c.line(342, 132, 371, 132, LGREEN);
    c.line(342, 139, 371, 139, BLACK);
    c.ellipse(346, 124, 6, 5, flat(BLACK)); // the arm
    c.rect(346, 119, 378, 129, flat(BLACK));
    c.ellipse(346, 124, 5, 4, flat(GREEN));
    c.rect(346, 120, 377, 128, flat(GREEN));
    c.line(345, 120, 376, 120, LGREEN);
    c.ellipse(346, 124, 2, 2, Paint(GREEN, BLACK));
    for x in [344, 385] {
        c.rect(x, 159, x + 3, 163, flat(BROWN)); // feet
    }
    // A blanket thrown over the arm: red and white check, with a fringe.
    c.rect(355, 117, 368, 136, flat(BLACK));
    for y in 118..=135 {
        for x in 356..=367 {
            let check = ((x - 356) / 3 + (y - 118) / 3) % 2 == 0;
            c.put(x, y, flat(if check { RED } else { WHITE }));
        }
    }
    for x in (356..=367).step_by(2) {
        c.put(x, 137, flat(WHITE));
    }

    // ---- The second window --------------------------------------------------
    // The same window further along the wall. The moon is in the first, so
    // this one has only the stars, the hill and the snow.
    c.shifted(SECOND_WINDOW, |c| window(c, 8, false));
}

/// The clock's pendulum, seen through the glass of its door: a brass bob on
/// a rod, at one of three places, there and back once every two seconds.
fn pendulum(c: &mut Canvas, t: f32) {
    let swing = [-3, 0, 3, 0][tick(t, 2.0).rem_euclid(4) as usize];
    c.line(CLOCK, 92, CLOCK + swing, 110, LGRAY);
    c.ellipse(CLOCK + swing, 112, 2, 2, flat(YELLOW));
    c.put(CLOCK + swing - 1, 111, flat(WHITE));
}

// ---------------------------------------------------------------------------
// The painting in the gilt frame
// ---------------------------------------------------------------------------

/// How many different paintings there are. Each showing of the scene hangs
/// one of them, picked by its seed.
pub const PAINTINGS: usize = 5;

/// The size of a painting, in cells, inside its frame.
const PAINTING: (i32, i32) = (44, 30);

/// Painting number `which`, in its gilt frame, hung by a cord: the top left
/// corner of the painting itself (not the frame) at (x, y).
///
///   0  a cottage in a snowy valley at night
///   1  a home computer of about 1980 on a wooden table, an apple beside it
///   2  the Earth rising over the Moon, as it was seen on Christmas Eve 1968
///   3  a ship in full sail at sunset
///   4  a Moon rocket on its pad at night, in the floodlights
///
/// Each is drawn into a canvas of its own first and then copied, cell for
/// cell, so that no brush stroke can run over the frame.
fn framed(c: &mut Canvas, which: usize, x: i32, y: i32) {
    let (w, h) = PAINTING;
    c.line(x + w / 2, y - 12, x + 8, y - 5, DGRAY); // the cord, and its nail
    c.line(x + w / 2, y - 12, x + w - 9, y - 5, DGRAY);
    c.put(x + w / 2, y - 13, flat(YELLOW));
    c.rect(x - 5, y - 5, x + w + 4, y + h + 4, flat(BLACK));
    c.rect(x - 4, y - 4, x + w + 3, y + h + 3, flat(YELLOW));
    c.rect(x - 3, y - 3, x + w + 2, y + h + 2, Paint(YELLOW, BROWN));
    c.rect(x - 1, y - 1, x + w, y + h, flat(BROWN));

    let mut p = Canvas::new();
    painting(&mut p, which % PAINTINGS);
    for py in 0..h {
        for px in 0..w {
            c.put(x + px, y + py, flat(p.get(px, py)));
        }
    }
}

/// One of the paintings, drawn at the top left of a canvas: 44 cells wide
/// and 30 tall. (Whatever it draws beyond that is not copied.)
fn painting(c: &mut Canvas, which: usize) {
    let (w, h) = PAINTING;
    let stars = |c: &mut Canvas, key: i32, rows: u32| {
        for i in 0..18 {
            let s = hash(i, key);
            c.put((s % w as u32) as i32, ((s >> 8) % rows) as i32, flat(if s & 0x10000 == 0 { WHITE } else { LGRAY }));
        }
    };
    match which {
        // ---- A cottage in a snowy valley at night ---------------------------
        0 => {
            c.rect(0, 0, w, h, Paint(BLUE, BLACK));
            c.rect(0, 13, w, h, flat(BLUE));
            stars(c, 17, 12);
            c.ellipse(35, 6, 3, 3, flat(WHITE));
            c.ellipse(36, 5, 2, 2, Paint(BLUE, BLACK));
            c.poly(&[(0, 18), (10, 8), (19, 17), (28, 10), (44, 19), (44, 30), (0, 30)], Paint(WHITE, LBLUE));
            c.poly(&[(10, 8), (14, 13), (10, 15), (6, 13)], flat(WHITE));
            c.poly(&[(28, 10), (33, 15), (28, 17), (24, 15)], flat(WHITE));
            c.poly(&[(0, 23), (15, 20), (30, 24), (44, 21), (44, 30), (0, 30)], flat(WHITE));
            c.rect(19, 17, 27, 23, flat(RED));
            c.poly(&[(17, 17), (23, 12), (24, 12), (30, 17)], flat(WHITE));
            c.rect(22, 19, 24, 21, flat(YELLOW));
            c.rect(26, 13, 27, 15, flat(RED)); // chimney
            for (x, tall) in [(7, 11), (13, 8), (35, 12), (40, 8)] {
                c.poly(&[(x, 24 - tall), (x - tall / 3, 24), (x + tall / 3 + 1, 24)], Paint(GREEN, BLACK));
                c.line(x - 1, 26 - tall, x - tall / 3 + 1, 23, WHITE);
            }
        }
        // ---- A home computer of about 1980, and an apple --------------------
        1 => {
            c.rect(0, 0, w, 19, flat(BLUE));
            c.rect(0, 0, w, 8, Paint(BLUE, BLACK));
            c.rect(0, 20, w, h, Paint(BROWN, BLACK));
            for y in [21, 24, 27] {
                c.line(0, y, 12 + (hash(y, 4) % 9) as i32, y, BROWN); // light across the table
            }
            // The case: screen and two disk drives in one grey box, lit from
            // the left, with its far side in shadow.
            c.poly(&[(33, 4), (38, 6), (39, 22), (34, 20)], flat(DGRAY));
            c.rect(8, 4, 33, 19, flat(BLACK));
            c.rect(9, 5, 33, 19, flat(LGRAY));
            c.line(9, 5, 33, 5, WHITE);
            c.rect(11, 7, 23, 17, flat(BLACK)); // the screen, glowing green
            c.rect(12, 8, 22, 16, flat(GREEN));
            c.rect(13, 9, 16, 10, flat(LGREEN));
            c.put(13, 11, flat(LGREEN));
            for y in [7, 13] {
                c.rect(25, y, 32, y + 4, flat(BLACK)); // a drive: its slot and light
                c.line(26, y + 2, 31, y + 2, DGRAY);
                c.put(31, y + 3, flat(LRED));
            }
            // The keyboard, built on to the front and sloping down toward us.
            c.poly(&[(5, 26), (8, 20), (34, 20), (39, 26)], flat(LGRAY));
            c.line(8, 20, 34, 20, WHITE);
            c.rect(9, 21, 28, 24, flat(BLACK));
            for (row, y) in [21, 22, 23, 24].into_iter().enumerate() {
                for x in (9 + row as i32 % 2..28).step_by(2) {
                    c.put(x, y, flat(DGRAY));
                }
            }
            c.rect(30, 21, 33, 24, flat(BLACK));
            c.put(31, 22, flat(DGRAY));
            c.put(32, 23, flat(DGRAY));
            c.rect(5, 26, 39, 27, Paint(LGRAY, DGRAY));
            c.line(5, 28, 39, 28, BLACK);
            // The apple, red with a leaf, and its shadow.
            c.ellipse(41, 27, 2, 1, flat(BLACK));
            c.ellipse(41, 24, 2, 2, flat(RED));
            c.put(40, 23, flat(LRED));
            c.put(41, 21, flat(BROWN));
            c.put(42, 20, flat(LGREEN));
        }
        // ---- Earthrise --------------------------------------------------------
        2 => {
            c.rect(0, 0, w, h, flat(BLACK));
            stars(c, 23, 16);
            // The Earth, blue and white, its lower part in the dark.
            c.ellipse(27, 9, 7, 7, flat(BLUE));
            c.ellipse(26, 8, 6, 6, Paint(LBLUE, BLUE));
            for (x, y, len) in [(22, 5, 5), (25, 8, 7), (21, 10, 4), (28, 4, 3), (27, 11, 5)] {
                c.line(x, y, x + len, y + (len % 2), WHITE); // cloud
            }
            c.ellipse(24, 8, 2, 1, flat(GREEN));
            c.ellipse(25, 15, 9, 4, flat(BLACK)); // the night side
            // The Moon's surface across the foreground: grey, cratered.
            c.poly(&[(0, 21), (12, 18), (24, 22), (36, 19), (44, 21), (44, 30), (0, 30)], flat(LGRAY));
            c.poly(&[(0, 25), (16, 23), (30, 27), (44, 24), (44, 30), (0, 30)], Paint(LGRAY, DGRAY));
            c.line(0, 21, 12, 18, WHITE);
            c.line(24, 22, 36, 19, WHITE);
            for (x, y, r) in [(8, 23, 2), (20, 25, 3), (33, 23, 2), (40, 27, 2)] {
                c.ellipse(x, y, r, 1, flat(DGRAY));
                c.line(x - r, y - 1, x + r - 1, y - 1, BLACK);
            }
        }
        // ---- A ship in full sail at sunset -------------------------------------
        3 => {
            c.rect(0, 0, w, 6, Paint(MAGENTA, BLUE));
            c.rect(0, 7, w, 12, Paint(LRED, MAGENTA));
            c.rect(0, 13, w, 19, Paint(YELLOW, LRED));
            c.ellipse(10, 20, 5, 5, flat(YELLOW)); // the sun, going down
            c.rect(0, 20, w, h, Paint(BLUE, CYAN));
            for y in [22, 25, 28] {
                for x in ((y % 7)..w).step_by(9) {
                    c.line(x, y, x + 3, y, LCYAN);
                }
            }
            c.line(6, 21, 14, 21, YELLOW); // its light on the water
            c.line(8, 23, 12, 23, YELLOW);
            // The hull, three masts, and their sails.
            c.poly(&[(17, 19), (38, 19), (35, 23), (20, 23)], flat(BROWN));
            c.line(17, 19, 38, 19, BLACK);
            c.line(38, 19, 42, 16, BLACK); // bowsprit
            for (x, top) in [(21, 6), (27, 3), (33, 7)] {
                c.line(x, top, x, 19, BLACK);
                c.poly(&[(x - 3, top + 2), (x + 3, top + 2), (x + 4, top + 7), (x - 4, top + 7)], flat(WHITE));
                c.poly(&[(x - 4, top + 8), (x + 4, top + 8), (x + 5, 17), (x - 5, 17)], Paint(WHITE, LGRAY));
                c.put(x, top - 1, flat(LRED)); // a pennant
                c.put(x + 1, top - 1, flat(LRED));
            }
            c.poly(&[(36, 9), (41, 16), (36, 17)], flat(WHITE)); // the jib
        }
        // ---- A Moon rocket on its pad at night ---------------------------------
        _ => {
            c.rect(0, 0, w, h, Paint(BLUE, BLACK));
            c.rect(0, 0, w, 10, flat(BLACK));
            stars(c, 29, 14);
            c.ellipse(6, 5, 2, 2, flat(WHITE));
            // Floodlight beams crossing behind it.
            for (x0, x1) in [(2, 22), (42, 20), (12, 26)] {
                c.line(x0, 28, x1, 2, DGRAY);
                c.line(x0 + 1, 28, x1 + 1, 2, LGRAY);
            }
            // The ground, the pad, and the launch tower in red.
            c.rect(0, 27, w, h, flat(DGRAY));
            c.rect(12, 25, 34, 27, flat(LGRAY));
            c.rect(26, 5, 29, 25, flat(RED));
            for y in (6..25).step_by(3) {
                c.line(26, y, 29, y + 2, BLACK);
                c.line(23, y + 1, 26, y + 1, RED); // the arms reaching across
            }
            c.rect(27, 2, 28, 4, flat(RED));
            // The rocket: white, in three stages narrowing to the capsule
            // and its escape tower, with black bands and fins.
            c.rect(19, 13, 23, 25, flat(WHITE));
            c.rect(20, 8, 22, 12, flat(WHITE));
            c.rect(21, 4, 21, 7, flat(WHITE));
            c.put(21, 2, flat(LGRAY));
            c.put(21, 3, flat(LGRAY));
            c.rect(23, 13, 23, 25, flat(LGRAY)); // its shaded side
            for y in [13, 18, 24] {
                c.line(19, y, 23, y, BLACK);
            }
            c.rect(19, 15, 20, 16, flat(BLACK));
            c.rect(22, 20, 23, 21, flat(BLACK));
            c.put(18, 25, flat(BLACK));
            c.put(24, 25, flat(BLACK));
            c.put(21, 10, flat(LRED)); // the flag, more or less
        }
    }
}

// ---------------------------------------------------------------------------
// The bookcase, and what is behind it
// ---------------------------------------------------------------------------

/// The bookcase stands between these two columns.
const SHELVES: (i32, i32) = (-204, -118);

/// The bookcase, where it stands when it is shut: five shelves of books,
/// with a sprig of holly on top.
fn bookcase(c: &mut Canvas) {
    let (x0, x1) = SHELVES;
    c.rect(x0 - 1, 35, x1 + 1, 152, flat(BLACK));
    c.rect(x0, 36, x1, 151, flat(BROWN));
    c.rect(x1 - 2, 36, x1, 151, Paint(BROWN, YELLOW));
    c.line(x0, 36, x1, 36, YELLOW);
    for (shelf, foot) in [60, 82, 104, 126, 148].into_iter().enumerate() {
        c.rect(x0 + 3, foot - 19, x1 - 4, foot - 1, flat(BLACK));
        let mut bx = x0 + 4;
        while bx < x1 - 7 {
            const SPINES: [u8; 7] = [RED, BLUE, GREEN, MAGENTA, CYAN, LGRAY, BROWN];
            let h = hash(bx, shelf as i32 + 20);
            let (wide, tall) = (2 + (h % 3) as i32, 12 + ((h >> 4) % 6) as i32);
            // Now and then a gap, where a book has been taken down.
            if h % 9 != 0 {
                let spine = SPINES[(h >> 8) as usize % 7];
                c.rect(bx, foot - 1 - tall, bx + wide - 1, foot - 1, flat(spine));
                c.put(bx, foot - 4, flat(YELLOW)); // a gilt band
                if wide > 2 {
                    c.line(bx + wide - 1, foot - 1 - tall, bx + wide - 1, foot - 1, BLACK);
                }
            }
            bx += wide + 1;
        }
    }
    holly(c, (x0 + x1) / 2, 30);
}

/// THE EASTER EGG (see `egg` in ega.rs for how often). In about three
/// showings in ten the bookcase is a door. Part of the way through the
/// scene it slides aside, along the wall, and behind it is a doorway in
/// rough stone with a flight of steps going down into the dark, and a
/// wooden sign that says only where they lead. After a while it slides
/// shut again. (It is out at the left end of the room, so only a wide
/// screen shows it.)
struct SecretDoor {
    /// Seconds into the scene at which the bookcase starts to move.
    opens: f32,
}

/// How far the bookcase slides, in cells; how many cells it moves at each
/// step (even, so its dithering stays in register with the wall's); how
/// many steps a second; and how long it stays open.
const SLIDE: i32 = 76;
const SLIDE_STEP: i32 = 2;
const SLIDE_RATE: f32 = 10.0;
const OPEN_FOR: f32 = 9.0;

impl SecretDoor {
    fn for_showing(seed: i32) -> Option<SecretDoor> {
        egg(seed, 4).then(|| SecretDoor { opens: 6.0 + hash01(seed, 781) * 4.0 })
    }

    /// How far aside the bookcase is, `t` seconds into the scene: 0 (shut)
    /// to `SLIDE`.
    fn aside(&self, t: f32) -> i32 {
        let travel = SLIDE as f32 / (SLIDE_STEP as f32 * SLIDE_RATE); // seconds
        let since = t - self.opens;
        let steps = if since < travel + OPEN_FOR {
            tick(since, SLIDE_RATE)
        } else {
            tick(2.0 * travel + OPEN_FOR - since, SLIDE_RATE)
        };
        (steps * SLIDE_STEP).clamp(0, SLIDE)
    }
}

/// What is behind the bookcase, drawn where it stands: all of it is hidden
/// while the bookcase is shut.
fn secret_stairs(c: &mut Canvas) {
    let (x0, x1) = SHELVES;
    let mid = (x0 + x1) / 2;
    // The doorway: a frame of rough stone round the dark.
    c.rect(x0, 40, x1, 151, flat(LGRAY));
    for y in (40..151).step_by(8) {
        c.line(x0, y, x1, y, DGRAY);
        for x in (x0 + (y / 8 % 2) * 6..x1).step_by(12) {
            c.line(x, y, x, y + 8, DGRAY);
        }
    }
    c.rect(x0 + 6, 46, x1 - 6, 151, flat(BLACK));
    // The steps, seen from the top looking down: each one lower, narrower
    // and dimmer than the last, until the dark has them.
    for k in 0..9 {
        let (y, half) = (72 + k * 9, 34 - k * 3);
        let (tread, riser) = match k {
            0..=1 => (flat(LGRAY), flat(DGRAY)),
            2..=3 => (Paint(LGRAY, DGRAY), Paint(DGRAY, BLACK)),
            4..=5 => (flat(DGRAY), flat(BLACK)),
            _ => (Paint(DGRAY, BLACK), flat(BLACK)),
        };
        c.rect(mid - half, y, mid + half, y + 2, tread);
        c.rect(mid - half, y + 3, mid + half, y + 8, riser);
        if k < 6 {
            c.line(mid - half, y, mid + half, y, if k < 2 { WHITE } else { LGRAY });
        }
    }
    // A faint blue light from far below.
    c.ellipse(mid, 149, 6, 2, Paint(BLUE, BLACK));
    // The sign, hung from the lintel: one word and an arrow pointing down.
    c.line(mid - 14, 46, mid - 14, 50, DGRAY);
    c.line(mid + 14, 46, mid + 14, 50, DGRAY);
    c.rect(mid - 21, 50, mid + 21, 64, flat(BLACK));
    c.rect(mid - 20, 51, mid + 20, 63, flat(BROWN));
    c.line(mid - 20, 51, mid + 20, 51, YELLOW);
    c.text(mid - 17, 54, "CAVE", YELLOW, 1);
    c.line(mid + 13, 53, mid + 13, 60, YELLOW);
    c.line(mid + 10, 58, mid + 13, 61, YELLOW);
    c.line(mid + 16, 58, mid + 13, 61, YELLOW);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_five_paintings_all_different_and_each_fills_its_frame() {
        let mut seen: Vec<Vec<u8>> = Vec::new();
        for which in 0..PAINTINGS {
            let mut c = Canvas::new();
            c.px.fill(200); // not a colour: anything left of it was not painted
            painting(&mut c, which);
            let (w, h) = PAINTING;
            let cells: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| c.get(x, y)).collect();
            assert!(cells.iter().all(|&p| p < 16), "painting {which} leaves a gap or uses a colour that is not one");
            let colours = (0..16).filter(|k| cells.contains(k)).count();
            assert!(colours >= 5, "painting {which} uses only {colours} colours");
            assert!(!seen.contains(&cells), "painting {which} is the same as another");
            seen.push(cells);
        }
        // Over many showings every one of them gets hung.
        let mut hung = [0; PAINTINGS];
        for seed in 0..500 {
            hung[(hash(seed, 780) % PAINTINGS as u32) as usize] += 1;
        }
        assert!(hung.iter().all(|&n| n > 60), "{hung:?}");
    }

    #[test]
    fn a_framed_painting_keeps_inside_its_frame() {
        for which in 0..PAINTINGS {
            let mut c = Canvas::new();
            c.px.fill(MAGENTA);
            framed(&mut c, which, 100, 60);
            // Nothing is touched beyond the frame and the cord above it.
            for y in 0..H {
                for x in 0..W {
                    if c.get(x, y) != MAGENTA {
                        assert!((95..=148).contains(&x) && (47..=94).contains(&y), "painting {which}: a cell at {x},{y}");
                    }
                }
            }
            // And the frame is gilt all the way round.
            for (x, y) in [(96, 56), (147, 56), (96, 93), (147, 93), (120, 56), (120, 93)] {
                assert_eq!(c.get(x, y), YELLOW, "painting {which}: the frame at {x},{y}");
            }
        }
    }

    #[test]
    fn the_bookcase_slides_all_the_way_open_waits_and_shuts_again() {
        let door = SecretDoor { opens: 8.0 };
        assert_eq!(door.aside(0.0), 0);
        assert_eq!(door.aside(7.9), 0);
        let mut last = 0;
        let mut widest = 0;
        let mut open_for = 0;
        for tenth in 0..400 {
            let aside = door.aside(tenth as f32 / 10.0);
            assert!(aside % 2 == 0 && (0..=SLIDE).contains(&aside));
            // (Looked at ten times a second, and it steps ten times a
            // second: so now and then two steps fall between two looks.)
            assert!((aside - last).abs() <= 2 * SLIDE_STEP, "it moves in small steps, not {last} to {aside}");
            widest = widest.max(aside);
            open_for += (aside == SLIDE) as i32;
            last = aside;
        }
        assert_eq!(widest, SLIDE);
        assert!((85..=95).contains(&open_for), "open for {open_for} tenths of a second");
        assert_eq!(last, 0, "and it is shut again well before the scene ends");
        // All of it fits in the scene's shortest showing, 36 seconds.
        let latest = 10.0 + 2.0 * SLIDE as f32 / (SLIDE_STEP as f32 * SLIDE_RATE) + OPEN_FOR;
        assert!(latest < 36.0, "{latest}");
    }

    #[test]
    fn shut_the_bookcase_hides_everything_behind_it() {
        // The stairs and the sign, then the bookcase over them: nothing of
        // the doorway shows. (Drawn on a canvas wide enough to hold it.)
        let mut with_door = Canvas::wide(732);
        let mut plain = Canvas::wide(732);
        secret_stairs(&mut with_door);
        bookcase(&mut with_door);
        bookcase(&mut plain);
        assert_eq!(with_door.px, plain.px);
        // And open, the sign can be read: yellow letters on the board.
        let mut open = Canvas::wide(732);
        secret_stairs(&mut open);
        let mid = (SHELVES.0 + SHELVES.1) / 2;
        let lettering = (52..=62).flat_map(|y| (mid - 18..=mid + 8).map(move |x| (x, y))).filter(|&(x, y)| open.get(x, y) == YELLOW).count();
        assert!(lettering > 30, "{lettering} cells of lettering");
    }
}
