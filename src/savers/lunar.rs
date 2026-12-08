//! Lunar Orbit: the Moon's real relief passing slowly underneath, as if we
//! were in orbit tracking over it.
//!
//! WHAT IS DRAWN
//! -------------
//! A topographic map: contour lines of real NASA elevation data over a
//! latitude/longitude grid that moves with the ground, every element in one
//! ice blue on a near-black ground. Nothing else - no labels, no reticle, no
//! second colour. It is modelled on the Lunar Topographic Orthophotomaps
//! that NASA and the Defense Mapping Agency printed along the Apollo 15-17
//! ground tracks, whose contour interval was 100 metres.
//!
//! It recreates, as a RetroSaver module, a background first built for
//! another of John's projects (OrbitalRust's `spikes/fxlab`, function
//! `lunar_real` in `fx.wgsl`). The look is reproduced, not redesigned.
//!
//! THE DATA
//! --------
//! NASA Lunar Reconnaissance Orbiter, Lunar Orbiter Laser Altimeter (LOLA),
//! gridded record LDEM_16 from the PDS Geosciences Node: 16 samples per
//! degree, about 1.895 km a sample at the equator, heights in half metres
//! above a 1737.4 km sphere. `scripts/make-lunar-strip.py` cuts from it the
//! file this saver reads, `lola_strip_2240x5760_i16.bin` (25.8 MB):
//!
//!   - the band 70 S to 70 N, all 360 degrees of longitude;
//!   - stored TURNED, so the long axis is the direction of travel:
//!       x, 2240 across, is latitude, 70 N at x = 0 (north on the left);
//!       y, 5760 along,  is longitude, running WEST as y grows;
//!   - it wraps seamlessly in y (round the Moon) and not in x.
//!
//! Drawn with y down the screen and scrolled toward smaller y, that is
//! flying east with north on the left: a true, unmirrored view from above.
//!
//! The file is far too big to compile into the .scr, so it ships the way
//! the audio of the other savers does: beside the .scr, or in
//! C:\ProgramData\RetroSaver (see `sound::locate`). If it is missing the
//! saver still runs - the grid alone passes by - and says so on screen.
//!
//! THE PHOTO
//! ---------
//! Under the contours, crossfading with them on a clock (hold the contours,
//! fade to the photo, hold it, fade back), lies NASA's LRO Wide Angle
//! Camera mosaic, cut to the very same grid (`wac_strip_2240x5760_u8.bin`,
//! 12.9 MB, shipped the same way). The mix and the clock are the
//! reference's own ("LUNAR MIX" and "cycle" in fxlab).
//!
//! UNITS
//! -----
//! "Texel": one sample of the strip. "Point": a screen length as Windows
//! means it, 1/96 inch; at 125% display scaling a point is 1.25 pixels.
//! Zoom is in points per texel, so the map is the same size on monitors
//! with different scaling. The host tells the saver its monitor's scaling
//! (`Saver::screen_scale`).
//!
//! TWO WAYS TO DRAW A FRAME
//! ------------------------
//! Every pixel's height is a bicubic B-spline over sixteen samples, at
//! seven million pixels on John's main screen: work for a graphics card.
//! `lunar/gpu.rs` and `lunar/shaders.hlsl` draw it with Direct3D 11, as
//! Gotham Skyline does. This file holds the same rules on the processor
//! (`shade`), which is what the preview pane, the tests and the offscreen
//! pictures use, what draws the "data missing" screen, and what takes over
//! for good if the graphics card fails. `examples/lunar_check.rs` draws a
//! frame both ways and compares them.

mod gpu;
pub mod lander;

use std::sync::OnceLock;

use crate::i18n;
use crate::rng::Rng;
use crate::settings::{Def, Kind, Settings};
use crate::{Saver, Spec};

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

/// Positions in `DEFS`, named so call sites read `get(cfg::ZOOM)`.
pub mod cfg {
    pub const SPEED: usize = 0;
    pub const ZOOM: usize = 1;
    pub const DIRECTION: usize = 2;
    pub const BRIGHTNESS: usize = 3;
    pub const PHOTO_MIX: usize = 4;
    pub const CROSSFADE: usize = 5;
    pub const HOLD: usize = 6;
    pub const FADE: usize = 7;
    pub const LANDER: usize = 8;
    pub const LANDER_MINUTES: usize = 9;
}

/// Which way the ground moves across the screen, the values of the
/// "Ground moves" setting. Turning the travel axis turns the whole map with
/// it; it is never mirrored: east is always a quarter turn clockwise from
/// north on screen, as on any map seen from above.
pub mod direction {
    /// Flying east (up the screen), north on the left.
    pub const DOWN: u32 = 0;
    /// Flying west (down the screen), north still on the left.
    pub const UP: u32 = 1;
    /// Flying east (to the right) on a north-up map.
    pub const LEFT: u32 = 2;
    /// Flying west (to the left) on a north-up map.
    pub const RIGHT: u32 = 3;
}

// The readouts' words are in the translations (lang/*.txt, keys
// `LunarOrbit.*`); the English here is only the last fallback.

const DIRECTION_WORDS: [&str; 4] = ["Down", "Up", "Left", "Right"];

fn direction_words(value: u32) -> String {
    let english = DIRECTION_WORDS.get(value as usize).copied().unwrap_or("?");
    i18n::tr(&format!("LunarOrbit.direction.{value}"), english).to_string()
}

/// The zoom is stored in tenths (19 = 1.9 points per texel) because a
/// setting is a whole number. The readout says what it means on the ground.
fn zoom_words(value: u32) -> String {
    let zoom = value as f32 / 10.0;
    i18n::fill(
        i18n::tr("LunarOrbit.zoom", "{zoom}x  {km} km"),
        &[("zoom", &i18n::decimal(zoom, 1)), ("km", &i18n::decimal(KM_PER_TEXEL / zoom, 2))],
    )
}

/// The photo mix, worded by what it shows: 0 the contours alone, 100 the
/// photo alone, between them the contours over the photo.
fn mix_words(value: u32) -> String {
    match value {
        0 => i18n::tr("LunarOrbit.mix.contours", "Contours").to_string(),
        100 => i18n::tr("LunarOrbit.mix.photo", "Photo").to_string(),
        v => i18n::fill(i18n::tr("LunarOrbit.mix.both", "{n}% both"), &[("n", &v.to_string())]),
    }
}

