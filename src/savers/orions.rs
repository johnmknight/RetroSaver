//! Flying Orions - spacecraft drifting diagonally across the screen, each
//! slowly folding and unfolding its four solar arrays as it goes, and
//! stepping aside with a puff of thrusters when another is in the way.
//!
//! The format is the famous one - a flock of unlikely objects flying from
//! the top right of the screen to the bottom left, flapping - with Orion
//! spacecraft as the flock and the solar arrays as the wings. As in the
//! later versions of the original, members of the flock get out of each
//! other's way rather than flying straight through one another.
//!
//! THE ART
//! -------
//! 20 frames of 128x128 pixel art, compiled into the program from
//! assets/orion/frames.bin (made by scripts/pack-sprites.py):
//!
//!   0..15   solar arrays, fully folded (0) to fully deployed (15)
//!   16, 17  arrays folded, thrusters pushing the craft up-left (2 flickers)
//!   18, 19  arrays folded, thrusters pushing it down-right (2 flickers)
//!
//! Every pixel is either fully opaque or fully clear, so drawing is a plain
//! copy of the opaque pixels with no blending.
//!
//! UNITS
//! -----
//! As in every saver, the picture is measured in cells and the host enlarges
//! each cell to a block of screen pixels. One sprite pixel is one cell.

use std::sync::OnceLock;

use crate::host::auto_pixel;
use crate::rng::Rng;
use crate::settings::{Def, Kind, Settings};
use crate::sound::Sound;
use crate::{Saver, Spec};

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

mod cfg {
    pub const COUNT: usize = 0;
    pub const SPEED: usize = 1;
    pub const FOLDING: usize = 2;
    pub const STARS: usize = 3;
    pub const PIXEL: usize = 4;
    pub const AVOID: usize = 5;
    pub const SOUND: usize = 6;
    pub const VOLUME: usize = 7;
}

static DEFS: [Def; 8] = [
    Def { key: "Count", label: "Spacecraft", kind: Kind::Slider,
          min: 1, max: 40, default: 10, unit: "", zero_means: None },
    Def { key: "Speed", label: "Speed", kind: Kind::Slider,
          min: 25, max: 300, default: 100, unit: "%", zero_means: None },
    Def { key: "Folding", label: "Array folding", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("Off") },
    Def { key: "Stars", label: "Stars", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("None") },
    Def { key: "PixelSize", label: "Pixel size", kind: Kind::Slider,
          min: 0, max: 6, default: 0, unit: " px", zero_means: Some("Auto") },
    Def { key: "Avoidance", label: "Avoid each other", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "ThrusterSound", label: "Thruster sound", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "Volume", label: "Volume", kind: Kind::Slider,
          min: 0, max: 100, default: 40, unit: "%", zero_means: Some("Mute") },
];

const REGISTRY_KEY: &str = "Software\\RetroSaver\\FlyingOrions";

/// With "Pixel size" on Auto, aim for about this many cells along the
/// screen's shorter side. A spacecraft is 128 cells, so this makes each one
/// roughly an eighth of the screen's height: 1 screen pixel per cell at
/// 1080p, 2 at 1440p and 4K.
const AUTO_SHORT_SIDE_CELLS: f32 = 900.0;

fn pixel_size(settings: &Settings, short_side: i32) -> i32 {
    match settings.get(cfg::PIXEL) as i32 {
        0 => auto_pixel(short_side, AUTO_SHORT_SIDE_CELLS),
        chosen => chosen,
    }
}

fn create(w: i32, h: i32, settings: &Settings, seed: u64) -> Box<dyn Saver> {
    Box::new(Flock::new(w, h, settings, seed))
}

/// What the host needs to know to run this screensaver.
pub static SPEC: Spec = Spec {
    title: "RetroSaver Flying Orions",
    registry_key: REGISTRY_KEY,
    defs: &DEFS,
    help: Some("FlyingOrions.help"),
    credit: None,
    create,
    pixel_size,
    sound: None,
    // A short hiss, played once for each thruster burn.
    effect: Some(Sound {
        file: "rcs-thruster.mp3",
        enabled: |settings| settings.get(cfg::SOUND) != 0,
        volume: |settings| settings.get(cfg::VOLUME),
    }),
};

// ---------------------------------------------------------------------------
// Sprite data
// ---------------------------------------------------------------------------

