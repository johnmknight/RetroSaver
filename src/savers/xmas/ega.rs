//! The drawing kit every Retro PC Christmas scene is made with.
//!
//! The look is that of a late-1980s PC adventure game: a picture 320 cells
//! wide and 200 tall, in the 16 colours the EGA graphics card had and no
//! others. Artists of the time got extra shades by DITHERING, laying two
//! colours in a checkerboard so that from a little way off they read as one
//! in between: red and black for dark red, white and light blue for snow in
//! shadow. `Paint` is exactly that, a pair of colours, and every shape here
//! is filled with one.
//!
//! Nothing is loaded from a file. Each scene is a list of shapes, drawn by
//! code, which keeps the screensaver a single small program and makes every
//! picture easy to change.

/// The size, in cells, of the picture the originals had, and the size every
/// scene was first composed for. A screen of another shape gets a canvas of
/// another size, with these 320 x 200 cells somewhere inside it (see
/// `Canvas`): wider on a wide screen, where a scene carries its picture on
/// to both edges; narrower and much taller on a monitor turned on its side,
/// where it carries on upwards and downwards.
pub const W: i32 = 320;
pub const H: i32 = 200;

/// The top rows belong to the white title bar (see `title_bar`). Scenes
/// draw the whole picture; anything they put above this row is covered.
pub const TOP: i32 = 12;

/// The 16 EGA colours as 0x00RRGGBB, in the card's own order.
pub const EGA: [u32; 16] = [
    0x000000, 0x0000AA, 0x00AA00, 0x00AAAA, 0xAA0000, 0xAA00AA, 0xAA5500, 0xAAAAAA,
    0x555555, 0x5555FF, 0x55FF55, 0x55FFFF, 0xFF5555, 0xFF55FF, 0xFFFF55, 0xFFFFFF,
];

pub const BLACK: u8 = 0;
pub const BLUE: u8 = 1;
pub const GREEN: u8 = 2;
pub const CYAN: u8 = 3;
pub const RED: u8 = 4;
pub const MAGENTA: u8 = 5;
pub const BROWN: u8 = 6;
pub const LGRAY: u8 = 7;
pub const DGRAY: u8 = 8;
pub const LBLUE: u8 = 9;
pub const LGREEN: u8 = 10;
pub const LCYAN: u8 = 11;
pub const LRED: u8 = 12;
pub const LMAGENTA: u8 = 13;
pub const YELLOW: u8 = 14;
pub const WHITE: u8 = 15;

/// Two colours laid in a checkerboard. Two the same is a flat colour.
#[derive(Clone, Copy)]
pub struct Paint(pub u8, pub u8);

/// A flat colour as a paint.
pub fn flat(c: u8) -> Paint {
    Paint(c, c)
}

/// A picture of colour numbers (0 to 15), `w` cells wide and `h` tall.
///
/// WHERE x = 0 AND y = 0 ARE
///   Shapes are placed by x and y, and in a canvas of the old size x runs
///   from 0 at the left edge to 319 at the right, and y from 0 at the top to
///   199 at the bottom. A canvas of another size is a different WINDOW onto
///   the same numbers. A wider one shows columns either side of the old
///   picture, which have x below 0 and above 319. A taller one shows rows
///   above and below it, which have y below 0 and above 199. A narrower one
///   (a monitor turned on its side) shows only some of the old columns:
///   those round whatever x the scene chose to keep in the middle.
///   `left()`, `right()`, `top()` and `bottom()` say what the window shows.
///   So a scene's subject is drawn with the numbers it always had, whatever
///   the screen, and only what it adds round it needs to ask how big the
///   picture is.
#[derive(Clone)]
pub struct Canvas {
    /// The cells, row by row from the top; each row runs from the canvas's
    /// own left edge (which is x = `left()`, not necessarily x = 0).
    pub px: Vec<u8>,
    /// Width and height in cells.
    pub w: i32,
    pub h: i32,
    /// How many columns there are to the left of x = 0 (fewer than none, in
    /// a canvas too narrow to show the old picture's left edge), and how
    /// many rows above y = 0.
    ox: i32,
    oy: i32,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas::new()
    }
}

