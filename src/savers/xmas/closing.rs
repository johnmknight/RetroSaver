//! The closing card: "and a Happy New Year" (the bar above already says
//! Merry Christmas) inside a string of coloured lights that chase round the
//! edge of the picture.
//!
//! The demos this is modelled on ended with a text card: Commodore's with
//! its sales pitch and a flashing price. This is ours, with nothing to sell.
//!
//! On a wide screen the paper, the snow and the string of lights go out to
//! the edges of the screen, so the lights chase round the whole of it, and
//! more holly is pinned along the wings. The words stay in the middle.
//!
//! On a monitor turned on its side it is the same card stood on end: the
//! string goes round the tall screen, the words stay in the middle of it,
//! and there is holly at the head and the foot.

use super::ega::*;
use super::title::holly;
use super::Scene;

pub fn new(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene> {
    // The old picture's middle in the middle of the screen, both ways: the
    // words are then in the middle of any screen without being moved.
    let c = Canvas::fit(width, height, W / 2, 0.5);
    let count = (40.0 * snow * (c.w * c.h) as f32 / (W * H) as f32) as usize;
    let snow = Snow::new(seed, count, c.left(), c.top() + TOP, c.right(), c.bottom());
    Box::new(Closing { t: 0.0, frame: c, snow })
}

struct Closing {
    t: f32,
    /// An empty canvas of the size the card is drawn on.
    frame: Canvas,
    snow: Snow,
}

/// The bulbs' colours, in the order they hang on the string.
const BULBS: [u8; 5] = [LRED, YELLOW, LGREEN, LCYAN, LMAGENTA];

/// Where the string of lights runs: a rectangle this far inside the
/// picture's left and right edges, this far below its top (to clear the
/// title bar) and this far above its bottom.
const STRING_INSET: i32 = 12;
const STRING_DROP: i32 = 22;
const STRING_RISE: i32 = 10;

/// Cells between one bulb and the next along the string.
const BULB_EVERY: i32 = 14;

impl Scene for Closing {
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
        // Dark green, like wrapping paper, with a small gold fleck.
        let (left, right, top, bottom) = (c.left(), c.right(), c.top(), c.bottom());
        c.rect(left, top, right, bottom, Paint(GREEN, BLACK));
        for y in ((top + TOP).div_euclid(12) * 12 + 6..=bottom).step_by(12) {
            let shift = if y.div_euclid(12) % 2 == 0 { 0 } else { 8 };
            for x in (left.div_euclid(16) * 16 + shift + 4..=right).step_by(16) {
                c.put(x, y, flat(YELLOW));
            }
        }
        self.snow.draw(c, |_, _| true);

        // The string, then a bulb every so often along it. Walk the
        // rectangle's edge clockwise from its top left corner.
        let (x0, y0, x1, y1) = (left + STRING_INSET, top + STRING_DROP, right - STRING_INSET, bottom - STRING_RISE);
        for (ax, ay, bx, by) in [(x0, y0, x1, y0), (x1, y0, x1, y1), (x1, y1, x0, y1), (x0, y1, x0, y0)] {
            c.line(ax, ay, bx, by, BLACK);
        }
        let (wide, tall) = (x1 - x0, y1 - y0);
        let around = 2 * (wide + tall);
        let phase = tick(self.t, 3.0);
        for n in 0..around / BULB_EVERY {
            let d = n * BULB_EVERY;
            let (x, y) = if d < wide {
                (x0 + d, y0)
            } else if d < wide + tall {
                (x1, y0 + d - wide)
            } else if d < 2 * wide + tall {
                (x1 - (d - wide - tall), y1)
            } else {
                (x0, y1 - (d - 2 * wide - tall))
            };
            // Two bulbs in three are lit, and the dark one moves along.
            let lit = (n + phase).rem_euclid(3) != 0;
            let colour = BULBS[n as usize % BULBS.len()];
            c.ellipse(x, y, 3, 3, flat(BLACK));
            c.ellipse(x, y, 2, 2, flat(if lit { colour } else { DGRAY }));
            if lit {
                c.put(x - 1, y - 1, flat(WHITE));
            }
        }

        // The words.
        let small = "and a";
        let mid = |words: &str, scale: i32| (left + right + 1 - text_width(words, scale)) / 2;
        c.text(mid(small, 2) + 1, 47, small, BLACK, 2);
        c.text(mid(small, 2), 46, small, WHITE, 2);
        for (line, y) in [("Happy", 70), ("New Year", 116)] {
            let x = mid(line, 4);
            c.text(x + 2, y + 2, line, RED, 4);
            c.text(x, y, line, YELLOW, 4);
        }
        if c.h > H {
            // A tall screen: a sprig in each corner, inside the string.
            for y in [top + 48, bottom - 32] {
                holly(c, left + 44, y);
                holly(c, right - 44, y);
            }
        } else {
            holly(c, 62, 170);
            holly(c, W - 62, 170);
        }
        // On a wide screen, more sprigs out along the wings: high and low by
        // turns, and none so near the edge as to touch the string.
        let mut k = 1;
        while 62 - 96 * k > left + 30 {
            let y = if k % 2 == 1 { 52 } else { 170 };
            holly(c, 62 - 96 * k, y);
            holly(c, W - 62 + 96 * k, y);
            k += 1;
        }
    }
}