/// Width and height of one sprite frame, in cells.
const SIZE: i32 = 128;
const FRAMES: usize = 20;
const FOLDED: usize = 0;
const DEPLOYED: usize = 15;
/// First of the two flicker frames for each thrust direction.
const THRUST_UP_LEFT: usize = 16;
const THRUST_DOWN_RIGHT: usize = 18;
const FRAME_PIXELS: usize = (SIZE * SIZE) as usize;

/// The packed frames: FRAMES x SIZE x SIZE pixels, 4 bytes each (B, G, R, A).
static PACKED: &[u8] = include_bytes!("../../assets/orion/frames.bin");

/// The frames as 32-bit 0xAARRGGBB pixels, decoded once on first use.
fn sprites() -> &'static [u32] {
    static DECODED: OnceLock<Vec<u32>> = OnceLock::new();
    DECODED.get_or_init(|| {
        // Checked here rather than trusted: a stale frames.bin of the wrong
        // size would otherwise show up as an out-of-range panic mid-flight.
        assert_eq!(PACKED.len(), FRAMES * FRAME_PIXELS * 4, "frames.bin is the wrong size");
        PACKED
            .chunks_exact(4)
            .map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]]))
            .collect()
    })
}

// ---------------------------------------------------------------------------
// Flight geometry
// ---------------------------------------------------------------------------
//
// Three directions matter, all as unit vectors in screen coordinates (x to
// the right, y DOWN):
//
//   HEADING   where every craft flies: two cells left for each one down.
//             The sprite is drawn nose-first along exactly this line.
//   ACROSS    at right angles to HEADING. Two craft collide only if they
//             are close together measured along ACROSS - craft further apart
//             than that are in different "lanes" and pass harmlessly.
//   SIDESTEP  the direction a craft moves when it fires its thrusters with
//             `side` = +1: straight up-left on screen, which is what the
//             thruster artwork was drawn for. (side = -1 is down-right.)
//
// SIDESTEP is not quite at right angles to HEADING - the art is an angled
// 3D view - so a sidestep of d cells shifts a craft's lane by d * LANE_SHIFT.

const HEADING: (f32, f32) = (-0.894_427, 0.447_214);
const ACROSS: (f32, f32) = (0.447_214, 0.894_427);
const SIDESTEP: (f32, f32) = (-0.707_107, -0.707_107);
/// SIDESTEP measured along ACROSS: lane change per cell of sidestep.
const LANE_SHIFT: f32 = SIDESTEP.0 * ACROSS.0 + SIDESTEP.1 * ACROSS.1; // about -0.95

fn dot(v: (f32, f32), x: f32, y: f32) -> f32 {
    v.0 * x + v.1 * y
}

/// Flight speed range at Speed = 100%, in cells per second. The spread is
/// what makes the flock feel loose: faster craft slowly overtake slower ones.
const MIN_SPEED: f32 = 28.0;
const MAX_SPEED: f32 = 70.0;

// ---------------------------------------------------------------------------
// Solar array folding
// ---------------------------------------------------------------------------

/// Seconds for one full fold-and-unfold at Array folding = 100%.
const FOLD_CYCLE_SECONDS: f32 = 7.0;

// How one fold cycle is divided. Lingering at each end matters: constant
// back-and-forth motion reads as a twitch, while a pause with the arrays out
// reads as a spacecraft that occasionally stows them.
const HOLD_DEPLOYED: f32 = 0.42;
const FOLDING: f32 = 0.21;
const HOLD_FOLDED: f32 = 0.16;
// The remaining 0.21 is the unfolding.

/// Which sprite frame to show at `phase` (0..1) of the fold cycle.
fn frame_at(phase: f32) -> usize {
    let last = DEPLOYED as f32;
    let frame = if phase < HOLD_DEPLOYED {
        last
    } else if phase < HOLD_DEPLOYED + FOLDING {
        last * (1.0 - (phase - HOLD_DEPLOYED) / FOLDING)
    } else if phase < HOLD_DEPLOYED + FOLDING + HOLD_FOLDED {
        0.0
    } else {
        let unfolding = 1.0 - (HOLD_DEPLOYED + FOLDING + HOLD_FOLDED);
        last * (phase - (HOLD_DEPLOYED + FOLDING + HOLD_FOLDED)) / unfolding
    };
    (frame.round() as usize).min(DEPLOYED)
}