impl Canvas {
    /// A canvas of the old size, 320 x 200.
    pub fn new() -> Self {
        Canvas::wide(W)
    }

    /// A canvas `w` cells wide (never narrower than the old 320), with the
    /// old picture's 320 columns in its middle.
    pub fn wide(w: i32) -> Self {
        Canvas::fit(w.max(W), H, W / 2, 0.0)
    }

    /// A canvas `w` cells wide and `h` tall (never shorter than the old
    /// 200), placed over the old picture so that column `centre` is in the
    /// middle of it, and so that `above` (0 to 1) of the rows it has beyond
    /// the old 200 are above the old picture and the rest below.
    ///
    /// A scene picks `centre` and `above` to suit itself: its subject may
    /// not be in the middle of the old picture, and an outdoor scene wants
    /// its spare rows as sky where a room wants more floor.
    pub fn fit(w: i32, h: i32, centre: i32, above: f32) -> Self {
        let h = h.max(H);
        let oy = ((h - H) as f32 * above).round() as i32;
        Canvas { px: vec![BLACK; (w * h) as usize], w, h, ox: w / 2 - centre, oy }
    }

    /// An empty canvas of the same size and placing as this one.
    pub fn blank(&self) -> Self {
        Canvas { px: vec![BLACK; self.px.len()], ..*self }
    }

    /// The y of the top row: 0 in a canvas of the old height, below 0 in a
    /// taller one.
    pub fn top(&self) -> i32 {
        -self.oy
    }

    /// The y of the bottom row: 199 in a canvas of the old height.
    pub fn bottom(&self) -> i32 {
        self.h - self.oy - 1
    }

    /// The x of the leftmost column: 0 in a canvas of the old size, below 0
    /// in a wider one.
    pub fn left(&self) -> i32 {
        -self.ox
    }

    /// The x of the rightmost column: 319 in a canvas of the old size.
    pub fn right(&self) -> i32 {
        self.w - self.ox - 1
    }

    /// Do some drawing with everything moved `dx` cells to the right: the
    /// way to put a second copy of something further along a wide picture
    /// without rewriting its numbers. `dx` must be even, or the copy's
    /// dithering would be the other way round from the picture's and show
    /// as a seam where they meet.
    pub fn shifted(&mut self, dx: i32, draw: impl FnOnce(&mut Canvas)) {
        self.shifted_by(dx, 0, draw);
    }

    /// As `shifted`, and `dy` cells down as well. It is `dx + dy` that must
    /// be even.
    pub fn shifted_by(&mut self, dx: i32, dy: i32, draw: impl FnOnce(&mut Canvas)) {
        assert!((dx + dy) % 2 == 0, "an odd shift would turn the dithering round");
        self.ox += dx;
        self.oy += dy;
        draw(self);
        self.ox -= dx;
        self.oy -= dy;
    }

    /// Where the cell (x, y) is in `px`, or `None` if it is off the picture.
    pub fn at(&self, x: i32, y: i32) -> Option<usize> {
        let (col, row) = (x + self.ox, y + self.oy);
        if col >= 0 && col < self.w && row >= 0 && row < self.h {
            Some((row * self.w + col) as usize)
        } else {
            None
        }
    }

    /// Become a copy of another picture of the same width, without
    /// allocating.
    pub fn copy_from(&mut self, other: &Canvas) {
        self.px.copy_from_slice(&other.px);
    }

