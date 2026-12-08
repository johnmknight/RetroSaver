//! Storm - rain falling through the dark, with lightning.
//!
//! A modern take on the classic rain-and-lightning screensaver. The original
//! idea is kept whole: nothing on screen but rain, in layers of depth, and
//! the occasional flash. What is new is everything that makes it feel like
//! weather rather than a loop:
//!
//!   - every drop is its own particle, at its own depth, instead of a few
//!     repeating sheets of rain;
//!   - the wind gusts, so the slant of the rain keeps changing;
//!   - lightning lights the clouds from inside, and sometimes forks down the
//!     screen in a bolt that is generated fresh each time;
//!   - the storm builds and eases over several minutes;
//!   - with sound on, it plays a recording of a real thunderstorm and the
//!     lightning on screen is timed to the thunder in it (see IN STEP WITH
//!     THE SOUND below);
//!   - flashes are held to a brightness and rate that is comfortable to
//!     have in the corner of your eye (see GENTLE FLASHES below).
//!
//! HOW A FRAME IS BUILT
//! --------------------
//! Light only ever adds: the frame starts as a near-black sky and each layer
//! brightens it.
//!
//!   1. the sky                 a very dark gradient, copied from a cache
//!   2. lightning in the cloud  a glow shaped by a cloud texture
//!   3. the bolt, if any        a bright jagged line with a soft halo
//!   4. the rain                streaks, brighter while lightning is flashing
//!   5. splashes                where the nearest drops hit the bottom edge
//!
//! The clouds are never drawn on their own. They are a hidden texture that
//! only shows where lightning illuminates it - which is how a real night
//! storm looks: you learn the shape of the sky one flash at a time.
//!
//! GENTLE FLASHES
//! --------------
//! Full-screen white strobing is the one part of the original not worth
//! keeping; it is unpleasant for anyone and a genuine hazard for people with
//! photosensitive epilepsy. With "Gentle flashes" on (the default) each
//! flash has at most two pulses at least a fifth of a second apart, peaks at
//! under half brightness, and flashes are at least a second apart. That
//! keeps well inside the usual guideline of no more than three flashes in
//! any second.
//!
//! IN STEP WITH THE SOUND
//! ----------------------
//! The soundtrack is one long field recording, not a rain loop with thunder
//! effects layered on. scripts/make-storm-cues.py listens to it ahead of
//! time and writes assets/storm/cues.txt: when each roll of thunder starts,
//! how strong it is, and how heavy the rain sounds from moment to moment.
//! That file is compiled in.
//!
//! While the recording plays, the host tells the saver every frame how far
//! through it playback has got. The saver then:
//!
//!   - starts each flash a little BEFORE its thunder, as in life, where
//!     light arrives first. A loud roll means a close strike, so the gap is
//!     short and a bolt is likely; a faint one gets a longer gap and usually
//!     just a glow in the cloud;
//!   - makes the rain on screen as heavy as the rain sounds.
//!
//! With sound off there is no recording to follow, and lightning and the
//! storm's rise and fall are random instead.
//!
//! UNITS
//! -----
//! As in every saver, the picture is measured in cells and the host enlarges
//! each cell to a block of screen pixels. Speeds and sizes here are mostly
//! fractions of the picture's height, so the storm looks the same on any
//! monitor.

use crate::host::auto_pixel;
use crate::rng::Rng;
use crate::settings::{Def, Kind, Settings};
use crate::sound::Sound;
use crate::{Saver, Spec};

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

mod cfg {
    pub const RAIN: usize = 0;
    pub const WIND: usize = 1;
    pub const LIGHTNING: usize = 2;
    pub const ARC: usize = 3;
    pub const GENTLE: usize = 4;
    pub const PIXEL: usize = 5;
    pub const SOUND: usize = 6;
    pub const VOLUME: usize = 7;
}

static DEFS: [Def; 8] = [
    Def { key: "Rain", label: "Rain", kind: Kind::Slider,
          min: 10, max: 300, default: 100, unit: "%", zero_means: None },
    Def { key: "Wind", label: "Wind", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("Calm") },
    Def { key: "Lightning", label: "Lightning", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("None") },
    Def { key: "StormArc", label: "Storm builds and eases", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "GentleFlashes", label: "Gentle flashes", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "PixelSize", label: "Pixel size", kind: Kind::Slider,
          min: 0, max: 6, default: 0, unit: " px", zero_means: Some("Auto") },
    // On by default. It was off at first, on the theory that a screensaver
    // should not start making noise unasked - but the lightning is timed to
    // this recording, so with it off Storm is missing half of what it is,
    // and a silent storm just looked like a broken one.
    Def { key: "Sound", label: "Storm sound", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "Volume", label: "Volume", kind: Kind::Slider,
          min: 0, max: 100, default: 40, unit: "%", zero_means: Some("Mute") },
];

const REGISTRY_KEY: &str = "Software\\RetroSaver\\Storm";

/// With "Pixel size" on Auto, aim for about this many cells along the
/// screen's shorter side: 2 screen pixels per cell at 1080p and 1440p, 4 at
/// 4K. Finer than the skyline, because thin rain streaks suit it.
const AUTO_SHORT_SIDE_CELLS: f32 = 600.0;

fn pixel_size(settings: &Settings, short_side: i32) -> i32 {
    match settings.get(cfg::PIXEL) as i32 {
        0 => auto_pixel(short_side, AUTO_SHORT_SIDE_CELLS),
        chosen => chosen,
    }
}

fn create(w: i32, h: i32, settings: &Settings, seed: u64) -> Box<dyn Saver> {
    Box::new(Storm::new(w, h, settings, seed))
}

/// What the host needs to know to run this screensaver.
pub static SPEC: Spec = Spec {
    title: "RetroSaver Storm",
    registry_key: REGISTRY_KEY,
    defs: &DEFS,
    help: Some("Storm.help"),
    credit: None,
    create,
    pixel_size,
    // A 17-minute recording of a real thunderstorm, shipped beside the
    // .scr. The lightning follows it; see IN STEP WITH THE SOUND.
    sound: Some(Sound {
        file: "storm.mp3",
        enabled: |settings| settings.get(cfg::SOUND) != 0,
        volume: |settings| settings.get(cfg::VOLUME),
    }),
    effect: None,
};