static DEFS: [Def; 10] = [
    // Multiplies the ground speed, 4.2 texels a second at 100%: one lap of
    // the Moon in about 23 minutes.
    Def { key: "Speed", label: "Speed", kind: Kind::Slider,
          min: 10, max: 400, default: 100, unit: "%", zero_means: None },
    // 0.9 to 10 points per texel. Below 0.9 a texel is smaller than a
    // pixel and the contours alias. The readout gives the ground distance
    // one point covers.
    Def { key: "Zoom", label: "Zoom (km a point)", kind: Kind::Custom(zoom_words),
          min: 9, max: 100, default: 19, unit: "", zero_means: None },
    Def { key: "Direction", label: "Ground moves", kind: Kind::Custom(direction_words),
          min: 0, max: 3, default: 0, unit: "", zero_means: None },
    // Multiplies every line's strength (contours, the even tone, the grid).
    Def { key: "Brightness", label: "Brightness", kind: Kind::Slider,
          min: 20, max: 300, default: 100, unit: "%", zero_means: None },
    // NASA photo imagery under the contours, the reference's "LUNAR MIX":
    // 0 contours alone, through the contours lying over the photo (as the
    // Apollo-era sheets were printed), to 100 the photo alone. Used when
    // the timed crossfade is off; with it on, the clock sets the mix.
    Def { key: "PhotoMix", label: "Photo mix", kind: Kind::Custom(mix_words),
          min: 0, max: 100, default: 0, unit: "", zero_means: None },
    // The reference's "cycle": hold the contours, fade to the photo, hold
    // the photo, fade back, round and round. On by default here because a
    // slow timed crossfade is what John asked for; the reference starts
    // with it off.
    Def { key: "Crossfade", label: "Timed crossfade", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // How long each view holds, and how long each fade takes: the
    // reference's ranges and defaults (40 s and 10 s, so a full cycle of
    // contours, photo and back takes 100 s).
    Def { key: "HoldSeconds", label: "Crossfade hold", kind: Kind::Slider,
          min: 2, max: 120, default: 40, unit: " s", zero_means: None },
    Def { key: "FadeSeconds", label: "Crossfade fade", kind: Kind::Slider,
          min: 1, max: 40, default: 10, unit: " s", zero_means: None },
    // John's lander flying over now and then (lunar/lander.rs): textured
    // with the photographs, a blueprint drawing with the contours.
    Def { key: "Lander", label: "Lander flyovers", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // Minutes from one flyover's start to the next's; each takes 50 s.
    Def { key: "LanderMinutes", label: "Lander every", kind: Kind::Slider,
          min: 1, max: 20, default: 3, unit: " min", zero_means: None },
];

const REGISTRY_KEY: &str = "Software\\RetroSaver\\LunarOrbit";

/// One cell is one screen pixel, always. The look depends on lines about
/// 1.5 pixels wide with soft edges; blocks would undo exactly that.
fn pixel_size(_settings: &Settings, _short_side: i32) -> i32 {
    1
}

fn create(w: i32, h: i32, settings: &Settings, seed: u64) -> Box<dyn Saver> {
    Box::new(Lunar::new(w, h, settings, seed))
}

/// The settings dialog's Help page and its credit line are translation
/// keys: the English text is in lang/en.txt (where the help page's markup
/// is described), and every translation has its own. Tests check that each
/// language's help page has a heading for every setting, named as its
/// label and with the real range and default.
pub const HELP_KEY: &str = "LunarOrbit.help";
pub const CREDIT_KEY: &str = "LunarOrbit.credit";

/// What the host needs to know to run this screensaver.
pub static SPEC: Spec = Spec {
    title: "RetroSaver Lunar Orbit",
    registry_key: REGISTRY_KEY,
    defs: &DEFS,
    help: Some(HELP_KEY),
    credit: Some(CREDIT_KEY),
    create,
    pixel_size,
    sound: None,
    effect: None,
};

// ---------------------------------------------------------------------------
// The data
// ---------------------------------------------------------------------------

/// The strip's size: texels across the track (latitude) and along it
/// (longitude, all the way round).
pub const STRIP_W: usize = 2240;
pub const STRIP_H: usize = 5760;
/// The file the strip is read from, found by `sound::locate`.
pub const DATA_FILE: &str = "lola_strip_2240x5760_i16.bin";
/// Metres of height per count in the file.
const METRES_PER_COUNT: f32 = 0.5;
/// Ground distance of one texel at the equator: the Moon's circumference
/// (2 x pi x 1737.4 km) over 5760.
pub const KM_PER_TEXEL: f32 = 1.895;

/// The heights, read once for the whole program however many monitors
/// there are (each would otherwise read the 25.8 MB itself), or why they
/// could not be.
static STRIP: OnceLock<Result<Vec<i16>, String>> = OnceLock::new();

/// Turn the file's bytes into heights, checking the size first.
fn parse_strip(bytes: &[u8]) -> Result<Vec<i16>, String> {
    if bytes.len() != STRIP_W * STRIP_H * 2 {
        return Err(format!("{DATA_FILE} is {} bytes, not {}", bytes.len(), STRIP_W * STRIP_H * 2));
    }
    // Little-endian 16-bit, as NASA wrote them.
    Ok(bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect())
}

/// The heights, loading them the first time they are asked for.
fn strip() -> Result<&'static [i16], &'static str> {
    let loaded = STRIP.get_or_init(|| {
        let path = crate::sound::locate(DATA_FILE)?;
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        parse_strip(&bytes)
    });
    match loaded {
        Ok(heights) => Ok(heights),
        Err(why) => Err(why),
    }
}

/// The photo imagery that lies under the heights: NASA's LRO Wide Angle
/// Camera mosaic, cut by `scripts/make-lunar-strip.py` to the heights'
/// layout texel for texel, so the same strip position is the same ground in
/// both, at any zoom, speed or direction. One byte a texel, 0 dark to 255
/// bright (12.9 MB). Found and installed like the heights.
pub const PHOTO_FILE: &str = "wac_strip_2240x5760_u8.bin";

/// The photo, read once for the whole program, or why it could not be.
static PHOTO: OnceLock<Result<Vec<u8>, String>> = OnceLock::new();

fn parse_photo(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if bytes.len() != STRIP_W * STRIP_H {
        return Err(format!("{PHOTO_FILE} is {} bytes, not {}", bytes.len(), STRIP_W * STRIP_H));
    }
    Ok(bytes)
}

/// The photo, loading it the first time it is asked for.
fn photo() -> Result<&'static [u8], &'static str> {
    let loaded = PHOTO.get_or_init(|| {
        let path = crate::sound::locate(PHOTO_FILE)?;
        parse_photo(std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?)
    });
    match loaded {
        Ok(photo) => Ok(photo),
        Err(why) => Err(why),
    }
}

// ---------------------------------------------------------------------------
// The view: how screen pixels map onto the strip
// ---------------------------------------------------------------------------

/// Ground speed at 100%, in texels a second. Constant in texels, so zooming
/// in makes the ground pass faster on screen, as it would from a lower
/// orbit.
pub const TEXELS_PER_SECOND: f32 = 4.2;
/// Never zoom out past this: below it a texel is smaller than a pixel and
/// the contours alias.
pub const ZOOM_FLOOR: f32 = 0.9;
/// Texels kept clear of each edge of the strip. The B-spline reaches two
/// texels out from where it is sampled, and the strip's edge rows are only
/// held, not real, so the screen stops this far short of them.
const EDGE_MARGIN: f32 = 2.0;

/// The zoom actually used on a monitor: the setting, unless that would show
/// the strip's edge. The strip is 2240 texels across the direction of
/// travel; a screen `across_points` wide (across the travel) needs at least
/// `across_points / 2240` points a texel to be covered. So each monitor
/// gets the larger of the two, and never less than `ZOOM_FLOOR`.
///
/// On John's monitors only one case is raised: ground moving up or down on
/// the 4096-point-wide main screen needs 1.83, just under the default 1.9.
pub fn zoom_for(setting: f32, across_points: f32) -> f32 {
    setting.max(across_points / (STRIP_W as f32 - 2.0 * EDGE_MARGIN)).max(ZOOM_FLOOR)
}

/// The contour interval in metres for a zoom: 500 m far out, 250 m
/// normally, and close in the 100 m of the real Apollo-era sheets. Every
/// fifth line is an index contour.
pub fn interval_for(zoom: f32) -> f32 {
    if zoom >= 3.4 {
        100.0
    } else if zoom < 1.3 {
        500.0
    } else {
        250.0
    }
}

/// Everything needed to colour any pixel of one frame. Plain numbers only,
/// so it can be handed to several threads at once, and sent to the
/// graphics card as it is.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: i32,
    pub h: i32,
    /// Points per texel (after `zoom_for`).
    pub zoom: f32,
    /// Screen pixels per texel: the zoom times the monitor's scaling.
    pub scale: f32,
    /// Texels travelled along the track, kept within one lap.
    pub run: f32,
    pub direction: u32,
    /// Contour interval in metres.
    pub interval: f32,
    /// Multiplies every line's strength.
    pub brightness: f32,
    /// Contours (0) to photo (1). Always 0 when there is no photo.
    pub mix: f32,
}

/// Where a timed crossfade is, `t` seconds into it: 0 while the contours
/// hold, easing to 1 over `fade`, 1 while the photo holds, easing back.
/// The reference's own function (`cycle_mix` in fxlab's main.rs).
pub fn cycle_mix(t: f32, hold: f32, fade: f32) -> f32 {
    let (hold, fade) = (hold.max(0.0), fade.max(0.001));
    let period = 2.0 * (hold + fade);
    let x = t.rem_euclid(period);
    let ease = |u: f32| u * u * (3.0 - 2.0 * u);
    if x < hold {
        0.0
    } else if x < hold + fade {
        ease((x - hold) / fade)
    } else if x < 2.0 * hold + fade {
        1.0
    } else {
        1.0 - ease((x - 2.0 * hold - fade) / fade)
    }
}

impl View {
    /// The strip position (x across, y along) under the screen point
    /// (`px`, `py`), in pixels from the top left corner.
    ///
    /// The screen's centre sits on the middle of the strip, and the
    /// distance travelled moves it along the track; which screen axis is
    /// "along" depends on the direction.
    pub fn texel(&self, px: f32, py: f32) -> (f32, f32) {
        let ox = (px - self.w as f32 * 0.5) / self.scale;
        let oy = (py - self.h as f32 * 0.5) / self.scale;
        let mid = STRIP_W as f32 * 0.5;
        // NOTE on left and right: the handoff (and the reference shader)
        // pair "left" with `-ox + run` and "right" with `-ox - run`. Worked
        // through, `-ox + run` moves the ground RIGHT across the screen
        // (a fixed spot of ground sits at ox = run - y, which grows with
        // run). The reference's own comment calls leftward "flying east on
        // a north-up map", and flying east needs the centre's y to fall,
        // i.e. `-run`. So here each setting moves the ground the way its
        // name says; the test `the_ground_moves_the_way_the_setting_says`
        // holds that.
        match self.direction {
            direction::UP => (ox + mid, oy + self.run),
            direction::LEFT => (oy + mid, -ox - self.run),
            direction::RIGHT => (oy + mid, -ox + self.run),
            _ => (ox + mid, oy - self.run),
        }
    }
}

// ---------------------------------------------------------------------------
// The rules for one pixel (the graphics card's shader is the same, line for
// line: see lunar/shaders.hlsl)
// ---------------------------------------------------------------------------

/// The one colour of everything drawn: ice blue, added as light.
pub const ICE: [f32; 3] = [0.55, 0.80, 0.92];
/// The ground under it all, #12161C.
pub const GROUND: [f32; 3] = [0x12 as f32 / 255.0, 0x16 as f32 / 255.0, 0x1C as f32 / 255.0];

/// Graticule spacing: a line every 5 degrees (80 texels at 16 a degree),
/// ticked every degree.
const GRID_TEXELS: f32 = 80.0;

/// GLSL/HLSL `smoothstep`: 0 below `a`, 1 above `b`, a smooth S between.
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// GLSL `fract` / HLSL `frac`: what is left after `floor`.
fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// Cubic B-spline weights for a fraction `t` of the way between the middle
/// two of four samples. Smooth in value, slope and curvature, so contours
/// drawn from it have no corners at texel edges. (A plain four-sample
/// blend makes them kink and step along texel edges: John saw it at once,
/// "looks like it needs antialiasing".)
fn bspline(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [
        (1.0 - 3.0 * t + 3.0 * t2 - t3) / 6.0,
        (4.0 - 6.0 * t2 + 3.0 * t3) / 6.0,
        (1.0 + 3.0 * t + 3.0 * t2 - 3.0 * t3) / 6.0,
        t3 / 6.0,
    ]
}

/// The same weights' rates of change with `t`, for the slope of the
/// surface. (The graphics card gets its slope a different way, by
/// comparing neighbouring pixels: `fwidth`. This is the exact version of
/// the same number.)
fn bspline_slope(t: f32) -> [f32; 4] {
    let t2 = t * t;
    [
        (-3.0 + 6.0 * t - 3.0 * t2) / 6.0,
        (-12.0 * t + 9.0 * t2) / 6.0,
        (3.0 + 6.0 * t - 9.0 * t2) / 6.0,
        3.0 * t2 / 6.0,
    ]
}

/// One sample, in metres: held at the strip's edges across the track,
/// wrapped round the Moon along it.
fn sample(heights: &[i16], x: i32, y: i32) -> f32 {
    let x = x.clamp(0, STRIP_W as i32 - 1) as usize;
    let y = y.rem_euclid(STRIP_H as i32) as usize;
    heights[y * STRIP_W + x] as f32 * METRES_PER_COUNT
}

/// Height in metres at a strip position, and its slope (metres per texel,
/// across and along): the bicubic B-spline over the sixteen samples round
/// it. Sample centres are at half-texel positions, hence the `- 0.5`.
pub fn height_at(heights: &[i16], tx: f32, ty: f32) -> (f32, f32, f32) {
    let (fx, fy) = ((tx - 0.5).floor(), (ty - 0.5).floor());
    let (cx, cy) = (fx as i32, fy as i32);
    let (wx, wy) = (bspline(tx - 0.5 - fx), bspline(ty - 0.5 - fy));
    let (dx, dy) = (bspline_slope(tx - 0.5 - fx), bspline_slope(ty - 0.5 - fy));
    let (mut h, mut gx, mut gy) = (0.0, 0.0, 0.0);
    for j in 0..4 {
        let (mut row, mut row_slope) = (0.0, 0.0);
        for i in 0..4 {
            let s = sample(heights, cx + i as i32 - 1, cy + j as i32 - 1);
            row += wx[i] * s;
            row_slope += dx[i] * s;
        }
        h += wy[j] * row;
        gx += wy[j] * row_slope;
        gy += dy[j] * row;
    }
    (h, gx, gy)
}

/// The photo's brightness, 0 to 1, at a strip position: blended between
/// the four texels round it (the reference's `photo_at`), held at the
/// strip's edges and wrapped round the Moon like the heights.
pub fn photo_at(photo: &[u8], tx: f32, ty: f32) -> f32 {
    let (fx, fy) = ((tx - 0.5).floor(), (ty - 0.5).floor());
    let (cx, cy) = (fx as i32, fy as i32);
    let (wx, wy) = (tx - 0.5 - fx, ty - 0.5 - fy);
    let one = |x: i32, y: i32| {
        let x = x.clamp(0, STRIP_W as i32 - 1) as usize;
        let y = y.rem_euclid(STRIP_H as i32) as usize;
        photo[y * STRIP_W + x] as f32 / 255.0
    };
    let top = one(cx, cy) + (one(cx + 1, cy) - one(cx, cy)) * wx;
    let bottom = one(cx, cy + 1) + (one(cx + 1, cy + 1) - one(cx, cy + 1)) * wx;
    top + (bottom - top) * wy
}

/// How much ice-blue light one pixel gets (the pixel is `GROUND + ICE x
/// this`). With no heights, the grid alone; with a photo and a mix above
/// 0, the photo crossfaded in under the grid.
///
/// The numbers are the reference's (`lunar_real` in OrbitalRust's
/// fx.wgsl), and the shader carries the same ones.
pub fn shade(view: &View, heights: Option<&[i16]>, photo: Option<&[u8]>, px: f32, py: f32) -> f32 {
    let (tx, ty) = view.texel(px, py);
    let mut light = 0.0;

    if let Some(heights) = heights {
        let (h, gx, gy) = height_at(heights, tx, ty);
        let f = h / view.interval;
        // How fast `f` changes from one screen pixel to the next, summed
        // over both screen axes (what a shader's `fwidth` measures). The
        // map is turned, never stretched, so the two slope components land
        // on the two screen axes in some order; the sum is the same.
        let fw = ((gx.abs() + gy.abs()) / (view.scale * view.interval)).max(0.0001);
        // Distance to the nearest whole contour, in pixels: lines about
        // 1.5 px wide with a soft edge on both sides, whatever the slope.
        let minor = 1.0 - smoothstep(0.30, 1.25, (fract(f - 0.5) - 0.5).abs() / fw);
        // Every fifth is an index contour: wider and twice as bright.
        let index = 1.0 - smoothstep(0.70, 1.90, (fract(f / 5.0 - 0.5) - 0.5).abs() * 5.0 / fw);
        // Where lines would be closer than about 3 px they fade into a
        // faint even tone instead of aliasing.
        let calm = 1.0 - smoothstep(0.30, 0.70, fw);
        let calm5 = 1.0 - smoothstep(0.30, 0.70, fw / 5.0);
        light += view.brightness * (0.10 * minor * calm + 0.20 * index * calm5);
        light += view.brightness * 0.05 * smoothstep(0.25, 0.9, fw);
        // A faint lift for higher ground. Not a line, so brightness leaves
        // it alone.
        light += 0.04 * (h / 9000.0 + 0.5).clamp(0.0, 1.0);

        // The photo under the contours. Through the first half of the mix
        // the photo comes up under the contours; through the second the
        // contours go, leaving the photo alone. It is tinted to the same
        // ice blue, not shown in its own grey, at 0.60 at full brightness.
        // The grid, drawn after, stays throughout.
        if let Some(photo) = photo {
            if view.mix > 0.0 {
                let mix = view.mix.clamp(0.0, 1.0);
                let contours = 1.0 - smoothstep(0.50, 1.0, mix);
                let image = smoothstep(0.0, 0.50, mix);
                light = light * contours + photo_at(photo, tx, ty) * 0.60 * image;
            }
        }
    }

    // The graticule, moving with the ground: hairlines every 5 degrees,
    // measured in screen pixels so they stay hairlines at any zoom, with a
    // short tick every degree along each line.
    let pitch = GRID_TEXELS * view.scale;
    let tick_pitch = pitch / 5.0;
    let near = |texels: f32, every: f32| (fract(texels * view.scale / every - 0.5) - 0.5).abs() * every;
    let (gx, gy) = (near(tx, pitch), near(ty, pitch));
    let on_line = 1.0 - smoothstep(0.3, 1.1, gx.min(gy));
    let (sx, sy) = (near(tx, tick_pitch), near(ty, tick_pitch));
    let step = |edge: f32, x: f32| if x >= edge { 1.0 } else { 0.0 };
    let tick = (1.0 - smoothstep(0.3, 1.1, sx)) * step(gy, 4.0) + (1.0 - smoothstep(0.3, 1.1, sy)) * step(gx, 4.0);
    light += view.brightness * (0.05 * on_line + 0.10 * tick.min(1.0));
    light
}

/// GROUND plus that much ICE, as a 0x00RRGGBB pixel. The sum is made
/// straight on the stored values, as the reference does (and as the
/// graphics card does, writing to an ordinary non-sRGB screen picture).
pub fn colour(light: f32) -> u32 {
    let channel = |i: usize| ((GROUND[i] + ICE[i] * light).clamp(0.0, 1.0) * 255.0).round() as u32;
    (channel(0) << 16) | (channel(1) << 8) | channel(2)
}

// ---------------------------------------------------------------------------
// The screensaver
// ---------------------------------------------------------------------------

/// What was found on disk: each of the two files, or why it is not there.
#[derive(Clone, Copy, Default)]
pub struct Data {
    pub heights: Option<&'static [i16]>,
    pub heights_missing: Option<&'static str>,
    pub photo: Option<&'static [u8]>,
    pub photo_missing: Option<&'static str>,
    /// The lander's frames, when the settings fly it and the file is there.
    pub lander: Option<&'static lander::Frames>,
    /// Its live 3D model, likewise (without it, the still frame is shown).
    pub lander_mesh: Option<&'static lander::Mesh>,
}

/// The lines of a "file missing" note, in the language in use: what is
/// missing and what is shown instead, the file that was looked for and
/// where, and why it could not be had. The usual reason, not found, is
/// worded in the language too; any other (a read error, a wrong size) is
/// shown as Windows or the loader gave it.
fn note_lines(headline: &str, file: &str, why: &str) -> Vec<String> {
    let folder = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".to_string());
    let why = if why == format!("{file} not found") {
        i18n::fill(i18n::tr("LunarOrbit.note.not_found", "{file} not found"), &[("file", file)])
    } else {
        why.to_string()
    };
    vec![
        headline.to_string(),
        String::new(),
        i18n::fill(i18n::tr("LunarOrbit.note.looked_for", "Looked for {file}"), &[("file", file)]),
        i18n::fill(i18n::tr("LunarOrbit.note.where", "beside the screensaver and in {folder}"), &[("folder", &format!("{folder}\\RetroSaver"))]),
        String::new(),
        why,
    ]
}

/// Does this saver's settings ever show the photo? Only then is its file
/// loaded, or its absence worth a note.
fn photo_wanted(settings: &Settings) -> bool {
    settings.get(cfg::CROSSFADE) != 0 || settings.get(cfg::PHOTO_MIX) > 0
}

pub struct Lunar {
    w: i32,
    h: i32,
    settings: Settings,
    /// Screen pixels per point on this monitor (1.25 at 125%).
    pixels_per_point: f32,
    /// Texels travelled since the start, kept within one lap.
    run: f32,
    /// Seconds since the start: the crossfade's clock, and the note's drift.
    age: f32,
    heights: Option<&'static [i16]>,
    /// `None` when there is none, or when the settings never show it.
    photo: Option<&'static [u8]>,
    /// A note saying what is missing, already set in letters, when
    /// something the settings ask for is missing.
    note: Option<text::Note>,
    /// On a real window (full screen or the development window), where the
    /// graphics card will draw: the host says so by telling the saver its
    /// monitor's scaling, which it never does for the preview pane.
    on_window: bool,
    /// Made the first time a frame is wanted on a window.
    gpu: Option<gpu::Gpu>,
    /// The graphics card has failed once; do not try it again.
    refused: bool,
    /// The lander's frames, if it flies.
    lander: Option<&'static lander::Frames>,
    /// Its live 3D model, if it flies and the file is there.
    lander_mesh: Option<&'static lander::Mesh>,
    /// This monitor's own seed, so its lander takes its own path.
    seed: u64,
}

impl Lunar {
    pub fn new(w: i32, h: i32, settings: &Settings, seed: u64) -> Lunar {
        let mut data = Data::default();
        match strip() {
            Ok(heights) => data.heights = Some(heights),
            Err(why) => data.heights_missing = Some(why),
        }
        if photo_wanted(settings) {
            match photo() {
                Ok(photo) => data.photo = Some(photo),
                Err(why) => data.photo_missing = Some(why),
            }
        }
        if settings.get(cfg::LANDER) != 0 {
            data.lander = lander::frames();
            data.lander_mesh = lander::mesh();
        }
        Lunar::with_data(w, h, settings, seed, data)
    }

    /// For tests and the offscreen tools: any heights, or none, and no
    /// photo.
    pub fn with_heights(
        w: i32,
        h: i32,
        settings: &Settings,
        seed: u64,
        heights: Option<&'static [i16]>,
        missing: Option<&'static str>,
    ) -> Lunar {
        Lunar::with_data(w, h, settings, seed, Data { heights, heights_missing: missing, ..Data::default() })
    }

    /// For tests and the offscreen tools: exactly this data.
    pub fn with_data(w: i32, h: i32, settings: &Settings, seed: u64, data: Data) -> Lunar {
        // Each launch, and each monitor, starts over a different stretch
        // of the Moon. At 100% a lap takes 23 minutes, so the same ground
        // does not come round on any monitor for that long.
        let run = Rng::new(seed).unit() * STRIP_H as f32;
        // Without heights there is no map, photo or not, so that is the
        // note; otherwise, a photo the settings ask for and cannot have.
        let note = if let Some(why) = data.heights_missing {
            Some(note_lines(i18n::tr("LunarOrbit.note.no_heights", "No lunar elevation data - showing the grid only"), DATA_FILE, why))
        } else if let (true, None, Some(why)) = (photo_wanted(settings), data.photo, data.photo_missing) {
            Some(note_lines(i18n::tr("LunarOrbit.note.no_photo", "No lunar photographs - showing the contours only"), PHOTO_FILE, why))
        } else {
            None
        };
        Lunar {
            w,
            h,
            settings: settings.clone(),
            pixels_per_point: 1.0,
            run,
            age: 0.0,
            heights: data.heights,
            photo: if photo_wanted(settings) { data.photo } else { None },
            note: note.map(|lines| text::Note::new(&lines, w, h)),
            on_window: false,
            gpu: None,
            refused: false,
            lander: if settings.get(cfg::LANDER) != 0 { data.lander } else { None },
            lander_mesh: if settings.get(cfg::LANDER) != 0 { data.lander_mesh } else { None },
            seed,
        }
    }

    /// Contours (0) to photo (1) at this moment: the crossfade's clock, or
    /// the mix set by hand. 0 whenever there is no photo to show.
    pub fn mix(&self) -> f32 {
        if self.photo.is_none() {
            return 0.0;
        }
        if self.settings.get(cfg::CROSSFADE) != 0 {
            cycle_mix(self.age, self.settings.get(cfg::HOLD) as f32, self.settings.get(cfg::FADE) as f32)
        } else {
            self.settings.get(cfg::PHOTO_MIX) as f32 / 100.0
        }
    }

    /// This frame's view, from the settings and this monitor's size and
    /// scaling.
    pub fn view(&self) -> View {
        let direction = self.settings.get(cfg::DIRECTION);
        let across_pixels = if direction == direction::LEFT || direction == direction::RIGHT { self.h } else { self.w };
        let zoom = zoom_for(self.settings.get(cfg::ZOOM) as f32 / 10.0, across_pixels as f32 / self.pixels_per_point);
        View {
            w: self.w,
            h: self.h,
            zoom,
            scale: zoom * self.pixels_per_point,
            run: self.run,
            direction,
            interval: interval_for(zoom),
            brightness: self.settings.get(cfg::BRIGHTNESS) as f32 / 100.0,
            mix: self.mix(),
        }
    }

    /// Where the lander is now, if it is flying.
    pub fn lander_pose(&self) -> Option<lander::Pose> {
        let frames = self.lander?;
        let direction = self.settings.get(cfg::DIRECTION);
        // Timed to the crossfade, so it flies over the photographs, when
        // there is a crossfade to time it to.
        let crossfade = (self.photo.is_some() && self.settings.get(cfg::CROSSFADE) != 0).then(|| (self.settings.get(cfg::HOLD) as f32, self.settings.get(cfg::FADE) as f32));
        let flights = lander::flights(self.settings.get(cfg::LANDER_MINUTES), crossfade);
        lander::pose(self.age, self.w, self.h, direction, flights, frames.count, self.seed)
    }

    /// Where the note's top left corner is now: it wanders slowly about
    /// the screen so that it never burns in.
    fn note_at(&self) -> Option<(&text::Note, i32, i32)> {
        let note = self.note.as_ref()?;
        let (left, top) = note.place(self.w, self.h, self.age);
        Some((note, left, top))
    }
}

/// The note's colour: ice blue at 0.55, far brighter than any line.
const NOTE_LIGHT: f32 = 0.55;

impl Saver for Lunar {
    fn width(&self) -> i32 {
        self.w
    }
    fn height(&self) -> i32 {
        self.h
    }

    fn step(&mut self, dt: f32) {
        let speed = self.settings.get(cfg::SPEED) as f32 / 100.0;
        // Kept within one lap: the strip, the grid (72 lines round) and the
        // ticks all repeat every 5760 texels, so nothing jumps, and the
        // number stays small enough for a float to hold fractions of a
        // pixel.
        self.run = (self.run + dt * TEXELS_PER_SECOND * speed).rem_euclid(STRIP_H as f32);
        self.age += dt;
    }

    fn render(&self, out: &mut [u32]) {
        // On a window whose graphics card has not been tried yet, the host
        // asks for one frame on the processor as the window opens (it
        // cannot know the card will take over 40 ms later). Drawing the
        // map here costs 45 to 50 ms at 5120 x 1440 for a frame that is
        // replaced at once, so put up the plain ground instead. The preview
        // pane, the "heights missing" screen, and a card that has failed
        // all still get the real picture below.
        if self.on_window && self.heights.is_some() && self.gpu.is_none() && !self.refused {
            out.fill(colour(0.0));
            return;
        }
        let view = self.view();
        let (heights, photo) = (self.heights, self.photo);
        // Split the rows among the processor's cores. Each pixel stands
        // alone, so the bands need nothing from one another.
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 32);
        let rows_each = (self.h as usize).div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            for (band, chunk) in out.chunks_mut(rows_each * self.w as usize).enumerate() {
                scope.spawn(move || {
                    for (i, pixel) in chunk.iter_mut().enumerate() {
                        let x = (i % view.w as usize) as f32 + 0.5;
                        let y = (band * rows_each + i / view.w as usize) as f32 + 0.5;
                        *pixel = colour(shade(&view, heights, photo, x, y));
                    }
                });
            }
        });
        // The lander over the map, and the note over everything.
        if let (Some(frames), Some(pose)) = (self.lander, self.lander_pose()) {
            lander::draw(out, self.w, self.h, frames, pose, view.mix);
        }
        if let Some((note, left, top)) = self.note_at() {
            note.blit(out, self.w, self.h, left, top, colour(NOTE_LIGHT), colour(0.0));
        }
    }

    fn screen_scale(&mut self, pixels_per_point: f32) {
        self.pixels_per_point = pixels_per_point.max(0.5);
        self.on_window = true;
    }

    fn present(&mut self, window: isize, _pixel: i32) -> bool {
        // Without heights there is only the grid and a note to draw, which
        // the processor does well enough; with them, the graphics card.
        let Some(heights) = self.heights else { return false };
        if self.refused {
            return false;
        }
        let view = self.view();
        let note_at = self.note_at().map(|(_, left, top)| (left, top));
        let pose = self.lander_pose();
        let drawn = match &mut self.gpu {
            Some(gpu) => gpu.draw(&view, note_at, pose),
            None => gpu::Gpu::for_window(window, self.w, self.h, heights, self.photo, self.note.as_ref(), self.lander, self.lander_mesh).and_then(|mut gpu| {
                let drawn = gpu.draw(&view, note_at, pose);
                self.gpu = Some(gpu);
                drawn
            }),
        };
        if let Err(why) = drawn {
            // Give up on the graphics card for the life of this scene and
            // leave a note saying why: a screensaver has no window to
            // complain in.
            self.refused = true;
            self.gpu = None;
            note_failure(&why);
            return false;
        }
        true
    }
}