    /// One cell. Anything off the picture is quietly ignored, so shapes can
    /// run over the edge.
    pub fn put(&mut self, x: i32, y: i32, p: Paint) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = if (x + y) & 1 == 0 { p.0 } else { p.1 };
        }
    }

    /// The colour at a cell; black off the picture.
    pub fn get(&self, x: i32, y: i32) -> u8 {
        match self.at(x, y) {
            Some(i) => self.px[i],
            None => BLACK,
        }
    }

    /// Filled rectangle, both corners included.
    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, p: Paint) {
        for y in y0.max(self.top())..=y1.min(self.bottom()) {
            for x in x0.max(self.left())..=x1.min(self.right()) {
                self.put(x, y, p);
            }
        }
    }

    /// Filled ellipse with the given centre and radii.
    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, p: Paint) {
        for y in -ry..=ry {
            for x in -rx..=rx {
                let fx = x as f32 / (rx as f32 + 0.5);
                let fy = y as f32 / (ry as f32 + 0.5);
                if fx * fx + fy * fy <= 1.0 {
                    self.put(cx + x, cy + y, p);
                }
            }
        }
    }

    /// Filled polygon. For each row, find where the outline crosses it and
    /// fill between pairs of crossings.
    pub fn poly(&mut self, pts: &[(i32, i32)], p: Paint) {
        let ymin = pts.iter().map(|q| q.1).min().unwrap_or(0).max(self.top());
        let ymax = pts.iter().map(|q| q.1).max().unwrap_or(-1).min(self.bottom());
        let mut xs: Vec<f32> = Vec::new();
        for y in ymin..=ymax {
            let fy = y as f32 + 0.5;
            xs.clear();
            for i in 0..pts.len() {
                let (ax, ay) = (pts[i].0 as f32, pts[i].1 as f32);
                let q = pts[(i + 1) % pts.len()];
                let (bx, by) = (q.0 as f32, q.1 as f32);
                if (ay <= fy && by > fy) || (by <= fy && ay > fy) {
                    xs.push(ax + (fy - ay) / (by - ay) * (bx - ax));
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    for x in pair[0].round() as i32..pair[1].round() as i32 {
                        self.put(x, y, p);
                    }
                }
            }
        }
    }

    /// A line one cell thick.
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            self.put(x0 + (x1 - x0) * i / steps, y0 + (y1 - y0) * i / steps, flat(c));
        }
    }

    /// Text in the built-in letters, its top left at (x, y). `scale` makes
    /// each dot of a letter that many cells square.
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u8, scale: i32) {
        let mut x = x;
        for ch in s.chars() {
            if let Some((rows, drop)) = glyph(ch) {
                for (j, row) in rows.iter().enumerate() {
                    for (i, cell) in row.bytes().enumerate() {
                        if cell == b'X' {
                            let (px, py) = (x + i as i32 * scale, y + (j as i32 + drop) * scale);
                            self.rect(px, py, px + scale - 1, py + scale - 1, flat(c));
                        }
                    }
                }
            }
            x += advance(ch) * scale;
        }
    }
}

/// How far one character moves the pen, in dots.
fn advance(ch: char) -> i32 {
    match ch {
        ' ' => 4,
        '\'' | '!' | '.' | ',' => 4,
        _ => 6,
    }
}

/// Width in cells of a piece of text at a scale.
pub fn text_width(s: &str, scale: i32) -> i32 {
    (s.chars().map(advance).sum::<i32>() - 1) * scale
}