// ---------------------------------------------------------------------------
// Getting out of the way
// ---------------------------------------------------------------------------
//
// A craft that is about to run into another one changes lane. The whole
// manoeuvre, in order:
//
//   Stow     fold the solar arrays (the thruster art only exists with the
//            arrays folded - and it is what a careful spacecraft would do)
//   Accel    fire thrusters: sideways speed ramps up from zero
//   Coast    drift sideways, thrusters off
//   Brake    fire the opposite thrusters: sideways speed ramps back to zero
//   Unstow   unfold the arrays and carry on in the new lane
//
// The craft keeps flying forward at its normal speed throughout.

/// Two craft closer than this, measured along ACROSS, are in the same lane.
/// A little under the full width of a craft with its arrays out.
const LANE_WIDTH: f32 = 96.0;
/// Two craft closer than this, measured along HEADING, are alongside.
const CRAFT_LENGTH: f32 = 110.0;
/// Extra lane separation to aim for beyond the bare minimum.
const MARGIN: f32 = 12.0;
/// React to a craft that will be reached within this many seconds.
const LOOKAHEAD_SECONDS: f32 = 5.0;
/// How often to look for conflicts. Nothing happens fast enough to need
/// checking every frame.
const CHECK_INTERVAL: f32 = 0.1;
/// After a manoeuvre, wait this long before starting another, so a craft
/// squeezed between two neighbours does not jitter back and forth.
const COOLDOWN_SECONDS: f32 = 1.5;

/// Seconds to fold the arrays from fully deployed (less if partly folded).
const STOW_SECONDS: f32 = 0.6;
const UNSTOW_SECONDS: f32 = 0.9;
/// Length of each thruster burn. Matches the four 70 ms frames per burn in
/// the source animation, and the sound effect is about as short.
const BURN_SECONDS: f32 = 0.28;
/// Top sideways speed, in cells per second.
const SIDESTEP_SPEED: f32 = 70.0;
/// The two thruster frames alternate this often, giving the plume its flicker.
const FLICKER_SECONDS: f32 = 0.07;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Stow,
    Accel,
    Coast,
    Brake,
    Unstow,
}

struct Manoeuvre {
    stage: Stage,
    /// Seconds spent in the current stage.
    time: f32,
    /// +1 to sidestep up-left, -1 to sidestep down-right.
    side: f32,
    /// Sideways speed reached at the end of Accel.
    peak: f32,
    /// How long to drift between the two burns.
    coast: f32,
    /// Sidestep distance still to travel. Other craft use this to judge
    /// where this one WILL be, so two craft do not both dodge for a conflict
    /// that one of them is already resolving.
    remaining: f32,
    /// The array frame the craft was showing when the manoeuvre began.
    stow_from: usize,
}

impl Manoeuvre {
    /// Plan a sidestep of `distance` cells to the given side.
    fn plan(side: f32, distance: f32, stow_from: usize) -> Manoeuvre {
        // Ramping up over BURN_SECONDS and back down over another covers
        // peak * BURN_SECONDS between them. If that alone is further than
        // needed, use a gentler burn; otherwise make up the rest by coasting.
        let (peak, coast) = if distance <= SIDESTEP_SPEED * BURN_SECONDS {
            (distance / BURN_SECONDS, 0.0)
        } else {
            (SIDESTEP_SPEED, (distance - SIDESTEP_SPEED * BURN_SECONDS) / SIDESTEP_SPEED)
        };
        Manoeuvre { stage: Stage::Stow, time: 0.0, side, peak, coast, remaining: distance, stow_from }
    }

    fn stage_length(&self) -> f32 {
        match self.stage {
            Stage::Stow => STOW_SECONDS * self.stow_from as f32 / DEPLOYED as f32,
            Stage::Accel | Stage::Brake => BURN_SECONDS,
            Stage::Coast => self.coast,
            Stage::Unstow => UNSTOW_SECONDS,
        }
    }

    /// Sideways speed right now, in cells per second.
    fn sideways_speed(&self) -> f32 {
        let progress = (self.time / BURN_SECONDS).clamp(0.0, 1.0);
        match self.stage {
            Stage::Accel => self.peak * progress,
            Stage::Coast => self.peak,
            Stage::Brake => self.peak * (1.0 - progress),
            Stage::Stow | Stage::Unstow => 0.0,
        }
    }

