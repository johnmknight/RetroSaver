//! The opening card: a snowy night, the greeting printed a letter at a
//! time, and the snow slowly piling up along the bottom.
//!
//! The 1982 Commodore demo opened the same way, with snow settling and a
//! greeting appearing letter by letter; the picture here is our own.
//!
//! On a wide screen the sky, the stars, the drift and the falling snow run
//! from edge to edge, with more pines standing in the drift either side.
//! The greeting stays in the middle.
//!
//! On a monitor turned on its side the card is composed afresh for the tall
//! shape: the sky is most of it, the greeting sits a third of the way down
//! with the holly close in either side, and the pines stand in from the two
//! edges of the screen.

use super::ega::*;
use super::Scene;

pub fn new(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    // The card has no subject to keep in view but its words, which are
    // placed by the canvas's own middle: so the old picture's middle goes in
    // the middle, both ways.
    let c = Canvas::fit(width, height, W / 2, 0.5);
    let count = (90.0 * snow * (c.w * c.h) as f32 / (W * H) as f32) as usize;
    let snow = Snow::new(seed, count, c.left(), c.top() + TOP, c.right(), c.bottom());
    Box::new(Title { t: 0.0, seed: seed as i32, frame: c, snow })
}

struct Title {
    t: f32,
    seed: i32,
    /// An empty canvas of the size the card is drawn on.
    frame: Canvas,
    snow: Snow,
}

/// One pine standing in the drift, its trunk at column `x`. Every other one
/// (`back`) stands a little higher, as if further off.
fn pine(c: &mut Canvas, x: i32, back: bool) {
    let foot = c.bottom() - 7 - back as i32 * 6;
    for tier in 0..4 {
        let (top, half) = (foot - 44 + tier * 10, 5 + tier * 4);
        c.poly(&[(x, top), (x - half, top + 14), (x + half + 1, top + 14)], Paint(GREEN, BLACK));
        c.line(x - half + 2, top + 13, x - 1, top + 3, WHITE);
    }
    c.rect(x - 1, foot, x + 1, foot + 8, flat(BROWN));
}

const LINES: [(&str, i32); 2] = [("Season's", 58), ("Greetings", 92)];

/// Seconds before the first letter, and between letters.
const FIRST_LETTER: f32 = 1.5;
const LETTER_EVERY: f32 = 0.22;

/// A sprig of holly: three leaves and three berries, centred on (x, y).
pub(super) fn holly(c: &mut Canvas, x: i32, y: i32) {
    for (dx, dy) in [(-9, -2), (9, -2), (0, 6)] {
        c.ellipse(x + dx, y + dy, 8, 4, flat(GREEN));
        c.line(x + dx - 6, y + dy, x + dx + 6, y + dy, LGREEN);
        // The prickles: notches of sky cut into the leaf's edge.
        for n in [-5, 0, 5] {
            c.put(x + dx + n, y + dy - 4, flat(LGREEN));
            c.put(x + dx + n, y + dy + 4, flat(LGREEN));
        }
    }
    for (dx, dy) in [(-2, 0), (2, 0), (0, -3)] {
        c.ellipse(x + dx, y + dy, 2, 2, flat(RED));
        c.put(x + dx - 1, y + dy - 1, flat(LRED));
    }
}

impl Scene for Title {
    fn width(&self) -> i32 {
        self.frame.w
    }

    fn canvas(&self) -> Canvas {
        self.frame.blank()
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        self.snow.step(dt);
    }

    fn draw(&self, c: &mut Canvas) {
        // Night sky, with a few stars that twinkle.
        let (left, right, w) = (c.left(), c.right(), c.w);
        let (top, floor, tall) = (c.top(), c.bottom() + 1, c.h > H);
        c.rect(left, top, right, floor - 1, Paint(BLUE, BLACK));
        // (The first 60 stars are the old picture's, over its 320 columns; a
        // wider sky has more in proportion, out in the wings. A tall sky is
        // sprinkled afresh, all the way down to the drift.)
        for i in 0..60 * w * c.h / (W * H) {
            let (x, y) = if tall {
                (left + (hash(i, 11) % w as u32) as i32, top + TOP + (hash(i, 12) % (c.h - 80) as u32) as i32)
            } else if i < 60 {
                ((hash(i, 11) % W as u32) as i32, TOP + (hash(i, 12) % 120) as i32)
            } else {
                (wing_column(left, w, hash(i, 11)), TOP + (hash(i, 12) % 120) as i32)
            };
            let lit = hash(i + tick(self.t, 2.0), 13) % 5 != 0;
            c.put(x, y, flat(if lit { WHITE } else { DGRAY }));
        }

        // The drift along the bottom: it starts as a thin line of snow and
        // rises for the first half minute.
        let depth = 8.0 + (self.t * 1.1).min(34.0);
        // Pines standing in it, drawn first so the snow buries their feet.
        // Four in the old picture, and on a wider screen more of them going
        // off both ways, unevenly spaced.
        for side in [1, -1] {
            let (mut x, mut n) = (if side > 0 { 300 } else { 22 }, side);
            loop {
                x += side * (34 + (hash(n, 14) % 30) as i32);
                if x < left - 20 || x > right + 20 {
                    break;
                }
                pine(c, x, n.rem_euclid(2) == 0);
                n += side;
            }
        }
        // (Counted in from the old picture's edges; on a tall screen, which
        // is narrower than that, from the screen's own.)
        let (l, r) = if tall { (left, right) } else { (0, W - 1) };
        for (i, &x) in [l + 22, l + 58, r - 51, r - 19].iter().enumerate() {
            pine(c, x, i % 2 == 1);
        }
        // The top of the drift: a point every 20 cells, from just off the
        // left edge to just off the right.
        let top: Vec<(i32, i32)> = (left.div_euclid(20)..=right.div_euclid(20) + 1)
            .map(|i| {
                let x = i * 20;
                let bump = (x as f32 * 0.045 + self.seed as f32).sin() * 5.0 + (x as f32 * 0.11).sin() * 2.0;
                (x, floor - (depth + bump) as i32)
            })
            .collect();
        let mut edge = top.clone();
        edge.push((top[top.len() - 1].0, floor));
        edge.push((top[0].0, floor));
        c.poly(&edge, flat(WHITE));
        // Blue shadow in the hollows of the drift.
        for pair in top.windows(2) {
            if pair[1].1 > pair[0].1 {
                c.poly(&[pair[0], pair[1], (pair[1].0, pair[1].1 + 6), (pair[0].0, pair[0].1 + 6)], Paint(WHITE, LBLUE));
            }
        }

        self.snow.draw(c, |_, _| true);

        // The greeting, as many letters as have been printed so far. Each
        // is white with a red shadow down and to the right.
        // On a tall screen they sit a third of the way down it, which is a
        // little above where the old picture's rows fall.
        let lift = if tall { (c.h - H) / 6 } else { 0 };
        let mut shown = ((self.t - FIRST_LETTER) / LETTER_EVERY).floor() as i32;
        for (line, y) in LINES {
            let y = y - lift;
            let n = shown.clamp(0, line.chars().count() as i32) as usize;
            shown -= line.chars().count() as i32;
            let part: String = line.chars().take(n).collect();
            let x = (left + right + 1 - text_width(line, 3)) / 2;
            c.text(x + 2, y + 2, &part, RED, 3);
            c.text(x, y, &part, WHITE, 3);
        }
        // Holly either side, once the last letter is up.
        if shown >= 0 {
            let inset = if tall { left + 30 } else { 40 };
            holly(c, inset, 34 - lift);
            holly(c, left + right - inset, 34 - lift);
        }
    }
}