/// A letter as seven rows of five dots, and how many rows lower than usual
/// it is drawn (2 for letters with a tail below the line: g, p, q, y).
fn glyph(c: char) -> Option<([&'static str; 7], i32)> {
    let rows = match c {
        'A' => [".XXX.", "X...X", "X...X", "XXXXX", "X...X", "X...X", "X...X"],
        'B' => ["XXXX.", "X...X", "X...X", "XXXX.", "X...X", "X...X", "XXXX."],
        'C' => [".XXX.", "X...X", "X....", "X....", "X....", "X...X", ".XXX."],
        'D' => ["XXXX.", "X...X", "X...X", "X...X", "X...X", "X...X", "XXXX."],
        'E' => ["XXXXX", "X....", "X....", "XXXX.", "X....", "X....", "XXXXX"],
        'F' => ["XXXXX", "X....", "X....", "XXXX.", "X....", "X....", "X...."],
        'G' => [".XXX.", "X...X", "X....", "X.XXX", "X...X", "X...X", ".XXXX"],
        'H' => ["X...X", "X...X", "X...X", "XXXXX", "X...X", "X...X", "X...X"],
        'I' => [".XXX.", "..X..", "..X..", "..X..", "..X..", "..X..", ".XXX."],
        'J' => ["..XXX", "...X.", "...X.", "...X.", "...X.", "X..X.", ".XX.."],
        'K' => ["X...X", "X..X.", "X.X..", "XX...", "X.X..", "X..X.", "X...X"],
        'L' => ["X....", "X....", "X....", "X....", "X....", "X....", "XXXXX"],
        'M' => ["X...X", "XX.XX", "X.X.X", "X.X.X", "X...X", "X...X", "X...X"],
        'N' => ["X...X", "XX..X", "X.X.X", "X..XX", "X...X", "X...X", "X...X"],
        'O' => [".XXX.", "X...X", "X...X", "X...X", "X...X", "X...X", ".XXX."],
        'P' => ["XXXX.", "X...X", "X...X", "XXXX.", "X....", "X....", "X...."],
        'Q' => [".XXX.", "X...X", "X...X", "X...X", "X.X.X", "X..X.", ".XX.X"],
        'R' => ["XXXX.", "X...X", "X...X", "XXXX.", "X.X..", "X..X.", "X...X"],
        'S' => [".XXXX", "X....", "X....", ".XXX.", "....X", "....X", "XXXX."],
        'T' => ["XXXXX", "..X..", "..X..", "..X..", "..X..", "..X..", "..X.."],
        'U' => ["X...X", "X...X", "X...X", "X...X", "X...X", "X...X", ".XXX."],
        'V' => ["X...X", "X...X", "X...X", "X...X", "X...X", ".X.X.", "..X.."],
        'W' => ["X...X", "X...X", "X...X", "X.X.X", "X.X.X", "XX.XX", "X...X"],
        'X' => ["X...X", "X...X", ".X.X.", "..X..", ".X.X.", "X...X", "X...X"],
        'Y' => ["X...X", "X...X", ".X.X.", "..X..", "..X..", "..X..", "..X.."],
        'Z' => ["XXXXX", "....X", "...X.", "..X..", ".X...", "X....", "XXXXX"],
        'a' => [".....", ".....", ".XXX.", "....X", ".XXXX", "X...X", ".XXXX"],
        'b' => ["X....", "X....", "XXXX.", "X...X", "X...X", "X...X", "XXXX."],
        'c' => [".....", ".....", ".XXX.", "X....", "X....", "X...X", ".XXX."],
        'd' => ["....X", "....X", ".XXXX", "X...X", "X...X", "X...X", ".XXXX"],
        'e' => [".....", ".....", ".XXX.", "X...X", "XXXXX", "X....", ".XXX."],
        'f' => ["..XX.", ".X..X", ".X...", "XXX..", ".X...", ".X...", ".X..."],
        'g' => [".XXXX", "X...X", "X...X", ".XXXX", "....X", "....X", ".XXX."],
        'h' => ["X....", "X....", "X.XX.", "XX..X", "X...X", "X...X", "X...X"],
        'i' => ["..X..", ".....", ".XX..", "..X..", "..X..", "..X..", ".XXX."],
        'j' => ["...X.", ".....", "..XX.", "...X.", "...X.", "X..X.", ".XX.."],
        'k' => ["X....", "X....", "X..X.", "X.X..", "XX...", "X.X..", "X..X."],
        'l' => [".XX..", "..X..", "..X..", "..X..", "..X..", "..X..", ".XXX."],
        'm' => [".....", ".....", "XX.X.", "X.X.X", "X.X.X", "X.X.X", "X.X.X"],
        'n' => [".....", ".....", "X.XX.", "XX..X", "X...X", "X...X", "X...X"],
        'o' => [".....", ".....", ".XXX.", "X...X", "X...X", "X...X", ".XXX."],
        'p' => ["XXXX.", "X...X", "X...X", "XXXX.", "X....", "X....", "X...."],
        'q' => [".XXXX", "X...X", "X...X", ".XXXX", "....X", "....X", "....X"],
        'r' => [".....", ".....", "X.XX.", "XX..X", "X....", "X....", "X...."],
        's' => [".....", ".....", ".XXXX", "X....", ".XXX.", "....X", "XXXX."],
        't' => [".X...", ".X...", "XXXX.", ".X...", ".X...", ".X..X", "..XX."],
        'u' => [".....", ".....", "X...X", "X...X", "X...X", "X..XX", ".XX.X"],
        'v' => [".....", ".....", "X...X", "X...X", "X...X", ".X.X.", "..X.."],
        'w' => [".....", ".....", "X...X", "X...X", "X.X.X", "X.X.X", ".X.X."],
        'x' => [".....", ".....", "X...X", ".X.X.", "..X..", ".X.X.", "X...X"],
        'y' => ["X...X", "X...X", "X...X", ".XXXX", "....X", "....X", ".XXX."],
        'z' => [".....", ".....", "XXXXX", "...X.", "..X..", ".X...", "XXXXX"],
        '\'' => [".X...", ".X...", "X....", ".....", ".....", ".....", "....."],
        '!' => [".X...", ".X...", ".X...", ".X...", ".X...", ".....", ".X..."],
        '.' => [".....", ".....", ".....", ".....", ".....", ".....", ".X..."],
        ',' => [".....", ".....", ".....", ".....", ".....", ".X...", "X...."],
        _ => return None,
    };
    Some((rows, if matches!(c, 'g' | 'p' | 'q' | 'y') { 2 } else { 0 }))
}

/// The white bar across the top with the greeting in it, as the old games
/// had a menu bar. Drawn over every scene by the show itself.
///
/// It goes across the top of the canvas, wherever that is, with the words
/// in the middle of the canvas.
pub fn title_bar(c: &mut Canvas, title: &str) {
    let (l, r, t) = (c.left(), c.right(), c.top());
    c.rect(l, t, r, t + TOP - 2, flat(WHITE));
    c.rect(l, t + TOP - 1, r, t + TOP - 1, flat(BLACK));
    c.text((l + r + 1 - text_width(title, 1)) / 2, t + 1, title, BLACK, 1);
}

/// A repeatable scramble of two numbers: "random" detail (which stone is
/// darker, where a star sits) that is the same every time it is asked for.
pub fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// A column in one of the wings of a picture `w` cells wide whose leftmost
/// column is `left`: never one of the old picture's 320. `pick` (any number,
/// a `hash` say) chooses which. For scattering the extra stars, hollows and
/// so on that a wider picture has, without adding any to the middle, which
/// must look the same on every screen. Only for a picture wider than 320.
pub fn wing_column(left: i32, w: i32, pick: u32) -> i32 {
    let along = (pick % (w - W) as u32) as i32;
    if along < -left {
        left + along
    } else {
        W + along + left
    }
}

// ---------------------------------------------------------------------------
// Easter eggs
// ---------------------------------------------------------------------------

/// How often an easter egg turns up: this share of a scene's showings.
pub const EGG_CHANCE: f32 = 0.30;

/// FOR LOOKING AT THE EASTER EGGS: set this environment variable (to
/// anything) before starting the screensaver and every egg turns up in
/// every showing. Nothing sets it in ordinary use.
pub const EGGS_VARIABLE: &str = "RETROSAVER_XMAS_EGGS";

/// Does easter egg number `which` turn up in the showing with this seed?
/// About three times in ten, each egg and each showing rolling for itself.
///
/// The eggs are things that have no business in the picture, slipped in
/// for whoever happens to be looking: a police box on the street, a
/// spacecraft over the snowman. Each scene's file says what its own are.
pub fn egg(seed: i32, which: i32) -> bool {
    static ALWAYS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALWAYS.get_or_init(|| std::env::var_os(EGGS_VARIABLE).is_some()) || hash01(seed, 9000 + which) < EGG_CHANCE
}

/// `hash` as a fraction from 0 up to (not including) 1.
pub fn hash01(a: i32, b: i32) -> f32 {
    (hash(a, b) >> 8) as f32 / (1u32 << 24) as f32
}

/// Which frame of an animation that changes `rate` times a second is
/// showing at time `t`. The old machines redrew a flame or a blinking light
/// a few times a second, not smoothly; stepping time like this is what
/// gives the scenes that gait.
pub fn tick(t: f32, rate: f32) -> i32 {
    (t * rate).floor() as i32
}

// ---------------------------------------------------------------------------
// Falling snow
// ---------------------------------------------------------------------------

struct Flake {
    x: f32,
    y: f32,
    /// Cells a second downward. Near flakes fall faster and are brighter.
    fall: f32,
    /// Where this flake is in its own side-to-side sway.
    phase: f32,
    near: bool,
}

/// Snow falling inside a rectangle of the picture: each flake on its own,
/// swaying a little, and all of them leaning together when a gust comes.
pub struct Snow {
    flakes: Vec<Flake>,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    t: f32,
}

impl Snow {
    /// `count` flakes inside the rectangle (corners included), placed from
    /// `seed`.
    pub fn new(seed: u64, count: usize, x0: i32, y0: i32, x1: i32, y1: i32) -> Snow {
        let s = seed as i32;
        let (w, h) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
        let flakes = (0..count as i32)
            .map(|i| {
                let near = hash(i, s ^ 3) % 3 == 0;
                Flake {
                    x: x0 as f32 + hash01(i, s) * w,
                    y: y0 as f32 + hash01(i, s ^ 1) * h,
                    fall: if near { 16.0 } else { 9.0 } + hash01(i, s ^ 2) * 6.0,
                    phase: hash01(i, s ^ 4) * 6.28,
                    near,
                }
            })
            .collect();
        Snow { flakes, x0, y0, x1, y1, t: 0.0 }
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        // A gust: a slow wave that now and then pushes everything sideways.
        let gust = ((self.t * 0.23).sin() * (self.t * 0.071).sin()).powi(3) * 30.0;
        let (w, h) = ((self.x1 - self.x0 + 1) as f32, (self.y1 - self.y0 + 1) as f32);
        for f in &mut self.flakes {
            f.y += f.fall * dt;
            f.x += ((self.t * 1.3 + f.phase).sin() * 3.0 + gust * if f.near { 1.0 } else { 0.6 }) * dt;
            if f.y > self.y1 as f32 + 1.0 {
                f.y -= h;
            }
            if f.x < self.x0 as f32 {
                f.x += w;
            } else if f.x > self.x1 as f32 + 1.0 {
                f.x -= w;
            }
        }
    }

    /// Draw every flake for which `open(x, y)` is true: the scene says where
    /// snow can be seen (the sky, not the wall in front of it).
    pub fn draw(&self, c: &mut Canvas, open: impl Fn(i32, i32) -> bool) {
        for f in &self.flakes {
            let (x, y) = (f.x as i32, f.y as i32);
            if x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1 && open(x, y) {
                c.put(x, y, flat(if f.near { WHITE } else { LGRAY }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dithering_alternates_cell_by_cell() {
        let mut c = Canvas::new();
        c.rect(0, 0, 3, 1, Paint(RED, BLACK));
        assert_eq!(&c.px[0..4], &[RED, BLACK, RED, BLACK]);
        assert_eq!(&c.px[W as usize..W as usize + 4], &[BLACK, RED, BLACK, RED]);
    }

    #[test]
    fn shapes_may_run_off_the_picture() {
        let mut c = Canvas::new();
        c.ellipse(-5, -5, 20, 20, flat(WHITE));
        c.poly(&[(300, 190), (400, 250), (250, 260)], flat(WHITE));
        c.line(-10, -10, 400, 300, RED);
        assert_eq!(c.px.len(), (W * H) as usize);
    }

    #[test]
    fn a_wide_canvas_keeps_the_old_picture_in_its_middle() {
        let mut c = Canvas::wide(732);
        assert_eq!((c.left(), c.right()), (-206, 525));
        // The same shape lands on the same cells, counted from x = 0, and
        // with the same dither, as it does in a canvas of the old size.
        let mut old = Canvas::new();
        for canvas in [&mut c, &mut old] {
            canvas.rect(0, 0, W - 1, H - 1, Paint(RED, BLACK));
            canvas.ellipse(160, 100, 30, 20, Paint(WHITE, LBLUE));
        }
        for y in 0..H {
            for x in 0..W {
                assert_eq!(c.get(x, y), old.get(x, y));
            }
        }
        // The wings are there to be drawn on, and nothing is beyond them.
        c.put(-206, 5, flat(YELLOW));
        c.put(525, 5, flat(YELLOW));
        c.put(-207, 5, flat(YELLOW));
        c.put(526, 5, flat(YELLOW));
        assert_eq!((c.get(-206, 5), c.get(525, 5)), (YELLOW, YELLOW));
        assert_eq!(c.px.iter().filter(|&&p| p == YELLOW).count(), 2);
    }

    #[test]
    fn a_tall_narrow_canvas_is_a_window_on_the_same_picture() {
        // A 1080 x 1920 monitor at 5 pixels a cell, looking at the old
        // picture round its column 200, with three quarters of its spare
        // rows above.
        let mut c = Canvas::fit(216, 384, 200, 0.75);
        assert_eq!((c.left(), c.right(), c.top(), c.bottom()), (92, 307, -138, 245));
        let mut old = Canvas::new();
        for canvas in [&mut c, &mut old] {
            canvas.rect(-500, -500, 900, 900, Paint(RED, BLACK));
            canvas.ellipse(200, 100, 30, 20, Paint(WHITE, LBLUE));
            canvas.poly(&[(100, 20), (300, 180), (150, 190)], flat(GREEN));
        }
        for y in 0..H {
            for x in 92..=307 {
                assert_eq!(c.get(x, y), old.get(x, y), "at {x},{y}");
            }
        }
        // The rows above and below the old picture were painted too, in
        // the same dither (red where x + y is even), out to the corners.
        assert_eq!((c.get(92, -138), c.get(93, -138)), (RED, BLACK));
        assert_eq!((c.get(307, 245), c.get(306, 245)), (RED, BLACK));
        // And nothing is beyond them.
        assert_eq!((c.at(91, 0), c.at(308, 0), c.at(200, -139), c.at(200, 246)), (None, None, None, None));
        assert_eq!(c.blank().px.len(), 216 * 384);
    }

    #[test]
    fn an_easter_egg_turns_up_in_about_three_showings_in_ten_each_on_its_own() {
        let shows = |which: i32| (0..4000).filter(|&seed| egg(seed, which)).count();
        for which in [1, 2, 3, 771] {
            assert!((1080..1320).contains(&shows(which)), "egg {which}: {} of 4000", shows(which));
        }
        // Two eggs are not always in the same showings.
        let both = (0..4000).filter(|&seed| egg(seed, 1) && egg(seed, 2)).count();
        assert!((240..480).contains(&both), "both in {both} of 4000");
    }

    #[test]
    fn wing_columns_are_never_in_the_middle() {
        for (left, w) in [(-32, 384), (-206, 732), (-23, 366)] {
            let right = w + left - 1;
            let mut seen = (i32::MAX, i32::MIN);
            for pick in 0..5000 {
                let x = wing_column(left, w, pick);
                assert!((left..0).contains(&x) || (W..=right).contains(&x), "{x} for {left}, {w}");
                seen = (seen.0.min(x), seen.1.max(x));
            }
            assert_eq!(seen, (left, right), "both wings are used, to their ends");
        }
    }

    #[test]
    fn snow_stays_inside_its_rectangle() {
        let mut snow = Snow::new(7, 60, 20, 28, 84, 100);
        for _ in 0..2000 {
            snow.step(0.05);
        }
        let mut c = Canvas::new();
        snow.draw(&mut c, |_, _| true);
        for y in 0..H {
            for x in 0..W {
                if c.get(x, y) != BLACK {
                    assert!((20..=84).contains(&x) && (28..=100).contains(&y), "flake at {x},{y}");
                }
            }
        }
    }
}