    /// The sprite frame for this moment of the manoeuvre.
    fn frame(&self) -> usize {
        let progress = (self.time / self.stage_length().max(0.001)).clamp(0.0, 1.0);
        let flicker = (self.time / FLICKER_SECONDS) as usize % 2;
        // Thrusters push the craft the way it is being accelerated: toward
        // `side` while speeding up, and the opposite way while braking.
        let pushing_up_left = (self.side > 0.0) == (self.stage == Stage::Accel);
        match self.stage {
            Stage::Stow => (self.stow_from as f32 * (1.0 - progress)).round() as usize,
            Stage::Coast => FOLDED,
            Stage::Accel | Stage::Brake => {
                (if pushing_up_left { THRUST_UP_LEFT } else { THRUST_DOWN_RIGHT }) + flicker
            }
            Stage::Unstow => (DEPLOYED as f32 * progress).round() as usize,
        }
    }
}

// ---------------------------------------------------------------------------
// The flock
// ---------------------------------------------------------------------------

/// Stars per cell of picture at Stars = 100%.
const STAR_DENSITY: f32 = 0.0009;

struct Craft {
    /// Top-left corner of the sprite, in cells. Fractional so that slow
    /// movement accumulates smoothly instead of rounding away.
    x: f32,
    y: f32,
    /// Cells per second along HEADING.
    speed: f32,
    /// Position in the fold cycle, 0..1.
    phase: f32,
    /// Fold cycles per second.
    fold_rate: f32,
    manoeuvre: Option<Manoeuvre>,
    /// Seconds until this craft may start another manoeuvre.
    cooldown: f32,
}

impl Craft {
    /// Distance travelled along the direction of flight.
    fn along(&self) -> f32 {
        dot(HEADING, self.x, self.y)
    }

    /// Which lane the craft is in - or, if it is changing lanes, the lane it
    /// is heading for.
    fn lane(&self) -> f32 {
        let pending = self.manoeuvre.as_ref().map_or(0.0, |m| m.side * m.remaining * LANE_SHIFT);
        dot(ACROSS, self.x, self.y) + pending
    }

    fn frame(&self, folding: bool) -> usize {
        match &self.manoeuvre {
            Some(m) => m.frame(),
            None if folding => frame_at(self.phase),
            None => DEPLOYED,
        }
    }
}

pub struct Flock {
    w: i32,
    h: i32,
    /// The star field, drawn once; each frame starts as a copy of it.
    background: Vec<u32>,
    /// Kept sorted slowest first. Slower craft are drawn first, so faster
    /// ones pass in front of them - a cheap, consistent sense of depth.
    craft: Vec<Craft>,
    folding: bool,
    avoiding: bool,
    /// Seconds until the next look for conflicts.
    check_in: f32,
    /// Thruster burns started since the host last asked; each wants a sound.
    burns: u32,
    rng: Rng,
}

impl Flock {
    pub fn new(w: i32, h: i32, settings: &Settings, seed: u64) -> Flock {
        let (w, h) = (w.max(1), h.max(1));
        let mut rng = Rng::new(seed);

        // Stars: mostly faint, a few bright, as in the skyline saver.
        let mut background = vec![0u32; (w * h) as usize];
        let star_count = (w * h) as f32 * STAR_DENSITY * settings.get(cfg::STARS) as f32 / 100.0;
        for _ in 0..star_count as usize {
            let r = rng.unit();
            let level = 50 + (r * r * 180.0) as u32;
            let i = (rng.range(0, h) * w + rng.range(0, w)) as usize;
            background[i] = (level << 16) | (level << 8) | level;
        }

        let pace = settings.get(cfg::SPEED) as f32 / 100.0;
        let fold_pace = settings.get(cfg::FOLDING) as f32 / 100.0;
        let mut flock = Flock {
            w,
            h,
            background,
            craft: Vec::new(),
            folding: fold_pace > 0.0,
            avoiding: settings.get(cfg::AVOID) != 0,
            check_in: 0.0,
            burns: 0,
            rng,
        };

        for _ in 0..settings.get(cfg::COUNT) {
            let speed = flock.rng.between(MIN_SPEED, MAX_SPEED) * pace;
            let mut craft = Craft {
                x: 0.0,
                y: 0.0,
                speed,
                // A random starting phase, so the flock never folds in unison.
                phase: flock.rng.unit(),
                fold_rate: fold_pace * flock.rng.between(0.7, 1.3) / FOLD_CYCLE_SECONDS,
                manoeuvre: None,
                cooldown: 0.0,
            };
            // Start scattered over the whole picture, already in flight,
            // rather than all queueing up off-screen.
            flock.place(&mut craft, true);
            flock.craft.push(craft);
        }
        flock.craft.sort_by(|a, b| a.speed.total_cmp(&b.speed));
        flock
    }