// ---------------------------------------------------------------------------
// The recording's cue sheet
// ---------------------------------------------------------------------------

/// One roll of thunder in the recording.
struct Thunder {
    /// Seconds from the start of the recording.
    start: f32,
    /// 0..1, relative to the loudest roll in the recording.
    strength: f32,
    /// Seconds.
    length: f32,
}

struct Cues {
    /// In order of start time.
    thunder: Vec<Thunder>,
    /// How heavy the rain sounds, 0..1, one value per RAIN_STEP seconds.
    rain: Vec<f32>,
}

/// Seconds of recording covered by each rain value. Must match RAIN_STEP in
/// scripts/make-storm-cues.py.
const RAIN_STEP: f32 = 2.0;

/// Written by scripts/make-storm-cues.py; the format is described there.
static CUE_TEXT: &str = include_str!("../../assets/storm/cues.txt");

/// The cue sheet, parsed once on first use.
fn cues() -> &'static Cues {
    static PARSED: std::sync::OnceLock<Cues> = std::sync::OnceLock::new();
    PARSED.get_or_init(|| {
        let mut cues = Cues { thunder: Vec::new(), rain: Vec::new() };
        for line in CUE_TEXT.lines() {
            // Every value on the line after the leading letter. Anything
            // that is not a number is skipped rather than trusted.
            let mut numbers = line.split_whitespace().skip(1).filter_map(|n| n.parse::<f32>().ok());
            match line.chars().next() {
                Some('T') => {
                    if let (Some(start), Some(strength), Some(length)) =
                        (numbers.next(), numbers.next(), numbers.next())
                    {
                        cues.thunder.push(Thunder { start, strength: strength.clamp(0.0, 1.0), length });
                    }
                }
                Some('R') => cues.rain.extend(numbers.map(|v| v.clamp(0.0, 1.0))),
                _ => {} // comments and blank lines
            }
        }
        cues.thunder.sort_by(|a, b| a.start.total_cmp(&b.start));
        cues
    })
}

/// How long before a roll of thunder its flash should start: light travels
/// faster than sound. The strongest thunder is the closest strike, so the
/// gap is shortest.
fn light_lead(strength: f32) -> f32 {
    lerp(1.6, 0.15, strength)
}

// ---------------------------------------------------------------------------
// Tunables
// ---------------------------------------------------------------------------

/// Drops per cell of picture at Rain = 100% and full storm strength.
const RAIN_DENSITY: f32 = 0.0032;
/// Fall speed of the farthest and nearest drops, in picture-heights per
/// second. The spread is what gives the rain depth: near drops flash past,
/// far ones seem to hang.
const FAR_SPEED: f32 = 0.55;
const NEAR_SPEED: f32 = 1.9;
/// A streak is how far a drop moves in this many seconds - in effect the
/// shutter time of the imaginary camera.
const STREAK_SECONDS: f32 = 0.028;
/// Streak brightness (0..255) for the farthest and nearest drops.
const FAR_BRIGHTNESS: f32 = 26.0;
const NEAR_BRIGHTNESS: f32 = 150.0;
/// How much lightning brightens the rain: at a full-strength flash the rain
/// is this many times brighter than in the dark.
const RAIN_FLASH_GAIN: f32 = 2.2;

/// Rain slant is horizontal cells per vertical cell. At Wind = 100% it
/// wanders between about 0.05 and 0.40 (from nearly straight down to about
/// 22 degrees).
const WIND_STEADY: f32 = 0.22;
const WIND_GUST: f32 = 0.17;
/// The steepest slant any setting can produce; used to decide how far
/// outside the picture drops must start so the edges never run dry.
const MAX_SLANT: f32 = 3.0 * (WIND_STEADY + WIND_GUST);

/// Mean seconds between lightning events at Lightning = 100% and full storm.
const LIGHTNING_INTERVAL: f32 = 6.0;
/// Share of lightning events that include a visible bolt; the rest are
/// glows inside the cloud.
const BOLT_CHANCE: f32 = 0.35;
/// How hard a full-strength flash drives the cloud glow. Above 1 the
/// thickest cloud near the centre burns out to white, as a real one does.
const GLOW_GAIN: f32 = 1.7;
/// Clouds occupy the top of the picture, fading out by this fraction of its
/// height.
const CLOUD_DEPTH: f32 = 0.6;

/// Storm strength swings between this and 1.0 when the arc is on.
const ARC_LOW: f32 = 0.22;
/// Seconds for one build-and-ease.
const ARC_PERIOD: f32 = 300.0;

// Flash limits, normal and gentle. See GENTLE FLASHES in the module docs.
struct FlashLimits {
    max_pulses: i32,
    /// Seconds between pulses within one flash, (shortest, longest).
    pulse_gap: (f32, f32),
    /// Brightness of the strongest pulse, 0..1.
    peak: f32,
    /// Shortest time between the end of one flash and the start of the next.
    min_interval: f32,
}

const NORMAL: FlashLimits =
    FlashLimits { max_pulses: 4, pulse_gap: (0.06, 0.15), peak: 1.0, min_interval: 0.3 };
const GENTLE: FlashLimits =
    FlashLimits { max_pulses: 2, pulse_gap: (0.2, 0.32), peak: 0.45, min_interval: 1.0 };

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Add light to a pixel, each colour channel stopping at full brightness.
/// Adding (rather than overwriting) is what lets rain cross a glowing cloud
/// and a bolt cross the rain without any layer blotting out another.
fn add_light(pixel: &mut u32, r: f32, g: f32, b: f32) {
    let channel = |shift: u32, extra: f32| {
        let current = (*pixel >> shift) & 0xFF;
        (current + extra.max(0.0) as u32).min(255) << shift
    };
    *pixel = channel(16, r) | channel(8, g) | channel(0, b);
}

// ---------------------------------------------------------------------------
// Clouds
// ---------------------------------------------------------------------------