/// Append a line to `C:\ProgramData\RetroSaver\lunar-gpu.log` saying why
/// the graphics card was given up on. Failing to write it is ignored.
fn note_failure(why: &str) {
    use std::io::Write;
    let folder = std::env::var_os("ProgramData").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\ProgramData".into());
    let folder = folder.join("RetroSaver");
    let _ = std::fs::create_dir_all(&folder);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(folder.join("lunar-gpu.log")) {
        let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(file, "{seconds} (seconds since 1970) graphics card not used: {why}");
    }
}

// ---------------------------------------------------------------------------
// Offscreen tools (examples/lunar_check.rs)
// ---------------------------------------------------------------------------

/// The heights, for the offscreen tools, or why there are none.
pub fn heights() -> Result<&'static [i16], &'static str> {
    strip()
}

/// For the offscreen tools, which run from target\ where the data is not:
/// read the heights and the photo from this folder instead of looking for
/// them. Must come before anything else asks for them; afterwards it
/// changes nothing.
pub fn use_data_folder(folder: &std::path::Path) {
    let read = |name: &str| {
        let path = folder.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let _ = STRIP.set(read(DATA_FILE).and_then(|bytes| parse_strip(&bytes)));
    let _ = PHOTO.set(read(PHOTO_FILE).and_then(parse_photo));
}

/// A saver for the offscreen tools: the real data, this size and scaling,
/// `seconds` into the crossfade.
fn offscreen_saver(w: i32, h: i32, settings: &Settings, pixels_per_point: f32, seconds: f32) -> Result<Lunar, String> {
    let heights = strip().map_err(str::to_string)?;
    let photo = if photo_wanted(settings) { Some(photo().map_err(str::to_string)?) } else { None };
    let flies = settings.get(cfg::LANDER) != 0;
    let (lander, lander_mesh) = if flies { (lander::frames(), lander::mesh()) } else { (None, None) };
    let mut saver = Lunar::with_data(w, h, settings, 1, Data { heights: Some(heights), photo, lander, lander_mesh, ..Data::default() });
    saver.screen_scale(pixels_per_point);
    // The scaling of a monitor, but no window: the processor's picture is
    // the reference here, so it must be drawn in full.
    saver.on_window = false;
    saver.age = seconds;
    Ok(saver)
}

/// Draw the same instant both ways, on the processor and on the graphics
/// card (into a hidden picture), at `w` x `h` pixels with the given
/// settings, the ground `run` texels along and `seconds` into the
/// crossfade. Returns (processor's, graphics card's) pixels and the mix.
pub fn both_ways(w: i32, h: i32, settings: &Settings, run: f32, seconds: f32, pixels_per_point: f32) -> Result<(Vec<u32>, Vec<u32>, f32), String> {
    let mut saver = offscreen_saver(w, h, settings, pixels_per_point, seconds)?;
    saver.run = run;
    let view = saver.view();
    let mut by_processor = vec![0u32; (w * h) as usize];
    saver.render(&mut by_processor);
    let mut card = gpu::Gpu::offscreen(w, h, saver.heights.unwrap_or_default(), saver.photo, None, saver.lander, saver.lander_mesh)?;
    card.draw(&view, None, saver.lander_pose())?;
    Ok((by_processor, card.read_back()?, view.mix))
}

/// How long one frame takes, in milliseconds, at `w` x `h` pixels: on the
/// graphics card (drawn `frames` times into a hidden picture, the clock
/// stopped only once the last picture has been read back, which is the one
/// way to be sure the card has finished), and on the processor (one frame,
/// all cores). `seconds` into the crossfade, so the photo can be timed
/// too.
pub fn frame_ms(w: i32, h: i32, settings: &Settings, frames: u32, seconds: f32, pixels_per_point: f32) -> Result<(f64, f64), String> {
    let mut saver = offscreen_saver(w, h, settings, pixels_per_point, seconds)?;
    let mut card = gpu::Gpu::offscreen(w, h, saver.heights.unwrap_or_default(), saver.photo, None, saver.lander, saver.lander_mesh)?;
    // The first frame is not typical (the shader is warmed up, the
    // picture made); draw it and wait for it before starting the clock.
    card.draw(&saver.view(), None, saver.lander_pose())?;
    card.read_back()?;
    let started = std::time::Instant::now();
    for _ in 0..frames {
        saver.step(1.0 / 25.0);
        card.draw(&saver.view(), None, saver.lander_pose())?;
    }
    card.read_back()?;
    let on_card = started.elapsed().as_secs_f64() * 1e3 / frames.max(1) as f64;

    let mut out = vec![0u32; (w * h) as usize];
    let started = std::time::Instant::now();
    saver.render(&mut out);
    let on_processor = started.elapsed().as_secs_f64() * 1e3;
    Ok((on_card, on_processor))
}

// ---------------------------------------------------------------------------
// The one thing this saver ever writes on screen: that a data file is
// missing. Set in a Windows font, so it can be in any language.
// ---------------------------------------------------------------------------

mod text {
    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, GetTextExtentPoint32W, SelectObject,
        SetBkMode, SetTextColor, TextOutW, ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLIP_DEFAULT_PRECIS,
        DEFAULT_CHARSET, DIB_RGB_COLORS, FF_DONTCARE, FW_NORMAL, OUT_TT_PRECIS, TRANSPARENT,
    };
    use windows_sys::Win32::Foundation::SIZE;

    use crate::{i18n, wide};

    /// The typeface for a language. Consolas, a monospace face that keeps
    /// the instrument-panel look of the old bitmap note, has Latin and
    /// Cyrillic; Chinese, Japanese and Korean each get the Windows face made
    /// for them (Consolas has none of their characters).
    fn face(code: &str) -> &'static str {
        match code {
            "zh-Hans" => "Microsoft YaHei UI",
            "ja" => "Yu Gothic UI",
            "ko" => "Malgun Gothic",
            _ => "Consolas",
        }
    }

    /// Lines of text set once into a stencil `w` x `h` pixels: how much
    /// ink covers each pixel, 0 to 255 (the letters' edges are smoothed).
    /// Laid on a frame by the processor (`blit`) or sent to the graphics
    /// card as a texture.
    pub struct Note {
        pub w: i32,
        pub h: i32,
        pub mask: Vec<u8>,
    }

    impl Note {
        /// Set `lines` for a screen `screen_w` x `screen_h`: letters about
        /// 1/30 of the screen's height, smaller if the longest line would
        /// not otherwise fit across.
        pub fn new(lines: &[String], screen_w: i32, screen_h: i32) -> Note {
            let face = wide(face(i18n::code()));
            let mut size = (screen_h / 30).clamp(11, 56);
            // SAFETY: every GDI object made here is selected out and
            // deleted before returning; the pixel buffer is read only
            // while the bitmap that owns it is alive.
            unsafe {
                let dc = CreateCompatibleDC(std::ptr::null_mut());
                let font_of = |size: i32| {
                    CreateFontW(
                        -size, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_TT_PRECIS as u32,
                        CLIP_DEFAULT_PRECIS as u32, ANTIALIASED_QUALITY as u32, FF_DONTCARE as u32, face.as_ptr(),
                    )
                };
                let measure = |dc, line: &str| {
                    let text: Vec<u16> = line.encode_utf16().collect();
                    let mut extent = SIZE { cx: 0, cy: 0 };
                    GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut extent);
                    extent.cx
                };
                // Find a size at which the widest line fits, with a margin.
                let mut font = font_of(size);
                let mut old = SelectObject(dc, font);
                loop {
                    let widest = lines.iter().map(|l| measure(dc, l)).max().unwrap_or(0);
                    let room = (screen_w - size * 2).max(1);
                    if widest <= room || size <= 8 {
                        break;
                    }
                    size = (size * room / widest.max(1)).clamp(8, size - 1);
                    SelectObject(dc, old);
                    DeleteObject(font);
                    font = font_of(size);
                    old = SelectObject(dc, font);
                }
                let line_h = size * 3 / 2;
                // A margin round the text: the note's dark panel covers
                // it too, so the letters never sit on the panel's edge.
                let pad = size * 2 / 3;
                let w = (lines.iter().map(|l| measure(dc, l)).max().unwrap_or(0) + pad * 2).max(1);
                let h = (lines.len() as i32 * line_h - (line_h - size) + pad * 2).max(1);

                // A black 32-bit picture to draw white letters into; how
                // white each pixel ends up is how much ink covers it.
                let mut info: BITMAPINFO = std::mem::zeroed();
                info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = w;
                info.bmiHeader.biHeight = -h; // rows top to bottom
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                info.bmiHeader.biCompression = BI_RGB as u32;
                let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
                let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
                let mut mask = vec![0u8; (w * h) as usize];
                if !bitmap.is_null() && !bits.is_null() {
                    let old_bitmap = SelectObject(dc, bitmap);
                    SetBkMode(dc, TRANSPARENT as i32);
                    SetTextColor(dc, 0x00FF_FFFF);
                    for (n, line) in lines.iter().enumerate() {
                        let text: Vec<u16> = line.encode_utf16().collect();
                        TextOutW(dc, pad, pad + n as i32 * line_h, text.as_ptr(), text.len() as i32);
                    }
                    let pixels = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
                    for (to, &from) in mask.iter_mut().zip(pixels) {
                        *to = ((from >> 8) & 0xFF) as u8; // green
                    }
                    SelectObject(dc, old_bitmap);
                    DeleteObject(bitmap);
                }
                SelectObject(dc, old);
                DeleteObject(font);
                DeleteDC(dc);
                Note { w, h, mask }
            }
        }

        /// Where the note's top left corner is `age` seconds in: wandering
        /// slowly about the screen, bouncing off its edges, so that it
        /// never burns in.
        pub fn place(&self, screen_w: i32, screen_h: i32, age: f32) -> (i32, i32) {
            // A triangle wave: 0 to `room` and back, at `speed` pixels a
            // second.
            let wander = |room: i32, speed: f32| {
                if room <= 0 {
                    return 0;
                }
                let t = (age * speed / room as f32 + 0.5).rem_euclid(2.0);
                ((if t > 1.0 { 2.0 - t } else { t }) * room as f32) as i32
            };
            (wander(screen_w - self.w, 9.0), wander(screen_h - self.h, 6.0))
        }

        /// Lay the note on a frame, its corner at (`left`, `top`): first a
        /// dark panel over the whole of it (`ground`, covering `PANEL` of
        /// whatever is behind, so contour lines do not run through the
        /// letters), then the letters in `colour`, each pixel as covered as
        /// the ink says. The shader does the same (`note` in shaders.hlsl).
        pub fn blit(&self, out: &mut [u32], screen_w: i32, screen_h: i32, left: i32, top: i32, colour: u32, ground: u32) {
            let blend = |under: u32, over: u32, amount: u32| {
                let mix = |shift: u32| {
                    let (a, b) = ((under >> shift) & 0xFF, (over >> shift) & 0xFF);
                    ((a * (255 - amount) + b * amount + 127) / 255) << shift
                };
                mix(16) | mix(8) | mix(0)
            };
            let panel = (PANEL * 255.0).round() as u32;
            for y in 0..self.h {
                let sy = top + y;
                if sy < 0 || sy >= screen_h {
                    continue;
                }
                for x in 0..self.w {
                    let sx = left + x;
                    if sx < 0 || sx >= screen_w {
                        continue;
                    }
                    let ink = self.mask[(y * self.w + x) as usize] as u32;
                    let pixel = &mut out[(sy * screen_w + sx) as usize];
                    *pixel = blend(blend(*pixel, ground, panel), colour, ink);
                }
            }
        }
    }

    /// How much of what is behind the note its panel hides: 0.85 leaves a
    /// faint ghost of the map, so the panel reads as part of the picture
    /// rather than a hole in it.
    pub const PANEL: f32 = 0.85;
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings::defaults(&DEFS, REGISTRY_KEY)
    }

    /// A made-up strip: a smooth slope across the track plus a ripple
    /// along it. Leaked so it lives as long as the real one would.
    fn test_strip() -> &'static [i16] {
        let mut v = vec![0i16; STRIP_W * STRIP_H];
        for y in 0..STRIP_H {
            for x in 0..STRIP_W {
                let along = (y as f32 / STRIP_H as f32 * std::f32::consts::TAU * 24.0).sin();
                v[y * STRIP_W + x] = ((x as f32 - 1120.0) * 4.0 + along * 2000.0) as i16;
            }
        }
        Box::leak(v.into_boxed_slice())
    }

    #[test]
    fn the_file_is_read_as_little_endian_and_its_size_is_checked() {
        let mut bytes = vec![0u8; STRIP_W * STRIP_H * 2];
        bytes[0] = 0x34;
        bytes[1] = 0x12;
        bytes[2] = 0xFF;
        bytes[3] = 0xFF;
        let heights = parse_strip(&bytes).unwrap();
        assert_eq!(heights[0], 0x1234);
        assert_eq!(heights[1], -1);
        assert!(parse_strip(&bytes[..100]).is_err());
    }

    #[test]
    fn the_spline_weights_sum_to_one_and_their_slopes_to_zero() {
        for k in 0..=10 {
            let t = k as f32 / 10.0;
            assert!((bspline(t).iter().sum::<f32>() - 1.0).abs() < 1e-6);
            assert!(bspline_slope(t).iter().sum::<f32>().abs() < 1e-6);
        }
    }

    #[test]
    fn the_slope_matches_the_height_it_comes_from() {
        let strip = test_strip();
        for &(tx, ty) in &[(100.3, 7.9), (1500.7, 4000.2), (2.0, -30.4)] {
            let (h, gx, gy) = height_at(strip, tx, ty);
            let e = 0.01;
            let gx_numeric = (height_at(strip, tx + e, ty).0 - h) / e;
            let gy_numeric = (height_at(strip, tx, ty + e).0 - h) / e;
            assert!((gx - gx_numeric).abs() < 0.5, "across: {gx} vs {gx_numeric}");
            assert!((gy - gy_numeric).abs() < 0.5, "along: {gy} vs {gy_numeric}");
        }
    }

    #[test]
    fn the_map_wraps_seamlessly_round_the_moon() {
        let strip = test_strip();
        let a = height_at(strip, 500.0, 3.25).0;
        let b = height_at(strip, 500.0, 3.25 + STRIP_H as f32).0;
        let c = height_at(strip, 500.0, 3.25 - STRIP_H as f32).0;
        assert!((a - b).abs() < 1e-2 && (a - c).abs() < 1e-2);
    }

    #[test]
    fn interval_follows_zoom() {
        assert_eq!(interval_for(0.9), 500.0);
        assert_eq!(interval_for(1.29), 500.0);
        assert_eq!(interval_for(1.3), 250.0);
        assert_eq!(interval_for(1.9), 250.0);
        assert_eq!(interval_for(3.4), 100.0);
        assert_eq!(interval_for(10.0), 100.0);
    }

    /// John's four monitors (physical pixels, scaling), measured 6 Dec 2026.
    const MONITORS: [(i32, i32, f32); 4] = [(5120, 1440, 1.25), (1280, 400, 1.0), (1024, 600, 1.0), (1080, 1920, 1.0)];

    #[test]
    fn no_monitor_ever_sees_the_edge_of_the_strip() {
        let strip = test_strip();
        for (w, h, scaling) in MONITORS {
            for dir in 0..4 {
                for zoom in [9, 19, 100] {
                    let mut s = settings();
                    s.set(cfg::DIRECTION, dir);
                    s.set(cfg::ZOOM, zoom);
                    let mut saver = Lunar::with_heights(w, h, &s, 7, Some(strip), None);
                    saver.screen_scale(scaling);
                    let view = saver.view();
                    // Every corner of the screen lands inside the strip,
                    // clear of the margin the spline needs.
                    for (px, py) in [(0.0, 0.0), (w as f32, 0.0), (0.0, h as f32), (w as f32, h as f32)] {
                        let (tx, _) = view.texel(px, py);
                        assert!(
                            (EDGE_MARGIN - 0.01..=STRIP_W as f32 - EDGE_MARGIN + 0.01).contains(&tx),
                            "{w}x{h} direction {dir} zoom {zoom}: corner at {tx}"
                        );
                    }
                    assert!(view.zoom >= ZOOM_FLOOR);
                }
            }
        }
    }

    #[test]
    fn the_zoom_is_raised_only_where_it_must_be() {
        // Main screen, ground moving down at the default 1.9: 4096 points
        // across needs 1.83, so 1.9 stands.
        assert!((zoom_for(1.9, 4096.0) - 1.9).abs() < 1e-6);
        // At 1.0 it is raised to just what covers the width.
        assert!((zoom_for(1.0, 4096.0) - 4096.0 / 2236.0).abs() < 1e-4);
        // Left or right on the main screen: 1152 points tall needs 0.52,
        // so the floor of 0.9 governs.
        assert_eq!(zoom_for(0.9, 1152.0), 0.9);
        // The portrait monitor, moving left or right: 1920 tall needs 0.86.
        assert_eq!(zoom_for(0.9, 1920.0), 0.9);
    }

    #[test]
    fn one_lap_takes_about_twenty_three_minutes_at_full_speed() {
        let minutes = STRIP_H as f32 / TEXELS_PER_SECOND / 60.0;
        assert!((22.5..23.5).contains(&minutes), "{minutes}");
    }

    #[test]
    fn the_ground_moves_the_way_the_setting_says() {
        let strip = test_strip();
        for (dir, dx, dy) in [(direction::DOWN, 0.0, 1.0), (direction::UP, 0.0, -1.0), (direction::LEFT, -1.0, 0.0), (direction::RIGHT, 1.0, 0.0)] {
            let mut s = settings();
            s.set(cfg::DIRECTION, dir);
            let mut saver = Lunar::with_heights(800, 600, &s, 3, Some(strip), None);
            // A spot on the ground under the screen's centre...
            let before = saver.view().texel(400.0, 300.0);
            saver.step(1.0);
            // ...is now this far along the screen in the expected direction.
            let view = saver.view();
            let moved = TEXELS_PER_SECOND * view.scale;
            let after = view.texel(400.0 + dx * moved, 300.0 + dy * moved);
            assert!((after.0 - before.0).abs() < 1e-2 && (after.1 - before.1).abs() < 1e-2, "direction {dir}");
        }
    }

    #[test]
    fn the_map_is_turned_never_mirrored() {
        // In the strip, north is smaller x and east is smaller y. Find
        // which way each points on screen, and check east is a quarter turn
        // clockwise from north (screen y runs down), as on any map seen
        // from above. A mirrored map would turn the other way.
        for (dir, north_on_screen) in [
            (direction::DOWN, (-1.0, 0.0)),
            (direction::UP, (-1.0, 0.0)),
            (direction::LEFT, (0.0, -1.0)),
            (direction::RIGHT, (0.0, -1.0)),
        ] {
            let mut s = settings();
            s.set(cfg::DIRECTION, dir);
            let v = Lunar::with_heights(800, 600, &s, 3, None, None).view();
            let at = |x: f32, y: f32| v.texel(x, y);
            let (c, right, down) = (at(400.0, 300.0), at(401.0, 300.0), at(400.0, 301.0));
            // Screen directions in which x and y of the strip fall.
            let north = (c.0 - right.0, c.0 - down.0);
            let east = (c.1 - right.1, c.1 - down.1);
            let turn = north.0 * east.1 - north.1 * east.0;
            assert!(turn > 0.0, "direction {dir} is mirrored");
            assert!(north.0 * north_on_screen.0 + north.1 * north_on_screen.1 > 0.0, "direction {dir}: north points {north:?}");
        }
    }

    #[test]
    fn missing_data_still_draws_the_grid_and_a_note() {
        let mut saver = Lunar::with_heights(640, 400, &settings(), 5, None, Some("lola_strip_2240x5760_i16.bin not found"));
        saver.step(0.5);
        let mut out = vec![0u32; 640 * 400];
        saver.render(&mut out);
        let ground = colour(0.0);
        let lit = out.iter().filter(|&&p| p != ground).count();
        // The grid and the words: something on screen, but mostly ground.
        assert!(lit > 2000 && lit < out.len() / 2, "{lit} lit");
        // The note's brightest colour is there.
        assert!(out.iter().any(|&p| p == colour(0.55)));
    }

    #[test]
    fn with_data_the_picture_has_contours_and_no_bright_floods() {
        let strip = test_strip();
        let saver = Lunar::with_heights(400, 300, &settings(), 9, Some(strip), None);
        let mut out = vec![0u32; 400 * 300];
        saver.render(&mut out);
        let ground = colour(0.0);
        // Contour lines are low-strength additions: nothing anywhere near
        // white, and plenty that is above the plain ground.
        let brightest = out.iter().map(|p| (p >> 8) & 0xFF).max().unwrap();
        assert!(brightest < 0x80, "brightest green {brightest:#x}");
        assert!(out.iter().filter(|&&p| p != ground).count() > out.len() / 10);
    }

    #[test]
    fn readouts_say_what_the_numbers_mean() {
        assert_eq!(zoom_words(19), "1.9x  1.00 km");
        assert_eq!(direction_words(0), "Down");
        assert_eq!(direction_words(3), "Right");
        assert_eq!(mix_words(0), "Contours");
        assert_eq!(mix_words(40), "40% both");
        assert_eq!(mix_words(100), "Photo");
    }

    /// The reference's own test of its crossfade, carried over.
    #[test]
    fn the_cycle_holds_fades_holds_and_fades_back() {
        let (h, f) = (40.0, 10.0);
        assert_eq!(cycle_mix(0.0, h, f), 0.0);
        assert_eq!(cycle_mix(39.9, h, f), 0.0);
        assert!((cycle_mix(45.0, h, f) - 0.5).abs() < 1e-6, "half way through the fade");
        assert_eq!(cycle_mix(50.0, h, f), 1.0);
        assert_eq!(cycle_mix(89.9, h, f), 1.0);
        assert!((cycle_mix(95.0, h, f) - 0.5).abs() < 1e-6);
        assert_eq!(cycle_mix(100.0, h, f), 0.0, "one period, back at the start");
        // Never outside 0..1, and never a jump between neighbouring moments.
        let mut last = cycle_mix(0.0, h, f);
        for i in 1..2000 {
            let v = cycle_mix(i as f32 * 0.1, h, f);
            assert!((0.0..=1.0).contains(&v));
            assert!((v - last).abs() < 0.05, "jumped at {}", i as f32 * 0.1);
            last = v;
        }
    }

    /// A made-up photo: mid-grey everywhere except one bright row along
    /// the track. Leaked so it lives as long as the real one would.
    fn test_photo() -> &'static [u8] {
        let mut v = vec![128u8; STRIP_W * STRIP_H];
        for y in 0..STRIP_H {
            v[y * STRIP_W + 1000] = 255;
        }
        Box::leak(v.into_boxed_slice())
    }

    fn with_photo(s: &Settings) -> Lunar {
        Lunar::with_data(400, 300, s, 9, Data { heights: Some(test_strip()), photo: Some(test_photo()), ..Data::default() })
    }

    #[test]
    fn the_mix_follows_the_clock_or_the_setting() {
        // Crossfade on (the default): the clock decides.
        let mut saver = with_photo(&settings());
        assert_eq!(saver.mix(), 0.0, "starts on the contours");
        saver.age = 45.0;
        assert!((saver.mix() - 0.5).abs() < 1e-6);
        saver.age = 60.0;
        assert_eq!(saver.mix(), 1.0);
        // The hold and fade settings are the clock's.
        let mut s = settings();
        s.set(cfg::HOLD, 2);
        s.set(cfg::FADE, 1);
        let mut saver = with_photo(&s);
        saver.age = 3.0;
        assert_eq!(saver.mix(), 1.0, "a 2 s hold and 1 s fade reach the photo at 3 s");
        // Crossfade off: the mix set by hand, and nothing else.
        let mut s = settings();
        s.set(cfg::CROSSFADE, 0);
        s.set(cfg::PHOTO_MIX, 30);
        let mut saver = with_photo(&s);
        saver.age = 60.0;
        assert!((saver.mix() - 0.3).abs() < 1e-6);
        // No photo: always the contours.
        let mut saver = Lunar::with_heights(400, 300, &settings(), 9, Some(test_strip()), None);
        saver.age = 60.0;
        assert_eq!(saver.mix(), 0.0);
    }

    #[test]
    fn the_photo_replaces_the_contours_at_full_mix() {
        let mut s = settings();
        s.set(cfg::CROSSFADE, 0);
        let photo = test_photo();
        let mut view = with_photo(&s).view();
        // A spot clear of the grid's lines and ticks.
        let (px, py) = (200.5, 150.5);
        let (tx, ty) = view.texel(px, py);
        let grid_only = shade(&view, None, None, px, py);
        view.mix = 1.0;
        let full = shade(&view, Some(test_strip()), Some(photo), px, py);
        // The photo alone, at 0.60, plus whatever grid is there; no
        // contours and no height tint.
        let expected = photo_at(photo, tx, ty) * 0.60 + grid_only;
        assert!((full - expected).abs() < 1e-5, "{full} vs {expected}");
        // Half way, both are there: neither the contours alone nor the photo
        // alone.
        view.mix = 0.0;
        let contours = shade(&view, Some(test_strip()), Some(photo), px, py);
        view.mix = 0.5;
        let both = shade(&view, Some(test_strip()), Some(photo), px, py);
        assert!((both - (contours + photo_at(photo, tx, ty) * 0.60)).abs() < 1e-5, "at 0.5 the photo lies under the contours, all of both");
    }

    #[test]
    fn the_photo_wraps_round_the_moon_and_reads_the_same_ground_as_the_heights() {
        let photo = test_photo();
        // The bright row is texel 1000 across: its centre is at 1000.5.
        assert!((photo_at(photo, 1000.5, 17.5) - 1.0).abs() < 1e-6);
        assert!((photo_at(photo, 1000.5, 17.5 + STRIP_H as f32) - 1.0).abs() < 1e-6);
        assert!((photo_at(photo, 1001.0, -3.0) - (255.0 + 128.0) / 2.0 / 255.0).abs() < 1e-3, "half way off the row, half bright");
    }

    #[test]
    fn a_missing_photo_is_noted_only_when_the_settings_would_show_it() {
        let data = Data { heights: Some(test_strip()), photo_missing: Some("wac_strip_2240x5760_u8.bin not found"), ..Data::default() };
        let note_lit = |s: &Settings| {
            let saver = Lunar::with_data(640, 400, s, 5, data);
            let mut out = vec![0u32; 640 * 400];
            saver.render(&mut out);
            (saver.mix(), out.iter().filter(|&&p| p == colour(NOTE_LIGHT)).count())
        };
        // Crossfade on: the photo is wanted and missing. Contours only, and
        // a note.
        let (mix, lit) = note_lit(&settings());
        assert_eq!(mix, 0.0);
        assert!(lit > 500, "{lit} note pixels");
        // Crossfade off and the mix at 0: the photo was never wanted, so
        // there is nothing to say.
        let mut s = settings();
        s.set(cfg::CROSSFADE, 0);
        assert_eq!(note_lit(&s).1, 0);
    }

    #[test]
    fn the_help_page_matches_the_settings() {
        // English: every setting has a heading, named exactly as in the
        // dialog and in the dialog's order, with its real range and default.
        let expected = [
            "10% to 400%, default 100%",
            "0.9 to 10, default 1.9",
            "Down, Up, Left or Right, default Down",
            "20% to 300%, default 100%",
            "Contours to Photo, default Contours",
            "on or off, default on",
            "2 to 120 seconds, default 40",
            "1 to 40 seconds, default 10",
            "on or off, default on",
            "1 to 20 minutes, default 3",
        ];
        let english = i18n::tr_in("en", HELP_KEY, "");
        let headings: Vec<&str> = english.lines().filter_map(|l| l.strip_prefix("## ")).filter(|h| h.contains(" | ")).collect();
        assert_eq!(headings.len(), DEFS.len(), "a setting without help, or help without a setting");
        for ((heading, range), def) in headings.iter().zip(expected).zip(DEFS.iter()) {
            assert_eq!(*heading, format!("{} | {range}", def.label), "heading out of date or out of order");
            // The English catalog's label is the code's.
            assert_eq!(i18n::tr_in("en", &format!("LunarOrbit.label.{}", def.key), ""), def.label);
        }
        // And the numbers in those lines are the table's.
        let zoom = &DEFS[cfg::ZOOM];
        assert_eq!((zoom.min, zoom.max, zoom.default), (9, 100, 19));
        for (index, min, max, default) in [(cfg::SPEED, 10, 400, 100), (cfg::BRIGHTNESS, 20, 300, 100), (cfg::HOLD, 2, 120, 40), (cfg::FADE, 1, 40, 10)] {
            let d = &DEFS[index];
            assert_eq!((d.min, d.max, d.default), (min, max, default), "{}", d.key);
        }
        assert_eq!(DEFS[cfg::CROSSFADE].default, 1);
        assert_eq!((DEFS[cfg::PHOTO_MIX].default, DEFS[cfg::DIRECTION].default), (0, 0));
        // The lap time it quotes.
        let lap_minutes = STRIP_H as f32 / TEXELS_PER_SECOND / 60.0;
        assert_eq!(lap_minutes.round(), 23.0);
    }

    /// The numbers in a piece of text, whatever its decimal mark: "0,9 à
    /// 10" and "0.9 to 10" both give [0.9, 10].
    fn numbers(text: &str) -> Vec<f32> {
        let mut out = Vec::new();
        let mut current = String::new();
        for c in text.chars().chain([' ']) {
            if c.is_ascii_digit() || ((c == '.' || c == ',') && current.chars().last().is_some_and(|l| l.is_ascii_digit())) {
                current.push(if c == ',' { '.' } else { c });
            } else if !current.is_empty() {
                if let Ok(n) = current.trim_end_matches('.').parse() {
                    out.push(n);
                }
                current.clear();
            }
        }
        out
    }

    #[test]
    fn every_languages_help_page_matches_its_own_dialog() {
        let english = i18n::tr_in("en", HELP_KEY, "");
        let english_details: Vec<&str> = english.lines().filter_map(|l| l.strip_prefix("## ")).filter_map(|h| h.split_once(" | ")).map(|(_, d)| d).collect();
        let kinds = |page: &str| -> Vec<char> {
            page.lines().filter(|l| !l.trim().is_empty()).map(|l| if l.starts_with("## ") { 'h' } else if l.starts_with("# ") { 't' } else if l.starts_with("- ") { 'b' } else { 'p' }).collect()
        };
        for &(code, _, _) in &i18n::LANGUAGES {
            let page = i18n::tr_in(code, HELP_KEY, "");
            let headings: Vec<(&str, &str)> = page.lines().filter_map(|l| l.strip_prefix("## ")).filter_map(|h| h.split_once(" | ")).collect();
            assert_eq!(headings.len(), DEFS.len(), "{code}: a setting without a heading, or the other way round");
            for (((name, detail), def), english_detail) in headings.iter().zip(DEFS.iter()).zip(&english_details) {
                // Named exactly as the dialog names it in that language...
                let label = i18n::tr_in(code, &format!("LunarOrbit.label.{}", def.key), def.label);
                assert_eq!(*name, label, "{code}: the heading for {} is not its label", def.key);
                // ...with the same range and default as English.
                assert_eq!(numbers(detail), numbers(english_detail), "{code}: the range for {} differs from English", def.key);
            }
            // The same shape of page: title, headings, bullets, paragraphs
            // in the same order.
            assert_eq!(kinds(page), kinds(english), "{code}: the help page's structure differs from English");
            // The credits survive translation word for word.
            for credit in ["NASA / GSFC / LOLA Science Team", "NASA / GSFC / Arizona State University", DATA_FILE, PHOTO_FILE] {
                assert!(page.contains(credit), "{code}: help page lacks {credit:?}");
            }
            for credit in ["NASA / GSFC / LOLA Science Team", "NASA / GSFC / Arizona State University"] {
                assert!(i18n::tr_in(code, CREDIT_KEY, "").contains(credit), "{code}: dialog credit lacks {credit:?}");
            }
        }
    }

    #[test]
    fn a_window_waits_for_the_card_and_the_preview_does_not() {
        let ground = colour(0.0);
        let mut out = vec![0u32; 400 * 300];
        // The preview pane: never told a scaling, so the map is drawn.
        let preview = Lunar::with_heights(400, 300, &settings(), 9, Some(test_strip()), None);
        preview.render(&mut out);
        assert!(out.iter().any(|&p| p != ground), "the preview draws the map");
        // A real window before its card has been tried: the plain ground.
        let mut window = Lunar::with_heights(400, 300, &settings(), 9, Some(test_strip()), None);
        window.screen_scale(1.25);
        window.render(&mut out);
        assert!(out.iter().all(|&p| p == ground), "a window shows the ground until the card draws");
        // Once the card has failed, the processor draws the map for real.
        window.refused = true;
        window.render(&mut out);
        assert!(out.iter().any(|&p| p != ground), "the fallback draws the map");
        // With no heights there is no card to wait for: the grid and note.
        let mut missing = Lunar::with_heights(400, 300, &settings(), 9, None, Some("not found"));
        missing.screen_scale(1.0);
        missing.render(&mut out);
        assert!(out.iter().any(|&p| p != ground), "the missing-data screen draws at once");
    }

    #[test]
    fn the_note_stays_on_screen_as_it_wanders() {
        let lines = vec!["NO LUNAR PHOTO IMAGERY - SHOWING CONTOURS ONLY".to_string(), format!("LOOKED FOR {PHOTO_FILE}")];
        for (w, h) in [(5120, 1440), (1280, 400), (1080, 1920), (456, 336)] {
            let note = text::Note::new(&lines, w, h);
            assert!(note.w <= w && note.h <= h, "{w}x{h}: note {}x{}", note.w, note.h);
            for k in 0..500 {
                let (left, top) = note.place(w, h, k as f32 * 7.3);
                assert!(left >= 0 && top >= 0 && left + note.w <= w && top + note.h <= h, "{w}x{h} at {k}");
            }
        }
    }
}