    /// Put a craft somewhere new, preferring a spot clear of the others.
    ///
    /// `anywhere` scatters it across the visible picture (used at start-up).
    /// Otherwise it goes just outside the top or right edge, where craft
    /// flying down-left enter from.
    fn place(&mut self, craft: &mut Craft, anywhere: bool) {
        let size = SIZE as f32;
        let (w, h) = (self.w as f32, self.h as f32);
        craft.manoeuvre = None;
        craft.cooldown = 0.0;
        // Try a few random spots and keep the first that is not on top of
        // another craft. If the picture is too crowded for that, the last
        // attempt stands: an overlap is better than an endless search.
        for _ in 0..12 {
            if anywhere {
                craft.x = self.rng.between(-size * 0.5, w - size * 0.5);
                craft.y = self.rng.between(-size * 0.5, h - size * 0.5);
            } else {
                // Walk a random distance along the top edge and then down
                // the right edge - the L-shaped line every entrant crosses.
                let along = self.rng.between(0.0, w + h);
                if along < w {
                    craft.x = along;
                    craft.y = -size;
                } else {
                    craft.x = w;
                    craft.y = along - w - size;
                }
            }
            let clear = self.craft.iter().all(|other| {
                (other.x - craft.x).abs() > size * 0.8 || (other.y - craft.y).abs() > size * 0.8
            });
            if clear {
                return;
            }
        }
    }

    /// Has this craft flown completely out of the picture?
    fn gone(&self, craft: &Craft) -> bool {
        craft.x < -(SIZE as f32) || craft.y > self.h as f32
    }

    /// Look at every pair of craft and start a lane change wherever one is
    /// about to run into another.
    fn avoid_collisions(&mut self) {
        for a in 0..self.craft.len() {
            for b in a + 1..self.craft.len() {
                // The list is sorted slowest first, so `b` is the faster of
                // the pair: the one doing the catching up.
                let (slow, fast) = (&self.craft[a], &self.craft[b]);

                let lane_gap = fast.lane() - slow.lane();
                if lane_gap.abs() >= LANE_WIDTH {
                    continue; // different lanes: they will pass cleanly
                }

                // How far ahead of the fast craft the slow one is. Negative
                // means the fast one has already drawn level or gone past.
                let ahead = slow.along() - fast.along();
                let closing = fast.speed - slow.speed;
                let alongside = ahead.abs() < CRAFT_LENGTH;
                let will_reach = ahead >= CRAFT_LENGTH
                    && closing > 0.0
                    && (ahead - CRAFT_LENGTH) / closing < LOOKAHEAD_SECONDS;
                if !(alongside || will_reach) {
                    continue;
                }

                // The overtaker moves if it is free to; failing that, the
                // one being overtaken does. If both are busy, their current
                // manoeuvres get a chance to sort it out first.
                let free = |c: &Craft| c.manoeuvre.is_none() && c.cooldown <= 0.0;
                let (mover, sign) = if free(fast) {
                    (b, 1.0)
                } else if free(slow) {
                    (a, -1.0)
                } else {
                    continue;
                };

                // Move AWAY from the other craft: widen the lane gap in the
                // direction it already leans. Dead level? Toss a coin.
                let gap = lane_gap * sign; // mover's lane minus the other's
                let widen = if gap != 0.0 {
                    gap.signum()
                } else if self.rng.unit() < 0.5 {
                    1.0
                } else {
                    -1.0
                };
                // A sidestep to `side` shifts the lane by side * LANE_SHIFT
                // per cell, so pick the side whose shift has the right sign.
                let side = widen * LANE_SHIFT.signum();
                let distance = (LANE_WIDTH + MARGIN - gap.abs()) / LANE_SHIFT.abs();

                let stow_from = self.craft[mover].frame(self.folding).min(DEPLOYED);
                self.craft[mover].manoeuvre = Some(Manoeuvre::plan(side, distance, stow_from));
            }
        }
    }