/// Build the hidden cloud texture: one byte per cell for the top
/// `rows` rows of the picture, 0 = clear sky, 255 = thickest cloud.
///
/// The method is "fractal value noise": random values on a coarse grid,
/// smoothly blended, then the same again on finer and finer grids at lower
/// and lower strength. The coarse layer gives big cloud masses, the fine
/// layers give them ragged edges. It wraps around horizontally so the
/// texture can be scrolled sideways for ever without a seam.
fn make_clouds(w: i32, rows: i32, rng: &mut Rng) -> Vec<u8> {
    let (w, rows) = (w.max(1) as usize, rows.max(1) as usize);
    let mut total = vec![0.0f32; w * rows];
    let mut strength = 1.0;
    let mut strength_sum = 0.0;

    // Grid spacing in cells for each layer, coarsest first.
    for spacing in [rows as f32 * 0.9, rows as f32 * 0.42, rows as f32 * 0.2, rows as f32 * 0.09] {
        let spacing = spacing.max(2.0);
        // A whole number of grid columns across the width, so it wraps.
        let cols = ((w as f32 / spacing).round() as usize).max(1);
        let grid_rows = (rows as f32 / spacing).ceil() as usize + 2;
        let grid: Vec<f32> = (0..cols * grid_rows).map(|_| rng.unit()).collect();
        let at = |gx: usize, gy: usize| grid[gy * cols + gx % cols];

        for y in 0..rows {
            let fy = y as f32 / spacing;
            let (gy, ty) = (fy as usize, fy.fract());
            // Smoothstep: ease in and out between grid points, which hides
            // the grid. Plain linear blending leaves visible creases.
            let ty = ty * ty * (3.0 - 2.0 * ty);
            for x in 0..w {
                let fx = x as f32 * cols as f32 / w as f32;
                let (gx, tx) = (fx as usize, fx.fract());
                let tx = tx * tx * (3.0 - 2.0 * tx);
                let top = lerp(at(gx, gy), at(gx + 1, gy), tx);
                let bottom = lerp(at(gx, gy + 1), at(gx + 1, gy + 1), tx);
                total[y * w + x] += lerp(top, bottom, ty) * strength;
            }
        }
        strength_sum += strength;
        strength *= 0.5;
    }

    total
        .iter()
        .enumerate()
        .map(|(i, &sum)| {
            let value = sum / strength_sum; // back to 0..1
            // Push the contrast: thin cloud to nothing, thick cloud to solid,
            // so flashes show distinct cloud shapes rather than an even fog.
            let shaped = ((value - 0.36) / 0.4).clamp(0.0, 1.0);
            // Fade out toward the bottom of the cloud band.
            let depth = (i / w) as f32 / rows as f32;
            let fade = (1.0 - depth).clamp(0.0, 1.0).powf(0.8);
            (shaped.powf(1.3) * fade * 255.0) as u8
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Lightning
// ---------------------------------------------------------------------------

/// One straight piece of a bolt.
struct Segment {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    /// 1.0 for the main channel, less for branches.
    strength: f32,
}

/// One burst of light within a flash: it appears at full strength at `start`
/// and dies away with the given time constant.
struct Pulse {
    start: f32,
    peak: f32,
    decay: f32,
}

/// One lightning event: a glow in the cloud, and sometimes a bolt.
struct Flash {
    /// Centre of the glow, in cells.
    cx: f32,
    cy: f32,
    radius: f32,
    pulses: Vec<Pulse>,
    bolt: Vec<Segment>,
    age: f32,
    /// Sideways offset into the cloud texture, so each flash reveals a
    /// different piece of sky.
    cloud_shift: usize,
}

impl Flash {
    /// Brightness right now, 0..1 (briefly more where pulses overlap).
    fn intensity(&self) -> f32 {
        self.pulses
            .iter()
            .filter(|p| self.age >= p.start)
            .map(|p| p.peak * (-(self.age - p.start) / p.decay).exp())
            .sum()
    }

    fn finished(&self) -> bool {
        // Over once the last pulse has faded to under 1% of its peak.
        self.pulses.iter().all(|p| self.age > p.start + p.decay * 4.6)
    }
}

/// Grow a bolt downward from (x, y) until it reaches `y_end`, adding its
/// segments to `out`.
///
/// It is a random walk: each step goes a little way down and a random way
/// sideways, which is what produces the jagged line. Now and then a branch
/// splits off at an angle and is grown by this same function, shorter and
/// dimmer - branches of branches give the forked, root-like look.
fn grow_bolt(
    rng: &mut Rng,
    mut x: f32,
    mut y: f32,
    y_end: f32,
    lean: f32,
    strength: f32,
    depth: u32,
    step: f32,
    out: &mut Vec<Segment>,
) {
    // A cap as a backstop: at the smallest step this is far more than any
    // bolt needs, and guarantees the loop ends whatever the inputs.
    for _ in 0..600 {
        if y >= y_end {
            break;
        }
        let dy = rng.between(0.6, 1.6) * step;
        let dx = (rng.between(-1.1, 1.1) + lean) * dy;
        let (nx, ny) = (x + dx, (y + dy).min(y_end));
        out.push(Segment { x0: x, y0: y, x1: nx, y1: ny, strength });

        if depth < 2 && rng.unit() < 0.09 {
            let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let reach = (y_end - ny) * rng.between(0.15, 0.45);
            let branch_lean = lean + side * rng.between(0.5, 1.3);
            grow_bolt(
                rng,
                nx,
                ny,
                ny + reach,
                branch_lean,
                strength * 0.5,
                depth + 1,
                step,
                out,
            );
        }
        x = nx;
        y = ny;
    }
}

// ---------------------------------------------------------------------------
// The storm
// ---------------------------------------------------------------------------

struct Drop {
    x: f32,
    y: f32,
    /// Depth, 0 = farthest, 1 = nearest.
    z: f32,
}

struct Splash {
    x: f32,
    age: f32,
}

const SPLASH_SECONDS: f32 = 0.18;

pub struct Storm {
    w: i32,
    h: i32,
    /// The dark sky gradient; each frame starts as a copy.
    sky: Vec<u32>,
    clouds: Vec<u8>,
    cloud_rows: i32,
    /// Every drop the storm could need at its heaviest. When the storm is
    /// lighter only the first part of the list is active.
    drops: Vec<Drop>,
    splashes: Vec<Splash>,
    flash: Option<Flash>,
    /// Seconds until the next lightning event may start.
    lightning_in: f32,
    limits: &'static FlashLimits,
    /// +1 or -1: which way the wind blows, fixed for the life of the scene.
    wind_side: f32,
    /// Random offsets so no two storms gust or build in step.
    wind_phase: (f32, f32),
    arc_phase: f32,
    age: f32,
    wind_amount: f32,
    lightning_amount: f32,
    arc_on: bool,
    /// Where the soundtrack has got to, in seconds; `None` when it is not
    /// playing and the storm runs on its own.
    track: Option<f32>,
    /// Index of the next roll of thunder not yet given its flash.
    next_thunder: usize,
    rng: Rng,
}

impl Storm {
    pub fn new(w: i32, h: i32, settings: &Settings, seed: u64) -> Storm {
        let (w, h) = (w.max(1), h.max(1));
        let mut rng = Rng::new(seed);

        // Sky: a touch of deep blue at the top fading to black. Barely
        // visible, but pure black behind rain looks flat by comparison.
        let mut sky = vec![0u32; (w * h) as usize];
        for y in 0..h {
            let t = 1.0 - y as f32 / h as f32;
            let (r, g, b) = ((3.0 * t) as u32, (5.0 * t) as u32, (11.0 * t) as u32);
            sky[(y * w) as usize..((y + 1) * w) as usize].fill((r << 16) | (g << 8) | b);
        }

        let cloud_rows = ((h as f32 * CLOUD_DEPTH) as i32).max(1);
        let clouds = make_clouds(w, cloud_rows, &mut rng);

        let rain_amount = settings.get(cfg::RAIN) as f32 / 100.0;
        let count = ((w * h) as f32 * RAIN_DENSITY * rain_amount) as usize;
        let mut storm = Storm {
            w,
            h,
            sky,
            clouds,
            cloud_rows,
            drops: Vec::with_capacity(count),
            splashes: Vec::new(),
            flash: None,
            lightning_in: 0.0,
            limits: if settings.get(cfg::GENTLE) != 0 { &GENTLE } else { &NORMAL },
            wind_side: if rng.unit() < 0.5 { -1.0 } else { 1.0 },
            wind_phase: (rng.between(0.0, 6.28), rng.between(0.0, 6.28)),
            arc_phase: rng.between(0.0, 6.28),
            age: 0.0,
            wind_amount: settings.get(cfg::WIND) as f32 / 100.0,
            lightning_amount: settings.get(cfg::LIGHTNING) as f32 / 100.0,
            arc_on: settings.get(cfg::ARC) != 0,
            track: None,
            next_thunder: 0,
            rng,
        };

        // Start with the rain already falling everywhere, not arriving from
        // the top in a line.
        for _ in 0..count {
            let mut drop = Drop { x: 0.0, y: 0.0, z: 0.0 };
            storm.respawn(&mut drop, true);
            storm.drops.push(drop);
        }
        storm.lightning_in = storm.next_lightning_wait();
        storm
    }

    /// Storm strength right now, ARC_LOW..1.
    fn strength(&self) -> f32 {
        if !self.arc_on {
            return 1.0;
        }
        // With the recording playing, the storm is as heavy as it sounds.
        if let Some(t) = self.track {
            let rain = &cues().rain;
            if !rain.is_empty() {
                // Blend between neighbouring values so the rain thickens
                // and thins smoothly rather than in two-second steps.
                let at = (t / RAIN_STEP).max(0.0);
                let i = (at as usize).min(rain.len() - 1);
                let j = (i + 1).min(rain.len() - 1);
                return lerp(ARC_LOW, 1.0, lerp(rain[i], rain[j], at.fract()));
            }
        }
        // Two sine waves of unrelated periods, so successive peaks differ
        // and the storm never repeats exactly.
        let t = self.age * std::f32::consts::TAU / ARC_PERIOD + self.arc_phase;
        let wave = 0.5 + 0.35 * t.sin() + 0.15 * (t * 2.7 + 1.3).sin(); // 0..1
        lerp(ARC_LOW, 1.0, wave.clamp(0.0, 1.0))
    }

    /// Rain slant right now: horizontal cells moved per cell fallen.
    fn slant(&self) -> f32 {
        // A steady wind plus two slow, out-of-step swings: the gusts.
        let gust = 0.6 * (self.age * 0.11 + self.wind_phase.0).sin()
            + 0.4 * (self.age * 0.37 + self.wind_phase.1).sin();
        self.wind_side * self.wind_amount * (WIND_STEADY + WIND_GUST * gust * self.strength())
    }

    fn fall_speed(&self, z: f32) -> f32 {
        lerp(FAR_SPEED, NEAR_SPEED, z) * self.h as f32
    }

    /// Put a drop back at the top (or, with `anywhere`, at a random height).
    fn respawn(&mut self, drop: &mut Drop, anywhere: bool) {
        // Squaring puts most drops far away, a few near - as with a real
        // volume of rain, where there is far more of it in the distance.
        let r = self.rng.unit();
        drop.z = r * r;
        // Start wide of the picture on both sides by as far as the steepest
        // slant can carry a drop on its way down, so the windward edge
        // always has rain arriving.
        let margin = self.h as f32 * MAX_SLANT;
        drop.x = self.rng.between(-margin, self.w as f32 + margin);
        drop.y = if anywhere {
            self.rng.between(0.0, self.h as f32)
        } else {
            -self.rng.between(0.0, self.h as f32 * 0.25)
        };
    }

    fn next_lightning_wait(&mut self) -> f32 {
        if self.lightning_amount <= 0.0 {
            return f32::INFINITY;
        }
        // An exponential wait gives lightning its natural irregularity:
        // often two close together, then a long quiet spell.
        let mean = LIGHTNING_INTERVAL / self.lightning_amount;
        let wait = -mean * (1.0 - self.rng.unit()).max(1e-6).ln();
        wait.max(self.limits.min_interval)
    }

    /// Begin a lightning flash.
    ///
    /// `power` (0..1) scales how bright it is and how many times it
    /// flickers; `bolt_chance` is the probability that it includes a bolt;
    /// `linger` (1 or more) stretches how slowly each pulse fades.
    fn start_flash(&mut self, power: f32, bolt_chance: f32, linger: f32) {
        let (w, h) = (self.w as f32, self.h as f32);
        let limits = self.limits;
        // Even the faintest flash should be visible.
        let brightness = lerp(0.35, 1.0, power.clamp(0.0, 1.0));
        // Stronger lightning flickers more, up to what the limits allow.
        let most = 1 + ((limits.max_pulses - 1) as f32 * power).round() as i32;

        let mut pulses = Vec::new();
        let mut start = 0.0;
        for index in 0..self.rng.range(1, most.clamp(1, limits.max_pulses) + 1) {
            pulses.push(Pulse {
                start,
                // The first pulse is the strongest; later ones are echoes.
                peak: limits.peak * brightness * if index == 0 { 1.0 } else { self.rng.between(0.35, 0.8) },
                decay: self.rng.between(0.07, 0.16) * linger,
            });
            start += self.rng.between(limits.pulse_gap.0, limits.pulse_gap.1);
        }

        let cx = self.rng.between(0.05, 0.95) * w;
        let cy = self.rng.between(0.06, 0.3) * h;
        let mut bolt = Vec::new();
        if self.rng.unit() < bolt_chance {
            // Most bolts reach the bottom of the picture; some die out in
            // mid-air.
            let y_end = if self.rng.unit() < 0.6 { h } else { self.rng.between(0.5, 0.85) * h };
            let lean = self.rng.between(-0.35, 0.35);
            // Step length scales with the picture so bolts look equally
            // jagged at any resolution.
            let step = (h / 70.0).max(2.0);
            grow_bolt(&mut self.rng, cx, cy, y_end, lean, 1.0, 0, step, &mut bolt);
        }

        self.flash = Some(Flash {
            cx,
            cy,
            // A bolt's glow is tighter; cloud-only lightning spreads wide.
            radius: if bolt.is_empty() { self.rng.between(0.3, 0.6) } else { self.rng.between(0.2, 0.35) }
                * w.max(h),
            pulses,
            bolt,
            age: 0.0,
            cloud_shift: self.rng.range(0, self.w) as usize,
        });
    }

    // ----- drawing helpers -------------------------------------------------

    fn draw_glow(&self, flash: &Flash, intensity: f32, out: &mut [u32]) {
        let (w, radius) = (self.w as usize, flash.radius);
        // Only the rows and columns the glow can reach.
        let y0 = ((flash.cy - radius).floor() as i32).max(0);
        let y1 = ((flash.cy + radius).ceil() as i32).min(self.h);
        let x0 = ((flash.cx - radius).floor() as i32).max(0);
        let x1 = ((flash.cx + radius).ceil() as i32).min(self.w);

        for y in y0..y1 {
            let dy = y as f32 - flash.cy;
            let row = y as usize * w;
            for x in x0..x1 {
                let dx = x as f32 - flash.cx;
                let reach = 1.0 - (dx * dx + dy * dy) / (radius * radius);
                if reach <= 0.0 {
                    continue;
                }
                // Each flash reads the cloud texture from a different
                // sideways offset, wrapping around at the edge.
                // Below the cloud band there is no cloud, only lit air.
                let cloud = if y < self.cloud_rows {
                    self.clouds[row + (x as usize + flash.cloud_shift) % w] as f32 / 255.0
                } else {
                    0.0
                };
                // reach^2 makes the glow fall away softly toward its edge.
                // Mostly the cloud, plus a little light in the open air
                // around it, so a flash is not confined to hard cloud edges.
                let light = intensity * (0.1 + 0.9 * cloud) * reach * reach * GLOW_GAIN;
                // Blue-white: lightning is hot, and through cloud it reads
                // as cold light.
                add_light(&mut out[row + x as usize], 150.0 * light, 172.0 * light, 255.0 * light);
            }
        }
    }

    fn draw_bolt(&self, flash: &Flash, intensity: f32, out: &mut [u32]) {
        // The channel itself is far brighter than the cloud glow, so it
        // stays crisp even when the flash as a whole is being kept gentle.
        let core = (intensity * 2.2).min(1.0);
        for seg in &flash.bolt {
            let light = core * seg.strength;
            let steps = (seg.y1 - seg.y0).abs().max((seg.x1 - seg.x0).abs()).ceil().max(1.0) as i32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let x = lerp(seg.x0, seg.x1, t) as i32;
                let y = lerp(seg.y0, seg.y1, t) as i32;
                // A white core with a dimmer violet-blue cell either side:
                // the halo that makes it read as glowing rather than drawn.
                for (dx, r, g, b) in
                    [(0, 255.0, 255.0, 255.0), (-1, 70.0, 80.0, 170.0), (1, 70.0, 80.0, 170.0)]
                {
                    let px = x + dx;
                    if px >= 0 && px < self.w && y >= 0 && y < self.h {
                        add_light(&mut out[(y * self.w + px) as usize], r * light, g * light, b * light);
                    }
                }
            }
        }
    }

    fn draw_rain(&self, active: usize, slant: f32, gain: f32, out: &mut [u32]) {
        for drop in &self.drops[..active] {
            let length = (self.fall_speed(drop.z) * STREAK_SECONDS).max(2.0);
            let brightness = lerp(FAR_BRIGHTNESS, NEAR_BRIGHTNESS, drop.z * drop.z) * gain;
            let steps = length as i32;
            // Walk back up the streak from the drop's position, one row at
            // a time, dimming toward the tail.
            for i in 0..steps {
                let x = (drop.x - slant * i as f32) as i32;
                let y = drop.y as i32 - i;
                if x < 0 || x >= self.w || y < 0 || y >= self.h {
                    continue;
                }
                let level = brightness * (1.0 - i as f32 / steps as f32);
                // Slightly blue-grey: water under a night sky.
                add_light(&mut out[(y * self.w + x) as usize], level * 0.72, level * 0.84, level);
            }
        }
    }

    fn draw_splashes(&self, gain: f32, out: &mut [u32]) {
        for splash in &self.splashes {
            let t = splash.age / SPLASH_SECONDS; // 0..1
            let level = 110.0 * (1.0 - t) * gain;
            // Two specks flying up and outward from the point of impact.
            let spread = 1.0 + t * 3.0;
            let rise = (t * 2.0).min(1.0) * 2.0;
            for side in [-1.0, 1.0] {
                let x = (splash.x + side * spread) as i32;
                let y = self.h - 1 - rise as i32;
                if x >= 0 && x < self.w && y >= 0 {
                    add_light(&mut out[(y * self.w + x) as usize], level * 0.72, level * 0.84, level);
                }
            }
        }
    }
}

impl Saver for Storm {
    fn width(&self) -> i32 {
        self.w
    }

    fn height(&self) -> i32 {
        self.h
    }

    fn track_time(&mut self, seconds: Option<f32>) {
        // The recording loops: when the time jumps backward, start the cue
        // sheet again from the top.
        if let (Some(now), Some(before)) = (seconds, self.track) {
            if now < before - 1.0 {
                self.next_thunder = 0;
            }
        }
        self.track = seconds;
    }

    fn step(&mut self, dt: f32) {
        self.age += dt;
        let strength = self.strength();
        let slant = self.slant();
        let bottom = self.h as f32;

        // ----- rain --------------------------------------------------------
        // In a lighter storm only the first part of the list is in play.
        // Inactive drops are simply left where they are until needed again.
        let active = ((self.drops.len() as f32 * strength) as usize).min(self.drops.len());
        for index in 0..active {
            let speed = self.fall_speed(self.drops[index].z);
            let drop = &mut self.drops[index];
            drop.y += speed * dt;
            drop.x += slant * speed * dt;
            // A drop is finished once its whole streak is below the picture.
            if drop.y - speed * STREAK_SECONDS > bottom {
                // The nearest drops leave a splash on the bottom edge.
                if drop.z > 0.55 && drop.x >= 0.0 && drop.x < self.w as f32 {
                    self.splashes.push(Splash { x: drop.x, age: 0.0 });
                }
                let mut fresh = Drop { x: 0.0, y: 0.0, z: 0.0 };
                self.respawn(&mut fresh, false);
                self.drops[index] = fresh;
            }
        }

        for splash in &mut self.splashes {
            splash.age += dt;
        }
        self.splashes.retain(|s| s.age < SPLASH_SECONDS);

        // ----- lightning ---------------------------------------------------
        match &mut self.flash {
            Some(flash) => {
                flash.age += dt;
                if flash.finished() {
                    self.flash = None;
                    self.lightning_in = self.next_lightning_wait();
                }
            }
            None if self.track.is_none() => {
                // No soundtrack: lightning comes at random. The countdown
                // runs faster in a stronger storm - squared, so lulls are
                // properly quiet and peaks properly busy.
                self.lightning_in -= dt * strength * strength;
                if self.lightning_in <= 0.0 {
                    let power = self.rng.between(0.5, 1.0);
                    self.start_flash(power, BOLT_CHANCE, 1.0);
                }
            }
            None => {}
        }

        // With the soundtrack playing, each roll of thunder gets its flash.
        if let Some(t) = self.track {
            let thunder = &cues().thunder;
            while self.next_thunder < thunder.len() {
                let roll = &thunder[self.next_thunder];
                if t < roll.start - light_lead(roll.strength) {
                    break; // not time yet
                }
                self.next_thunder += 1;
                // A roll whose moment has clearly passed (the saver started
                // mid-recording, or a frame was very late) is skipped: a
                // flash AFTER its thunder would look wrong. So is one that
                // arrives while the last flash is still going.
                let late = t > roll.start + 0.25;
                if late || self.flash.is_some() || self.lightning_amount <= 0.0 {
                    continue;
                }
                // Loud thunder is a close strike: more likely a visible bolt.
                // A long peal comes from a long discharge, so its light lingers:
                // up to twice as slow to fade for a roll of eight seconds or more.
                let linger = 1.0 + (roll.length / 8.0).min(1.0);
                self.start_flash(roll.strength, 0.15 + 0.8 * roll.strength, linger);
            }
        }
    }

    fn render(&self, out: &mut [u32]) {
        out.copy_from_slice(&self.sky);

        let intensity = self.flash.as_ref().map_or(0.0, |f| f.intensity());
        if let Some(flash) = &self.flash {
            if intensity > 0.004 {
                self.draw_glow(flash, intensity, out);
                self.draw_bolt(flash, intensity, out);
            }
        }

        let strength = self.strength();
        let active = ((self.drops.len() as f32 * strength) as usize).min(self.drops.len());
        // Lightning lights the rain as well as the clouds.
        let gain = 1.0 + (RAIN_FLASH_GAIN - 1.0) * intensity.min(1.0);
        self.draw_rain(active, self.slant(), gain, out);
        self.draw_splashes(gain, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Settings {
        Settings::defaults(&DEFS, REGISTRY_KEY)
    }

    fn with(changes: &[(usize, u32)]) -> Settings {
        let mut settings = defaults();
        for &(index, value) in changes {
            settings.set(index, value);
        }
        settings
    }

    fn brightest(frame: &[u32]) -> u32 {
        frame.iter().map(|&p| (p >> 16 & 0xFF).max(p >> 8 & 0xFF).max(p & 0xFF)).max().unwrap()
    }

    #[test]
    fn more_rain_means_more_drops() {
        let light = Storm::new(960, 540, &with(&[(cfg::RAIN, 50)]), 1).drops.len();
        let normal = Storm::new(960, 540, &defaults(), 1).drops.len();
        let heavy = Storm::new(960, 540, &with(&[(cfg::RAIN, 300)]), 1).drops.len();
        assert!(light < normal && normal < heavy, "{light} {normal} {heavy}");
        assert!(normal > 500, "default rain looks too thin: {normal} drops");
    }

    #[test]
    fn rain_is_visible_from_the_first_frame() {
        let storm = Storm::new(960, 540, &defaults(), 2);
        let mut frame = vec![0u32; 960 * 540];
        storm.render(&mut frame);
        let lit = frame.iter().zip(&storm.sky).filter(|(a, b)| a != b).count();
        assert!(lit > 2000, "only {lit} cells of rain on the first frame");
    }

    #[test]
    fn rain_keeps_falling_and_never_runs_dry() {
        let mut storm = Storm::new(960, 540, &with(&[(cfg::ARC, 0), (cfg::LIGHTNING, 0)]), 3);
        let mut frame = vec![0u32; 960 * 540];
        for _ in 0..(120 * 25) {
            storm.step(0.04);
        }
        storm.render(&mut frame);
        // Check each side third separately: a wind bug would starve one edge.
        for (name, columns) in [("left", 0..320), ("middle", 320..640), ("right", 640..960)] {
            let lit = (0..540)
                .flat_map(|y| columns.clone().map(move |x| y * 960 + x))
                .filter(|&i| frame[i] != storm.sky[i])
                .count();
            assert!(lit > 500, "the {name} third has dried up ({lit} cells)");
        }
    }

    #[test]
    fn wind_setting_controls_the_slant() {
        let calm = Storm::new(960, 540, &with(&[(cfg::WIND, 0)]), 4);
        assert_eq!(calm.slant(), 0.0);
        let mut windy = Storm::new(960, 540, &with(&[(cfg::WIND, 300)]), 4);
        let mut steepest: f32 = 0.0;
        for _ in 0..(300 * 25) {
            windy.step(0.04);
            steepest = steepest.max(windy.slant().abs());
        }
        assert!(steepest > 0.5, "300% wind only reached a slant of {steepest}");
        assert!(steepest <= MAX_SLANT + 0.001, "slant {steepest} beyond the spawn margin");
    }

    #[test]
    fn lightning_off_means_no_flashes_at_all() {
        let mut storm = Storm::new(480, 270, &with(&[(cfg::LIGHTNING, 0)]), 5);
        for _ in 0..(600 * 25) {
            storm.step(0.04);
            assert!(storm.flash.is_none());
        }
    }

    #[test]
    fn lightning_happens_and_some_of_it_forks() {
        let mut storm = Storm::new(480, 270, &with(&[(cfg::ARC, 0)]), 6);
        let (mut flashes, mut bolts, mut was_flashing) = (0, 0, false);
        for _ in 0..(600 * 25) {
            storm.step(0.04);
            if let (Some(flash), false) = (&storm.flash, was_flashing) {
                flashes += 1;
                bolts += !flash.bolt.is_empty() as i32;
            }
            was_flashing = storm.flash.is_some();
        }
        // Ten minutes at roughly one every six or seven seconds.
        assert!((40..200).contains(&flashes), "{flashes} flashes in ten minutes");
        assert!(bolts > 5 && bolts < flashes, "{bolts} bolts out of {flashes} flashes");
    }

    #[test]
    fn a_bolt_is_one_connected_line_from_cloud_downward() {
        let mut rng = Rng::new(77);
        for _ in 0..50 {
            let mut segments = Vec::new();
            grow_bolt(&mut rng, 200.0, 40.0, 270.0, 0.1, 1.0, 0, 4.0, &mut segments);
            let trunk: Vec<&Segment> = segments.iter().filter(|s| s.strength == 1.0).collect();
            assert_eq!((trunk[0].x0, trunk[0].y0), (200.0, 40.0));
            for pair in trunk.windows(2) {
                assert_eq!((pair[0].x1, pair[0].y1), (pair[1].x0, pair[1].y0), "gap in the bolt");
            }
            assert_eq!(trunk.last().unwrap().y1, 270.0, "main channel stopped short");
            assert!(segments.iter().all(|s| s.y1 >= s.y0), "a segment runs upward");
        }
    }

    #[test]
    fn gentle_flashes_are_dimmer_slower_and_further_apart() {
        // Measure real flashes under both settings for five minutes each.
        let measure = |gentle: u32| {
            let settings = with(&[(cfg::GENTLE, gentle), (cfg::ARC, 0), (cfg::LIGHTNING, 300)]);
            let mut storm = Storm::new(480, 270, &settings, 8);
            let (mut peak, mut most_pulses, mut shortest_gap) = (0.0f32, 0, f32::INFINITY);
            let (mut quiet_for, mut shortest_quiet) = (f32::INFINITY, f32::INFINITY);
            for _ in 0..(300 * 100) {
                storm.step(0.01);
                match &storm.flash {
                    Some(flash) => {
                        if quiet_for.is_finite() && quiet_for > 0.0 {
                            shortest_quiet = shortest_quiet.min(quiet_for);
                        }
                        quiet_for = 0.0;
                        peak = peak.max(flash.intensity());
                        most_pulses = most_pulses.max(flash.pulses.len());
                        for pair in flash.pulses.windows(2) {
                            shortest_gap = shortest_gap.min(pair[1].start - pair[0].start);
                        }
                    }
                    None => quiet_for += 0.01,
                }
            }
            (peak, most_pulses, shortest_gap, shortest_quiet)
        };

        let (peak, pulses, gap, quiet) = measure(1);
        assert!(peak <= 0.75, "gentle flash reached {peak}");
        assert!(pulses <= 2, "gentle flash had {pulses} pulses");
        assert!(gap >= 0.2, "gentle pulses only {gap}s apart");
        assert!(quiet >= 0.95, "gentle flashes only {quiet}s apart");

        let (normal_peak, normal_pulses, ..) = measure(0);
        assert!(normal_peak > peak, "normal should be brighter than gentle");
        assert!(normal_pulses > 2, "normal should allow more pulses");
    }

    #[test]
    fn a_flash_lights_the_sky_and_then_it_is_dark_again() {
        let mut storm = Storm::new(480, 270, &with(&[(cfg::ARC, 0), (cfg::GENTLE, 0)]), 9);
        let mut frame = vec![0u32; 480 * 270];
        storm.render(&mut frame);
        let dark = brightest(&frame);

        // Run until a flash begins, then look at its first frame.
        for _ in 0..(120 * 25) {
            storm.step(0.04);
            if storm.flash.is_some() {
                break;
            }
        }
        assert!(storm.flash.is_some(), "no lightning in two minutes");
        storm.render(&mut frame);
        assert!(brightest(&frame) > dark + 40, "the flash did not light anything");

        // Let it finish.
        while storm.flash.is_some() {
            storm.step(0.04);
        }
        storm.render(&mut frame);
        assert!(brightest(&frame) <= dark + 110, "something stayed lit after the flash");
    }

    #[test]
    fn the_storm_arc_swings_between_light_and_heavy() {
        let mut storm = Storm::new(480, 270, &defaults(), 10);
        let (mut low, mut high) = (f32::INFINITY, 0.0f32);
        for _ in 0..(900 * 5) {
            storm.step(0.2);
            low = low.min(storm.strength());
            high = high.max(storm.strength());
        }
        assert!(low < 0.4 && high > 0.9, "strength only ranged {low}..{high}");
        assert!(low >= ARC_LOW - 0.001 && high <= 1.001);

        let steady = Storm::new(480, 270, &with(&[(cfg::ARC, 0)]), 10);
        assert_eq!(steady.strength(), 1.0);
    }

    #[test]
    fn cloud_texture_has_both_cloud_and_clear_sky() {
        let mut rng = Rng::new(11);
        let clouds = make_clouds(480, 160, &mut rng);
        assert_eq!(clouds.len(), 480 * 160);
        let clear = clouds.iter().filter(|&&c| c < 8).count() as f32 / clouds.len() as f32;
        let thick = clouds.iter().filter(|&&c| c > 90).count() as f32 / clouds.len() as f32;
        assert!(clear > 0.1 && clear < 0.9, "clear fraction {clear}");
        assert!(thick > 0.02, "thick fraction {thick}");
    }

    #[test]
    fn the_cue_sheet_is_present_and_sane() {
        let cues = cues();
        assert!(cues.thunder.len() >= 5, "only {} rolls of thunder", cues.thunder.len());
        assert!(!cues.rain.is_empty());
        let length = cues.rain.len() as f32 * RAIN_STEP;
        for pair in cues.thunder.windows(2) {
            assert!(pair[0].start < pair[1].start, "thunder out of order");
        }
        for roll in &cues.thunder {
            assert!(roll.start >= 0.0 && roll.start < length, "thunder at {} is off the end", roll.start);
            assert!((0.0..=1.0).contains(&roll.strength) && roll.length > 0.0);
        }
        // Strengths are relative to the loudest, so one of them is the top.
        assert!(cues.thunder.iter().any(|r| r.strength > 0.95));
    }

    /// Play a stretch of the recording through a storm, one frame at a
    /// time, and return the track time at which each flash began.
    fn flash_times(storm: &mut Storm, from: f32, to: f32) -> Vec<f32> {
        let mut times = Vec::new();
        let mut was_flashing = storm.flash.is_some();
        let mut t = from;
        while t < to {
            storm.track_time(Some(t));
            storm.step(0.04);
            if storm.flash.is_some() && !was_flashing {
                times.push(t);
            }
            was_flashing = storm.flash.is_some();
            t += 0.04;
        }
        times
    }

    #[test]
    fn with_the_soundtrack_every_flash_comes_just_before_a_roll_of_thunder() {
        let mut storm = Storm::new(480, 270, &defaults(), 21);
        let length = cues().rain.len() as f32 * RAIN_STEP;
        let flashes = flash_times(&mut storm, 0.0, length);

        // Each flash must sit just ahead of some roll, by that roll's lead.
        for &flash in &flashes {
            let matched = cues().thunder.iter().any(|roll| {
                let due = roll.start - light_lead(roll.strength);
                flash >= due - 0.01 && flash <= due + 0.1
            });
            assert!(matched, "flash at {flash:.2}s matches no thunder");
        }
        // Nearly every roll should get one (a few may be skipped where two
        // rolls come too close together for separate flashes).
        let rolls = cues().thunder.len();
        assert!(flashes.len() * 10 >= rolls * 8, "{} flashes for {rolls} rolls", flashes.len());
        assert!(flashes.len() <= rolls);
    }

    #[test]
    fn the_flash_leads_its_thunder_by_less_when_the_thunder_is_louder() {
        assert!(light_lead(1.0) < light_lead(0.5) && light_lead(0.5) < light_lead(0.0));
        assert!(light_lead(1.0) > 0.0, "light must still come first");
    }

    #[test]
    fn the_cue_sheet_starts_again_when_the_recording_loops() {
        let mut storm = Storm::new(480, 270, &defaults(), 22);
        let length = cues().rain.len() as f32 * RAIN_STEP;
        let first = flash_times(&mut storm, 0.0, length).len();
        let second = flash_times(&mut storm, 0.0, length).len();
        assert!(first > 0 && second == first, "first pass {first}, second pass {second}");
    }

    #[test]
    fn starting_partway_through_does_not_replay_thunder_already_past() {
        let mut storm = Storm::new(480, 270, &defaults(), 23);
        let length = cues().rain.len() as f32 * RAIN_STEP;
        let halfway = length / 2.0;
        let flashes = flash_times(&mut storm, halfway, length);
        assert!(flashes.iter().all(|&t| t >= halfway));
        let remaining = cues().thunder.iter().filter(|r| r.start > halfway + 2.0).count();
        assert!(flashes.len() <= remaining + 1, "{} flashes, {remaining} rolls left", flashes.len());
    }

    #[test]
    fn with_the_soundtrack_the_rain_is_as_heavy_as_it_sounds() {
        let mut storm = Storm::new(480, 270, &defaults(), 24);
        let rain = &cues().rain;
        let loudest = rain.iter().cloned().fold(0.0, f32::max);
        let quietest = rain.iter().cloned().fold(1.0, f32::min);
        let at = |value: f32| rain.iter().position(|&v| v == value).unwrap() as f32 * RAIN_STEP;
        storm.track_time(Some(at(loudest)));
        let heavy = storm.strength();
        storm.track_time(Some(at(quietest)));
        let light = storm.strength();
        assert!(heavy > light + 0.3, "heavy {heavy}, light {light}");
    }

    #[test]
    fn rendering_survives_tiny_and_odd_sizes() {
        for (w, h) in [(1, 1), (2, 300), (50, 37), (127, 129), (2000, 60)] {
            let mut storm = Storm::new(w, h, &with(&[(cfg::LIGHTNING, 300), (cfg::RAIN, 300)]), 12);
            let mut frame = vec![0u32; (storm.width() * storm.height()) as usize];
            for _ in 0..1500 {
                storm.step(0.04);
                storm.render(&mut frame);
            }
        }
    }
}