    /// Advance one craft's manoeuvre, if it has one, by `dt` seconds.
    fn step_manoeuvre(&mut self, index: usize, dt: f32) {
        let craft = &mut self.craft[index];
        let Some(m) = &mut craft.manoeuvre else {
            craft.cooldown = (craft.cooldown - dt).max(0.0);
            return;
        };

        // Sideways movement for this step.
        let moved = (m.sideways_speed() * dt).min(m.remaining);
        craft.x += SIDESTEP.0 * m.side * moved;
        craft.y += SIDESTEP.1 * m.side * moved;
        m.remaining -= moved;

        m.time += dt;
        // `while`, not `if`: a stage can have zero length (no coast on a
        // short sidestep, no stow if the arrays were already folded).
        while m.time >= m.stage_length() {
            m.time -= m.stage_length();
            m.stage = match m.stage {
                Stage::Stow => Stage::Accel,
                Stage::Accel => Stage::Coast,
                Stage::Coast => Stage::Brake,
                Stage::Brake => Stage::Unstow,
                Stage::Unstow => {
                    // Done. Resume the fold cycle from "just deployed", so
                    // the arrays do not immediately fold again.
                    craft.manoeuvre = None;
                    craft.phase = 0.0;
                    craft.cooldown = COOLDOWN_SECONDS;
                    return;
                }
            };
            if matches!(m.stage, Stage::Accel | Stage::Brake) {
                self.burns += 1;
            }
        }
    }
}

impl Saver for Flock {
    fn width(&self) -> i32 {
        self.w
    }

    fn height(&self) -> i32 {
        self.h
    }

    fn step(&mut self, dt: f32) {
        if self.avoiding {
            self.check_in -= dt;
            if self.check_in <= 0.0 {
                self.check_in = CHECK_INTERVAL;
                self.avoid_collisions();
            }
        }

        for index in 0..self.craft.len() {
            let craft = &mut self.craft[index];
            craft.x += HEADING.0 * craft.speed * dt;
            craft.y += HEADING.1 * craft.speed * dt;
            // The fold cycle pauses during a manoeuvre, which takes over the
            // arrays, and picks up again afterwards.
            if craft.manoeuvre.is_none() {
                craft.phase = (craft.phase + craft.fold_rate * dt).fract();
            }
            self.step_manoeuvre(index, dt);

            if self.gone(&self.craft[index]) {
                // Take the craft out of the list while re-placing it, so the
                // "is this spot clear?" test does not compare it to itself.
                // Its speed is unchanged, so putting it back at the same
                // index keeps the list sorted.
                let mut craft = self.craft.remove(index);
                self.place(&mut craft, false);
                self.craft.insert(index, craft);
            }
        }
    }

    fn render(&self, out: &mut [u32]) {
        out.copy_from_slice(&self.background);
        let sprites = sprites();

        for craft in &self.craft {
            let frame = craft.frame(self.folding);
            let pixels = &sprites[frame * FRAME_PIXELS..(frame + 1) * FRAME_PIXELS];
            let (left, top) = (craft.x.floor() as i32, craft.y.floor() as i32);

            // Clip the sprite's rows and columns to the picture once, up
            // front, so the inner loop needs no bounds tests of its own.
            let first_row = (-top).max(0);
            let last_row = (self.h - top).min(SIZE);
            let first_col = (-left).max(0);
            let last_col = (self.w - left).min(SIZE);

            for row in first_row..last_row {
                let source = (row * SIZE) as usize;
                let dest = ((top + row) * self.w + left) as isize;
                for col in first_col..last_col {
                    let pixel = pixels[source + col as usize];
                    // The top byte is alpha: 0xFF where the craft is, 0
                    // where it is not. Clear pixels leave the stars showing.
                    if pixel >> 24 != 0 {
                        out[(dest + col as isize) as usize] = pixel & 0x00FF_FFFF;
                    }
                }
            }
        }
    }

    fn sound_effects(&mut self) -> u32 {
        std::mem::take(&mut self.burns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Settings {
        Settings::defaults(&DEFS, REGISTRY_KEY)
    }

    fn with(index: usize, value: u32) -> Settings {
        let mut settings = defaults();
        settings.set(index, value);
        settings
    }

    /// A flock of two on a collision course: a slow craft, and a fast one
    /// directly behind it in the same lane.
    fn overtaking_pair(settings: &Settings) -> Flock {
        let mut flock = Flock::new(2000, 1200, &with_count(settings, 2), 7);
        flock.craft[0].speed = 30.0;
        flock.craft[1].speed = 70.0;
        // Fast craft at the top right; slow craft 300 cells further along
        // the heading, same lane.
        flock.craft[1].x = 1500.0;
        flock.craft[1].y = 100.0;
        flock.craft[0].x = 1500.0 + HEADING.0 * 300.0;
        flock.craft[0].y = 100.0 + HEADING.1 * 300.0;
        for c in &mut flock.craft {
            c.manoeuvre = None;
            c.cooldown = 0.0;
        }
        flock
    }

    fn with_count(settings: &Settings, count: u32) -> Settings {
        let mut s = settings.clone();
        s.set(cfg::COUNT, count);
        s
    }

    /// Closest the pair ever gets, as (lane gap, distance along heading) at
    /// the moment they are most nearly level.
    fn lane_gap_when_level(flock: &mut Flock) -> f32 {
        let mut gap_when_level = f32::INFINITY;
        let mut smallest_ahead = f32::INFINITY;
        for _ in 0..(25 * 25) {
            flock.step(0.04);
            let (slow, fast) = (&flock.craft[0], &flock.craft[1]);
            let ahead = (slow.along() - fast.along()).abs();
            if ahead < smallest_ahead {
                smallest_ahead = ahead;
                gap_when_level =
                    (dot(ACROSS, fast.x, fast.y) - dot(ACROSS, slow.x, slow.y)).abs();
            }
        }
        assert!(smallest_ahead < 20.0, "the fast craft never drew level ({smallest_ahead})");
        gap_when_level
    }

    #[test]
    fn sprite_data_is_complete_and_every_frame_has_a_spacecraft_in_it() {
        let sprites = sprites();
        assert_eq!(sprites.len(), FRAMES * FRAME_PIXELS);
        for frame in 0..FRAMES {
            let opaque = sprites[frame * FRAME_PIXELS..(frame + 1) * FRAME_PIXELS]
                .iter()
                .filter(|&&p| p >> 24 != 0)
                .count();
            assert!(opaque > 500, "frame {frame} looks empty ({opaque} pixels)");
        }
    }

    #[test]
    fn deployed_arrays_cover_more_than_folded_ones() {
        let area = |frame: usize| {
            sprites()[frame * FRAME_PIXELS..(frame + 1) * FRAME_PIXELS]
                .iter()
                .filter(|&&p| p >> 24 != 0)
                .count()
        };
        assert!(area(DEPLOYED) > area(FOLDED), "frame order looks reversed");
    }

    #[test]
    fn thruster_frames_are_the_folded_craft_plus_a_plume() {
        let frame = |n: usize| &sprites()[n * FRAME_PIXELS..(n + 1) * FRAME_PIXELS];
        for n in [THRUST_UP_LEFT, THRUST_UP_LEFT + 1, THRUST_DOWN_RIGHT, THRUST_DOWN_RIGHT + 1] {
            let changed = frame(n).iter().zip(frame(FOLDED)).filter(|(a, b)| a != b).count();
            assert!(changed > 20 && changed < 200, "frame {n}: {changed} pixels differ");
        }
        // The two directions must be different pictures.
        assert_ne!(frame(THRUST_UP_LEFT), frame(THRUST_DOWN_RIGHT));
    }

    #[test]
    fn fold_cycle_visits_both_ends_and_stays_in_range() {
        let mut seen = [false; DEPLOYED + 1];
        for step in 0..1000 {
            seen[frame_at(step as f32 / 1000.0)] = true;
        }
        assert!(seen.iter().all(|&s| s), "some frames are never shown: {seen:?}");
        assert_eq!(frame_at(0.0), DEPLOYED);
    }

    #[test]
    fn the_count_setting_sets_the_number_of_spacecraft() {
        assert_eq!(Flock::new(900, 500, &with(cfg::COUNT, 23), 1).craft.len(), 23);
    }

    #[test]
    fn a_planned_sidestep_covers_exactly_the_distance_asked_for() {
        for distance in [5.0_f32, 19.0, 60.0, 114.0] {
            let mut flock = Flock::new(2000, 1200, &with(cfg::COUNT, 1), 3);
            let (x0, y0) = (flock.craft[0].x, flock.craft[0].y);
            flock.craft[0].speed = 0.0; // isolate the sideways motion
            flock.craft[0].manoeuvre = Some(Manoeuvre::plan(1.0, distance, DEPLOYED));
            for _ in 0..2000 {
                flock.step_manoeuvre(0, 0.01);
            }
            let c = &flock.craft[0];
            assert!(c.manoeuvre.is_none(), "manoeuvre never finished");
            let moved = ((c.x - x0).powi(2) + (c.y - y0).powi(2)).sqrt();
            assert!((moved - distance).abs() < 1.5, "asked {distance}, moved {moved}");
            assert!(c.x < x0 && c.y < y0, "side +1 should move up-left");
        }
    }

    #[test]
    fn an_overtaking_craft_changes_lane_instead_of_flying_through() {
        let gap = lane_gap_when_level(&mut overtaking_pair(&defaults()));
        assert!(gap >= LANE_WIDTH - 2.0, "passed only {gap} cells apart");
    }

    #[test]
    fn with_avoidance_off_it_flies_straight_through() {
        let mut flock = overtaking_pair(&with(cfg::AVOID, 0));
        let gap = lane_gap_when_level(&mut flock);
        assert!(gap < 1.0, "lane changed by {gap} with avoidance off");
        assert_eq!(flock.sound_effects(), 0);
    }

    #[test]
    fn each_lane_change_reports_two_thruster_burns_exactly_once() {
        let mut flock = overtaking_pair(&defaults());
        lane_gap_when_level(&mut flock);
        assert_eq!(flock.sound_effects(), 2, "one burn to start moving, one to stop");
        assert_eq!(flock.sound_effects(), 0, "asking again must not repeat them");
    }

    #[test]
    fn avoidance_greatly_reduces_overlaps_in_a_busy_sky() {
        // Count how often any two craft are on top of each other over ten
        // simulated minutes, with avoidance on and off.
        let overlaps = |avoid: u32| {
            let mut settings = with(cfg::AVOID, avoid);
            settings.set(cfg::COUNT, 12);
            let mut flock = Flock::new(1920, 1080, &settings, 11);
            let mut count = 0;
            for step in 0..15_000 {
                flock.step(0.04);
                if step % 5 != 0 {
                    continue;
                }
                for a in 0..flock.craft.len() {
                    for b in a + 1..flock.craft.len() {
                        let (p, q) = (&flock.craft[a], &flock.craft[b]);
                        let lane = (dot(ACROSS, p.x, p.y) - dot(ACROSS, q.x, q.y)).abs();
                        let ahead = (p.along() - q.along()).abs();
                        if lane < 55.0 && ahead < 55.0 {
                            count += 1;
                        }
                    }
                }
            }
            count
        };
        let (on, off) = (overlaps(1), overlaps(0));
        assert!(off > 50, "test is too sparse to mean anything (off = {off})");
        assert!(on * 4 < off, "avoidance on: {on} overlaps, off: {off}");
    }

    #[test]
    fn spacecraft_keep_coming_back_and_are_usually_on_screen() {
        let mut flock = Flock::new(900, 500, &defaults(), 42);
        let mut frame = vec![0u32; 900 * 500];
        let mut visible_total = 0;
        // Ten simulated minutes: long enough for every craft to cross and
        // re-enter many times.
        for step in 0..15_000 {
            flock.step(0.04);
            for c in &flock.craft {
                // Generous bounds: a lane change can carry a craft a little
                // way outside the picture before it flies back in.
                assert!(c.x >= -400.0 && c.x <= 1300.0, "x escaped: {}", c.x);
                assert!(c.y >= -500.0 && c.y <= 520.0, "y escaped: {}", c.y);
            }
            if step % 250 == 0 {
                flock.render(&mut frame);
                visible_total += flock
                    .craft
                    .iter()
                    .filter(|c| c.x > -100.0 && c.x < 880.0 && c.y > -100.0 && c.y < 480.0)
                    .count();
            }
        }
        // 60 samples of 10 craft: on average well over half should be in view.
        assert!(visible_total > 60 * 5, "too few craft in view: {visible_total}");
    }

    #[test]
    fn rendering_survives_tiny_and_odd_sizes() {
        for (w, h) in [(1, 1), (50, 37), (127, 129), (2000, 60)] {
            let mut flock = Flock::new(w, h, &defaults(), 9);
            let mut frame = vec![0u32; (flock.width() * flock.height()) as usize];
            for _ in 0..500 {
                flock.step(0.04);
                flock.render(&mut frame);
            }
        }
    }

    #[test]
    fn folding_off_keeps_the_arrays_deployed() {
        let flock = Flock::new(900, 500, &with(cfg::FOLDING, 0), 3);
        assert!(!flock.folding);
    }
}
