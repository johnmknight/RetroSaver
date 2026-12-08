//! The lander that flies over Lunar Orbit now and then.
//!
//! It is John's own model, pre-rendered in Blender by
//! `scripts/render-lander.py`, twice: textured (the photo view's lander) and
//! as a blueprint drawing (the contour view's). Both passes share one
//! camera, so the picture and its drawing line up pixel for pixel, and the
//! lander fades between them on the same clock as the map fades between the
//! photographs and the contours.
//!
//! It is a foreground object, not drawn to the map's scale (at a kilometre
//! a point a 16-metre lander would be far smaller than a pixel): about a
//! quarter of the screen tall, crossing the screen against the way the
//! ground moves (overtaking us, below us) in under a minute.
//!
//! It can be a still (one frame) or a sweep: a small turn, 15 degrees in
//! 16 frames a degree apart, which it eases through and back while crossing the middle half of the screen,
//! blending the two nearest frames each screen frame, so it turns smoothly
//! like video. A full turn in 16 steps of 22.5 degrees came first: blended,
//! the views were too far apart and drew a double image (John: "ghost
//! images"); stepped, it looked "like bad animation". Small steps fix both.
//!
//! The frames ship as `lander_frames.bin` beside the .scr or in
//! C:\ProgramData\RetroSaver, like the other data. Without it there is
//! simply no lander; nothing else changes.

use std::sync::OnceLock;

use super::{direction, GROUND, ICE};

/// The frames file, found by `sound::locate`.
pub const LANDER_FILE: &str = "lander_frames.bin";

/// How long one flyover takes, in seconds.
pub const FLIGHT_SECONDS: f32 = 50.0;
/// The heading the model was rendered and exported at (`HEADING` in
/// render-lander.py): the mesh's vertices are already turned by it, so the
/// lander's own axes are found by turning back.
const MODEL_HEADING_DEGREES: f32 = 60.0;
/// The moves of a flyover all happen between these times into it, while
/// the lander is well onto the screen.
const MOVES_FROM: f32 = 8.0;
const MOVES_TO: f32 = 43.0;
/// The share of a move spent accelerating, and again braking: the rest it
/// coasts. Thrusters fire only in those two parts, as a real one would.
const BURN: f32 = 0.2;
/// How far the moves may take it from the still's attitude and its path.
const MAX_YAW: f32 = 40.0 * std::f32::consts::PI / 180.0;
const MAX_TILT: f32 = 9.0 * std::f32::consts::PI / 180.0;
/// In lander sizes: across its path either way; along it, ahead only (so
/// it still leaves the screen on time).
const MAX_LATERAL: f32 = 0.5;
const MAX_AHEAD: f32 = 0.6;
/// How far it may sink toward the surface over a flyover, as a share of
/// its starting distance from the camera: seen from above, lower is
/// farther away, so smaller, as one over the distance. 2.0 is 200% farther
/// (John: "much more altitude loss, like 200%"), a third of its size.
const MAX_DESCENT: f32 = 2.0;

/// A descent, as orbital mechanics has it: a lander still moving at
/// orbital speed lowers its orbit with two burns, both RETROGRADE (the
/// engine pointing the way it travels, so up the screen when the ground
/// moves down): the first drops it, and it sinks; the second, at the low
/// point, settles it into the lower orbit (a Hohmann transfer). It turns
/// engine-first before the first, stays so through the sink, and turns
/// back upright after the second. (A first version turned upright and
/// fired straight down to stop sinking: a hover, not an orbit. John: "the
/// engines should fire towards the top of the screen".) Seconds from the
/// descent's start.
const DESCENT_LENGTH: f32 = 12.2;
/// Turning engine-first, on the side jets.
const TIP_OUT: (f32, f32) = (0.0, 2.5);
/// The first retro burn, on the main engine: dropping the orbit.
const RETRO: (f32, f32) = (2.7, 5.2);
/// Slowing: dropping back along its path, mostly during the burn.
const SLOWING: (f32, f32) = (2.7, 7.0);
/// Sinking.
const SINKING: (f32, f32) = (3.2, 9.0);
/// The second retro burn, at the low point: settling into the lower orbit.
const SETTLE: (f32, f32) = (8.0, 9.2);
/// Turning back upright, on the side jets.
const TIP_BACK: (f32, f32) = (9.4, 11.9);
/// The camera's elevation: the still and the live model are seen from 55
/// degrees above the horizon, from the south (`ELEVATION` in
/// render-lander.py).
const CAMERA_ELEVATION_DEGREES: f32 = 55.0;

/// How the lander turns to point its engine for a descent's burns: so that
/// the engine's axis lies flat in the picture, pointing the way it travels
/// on the screen (to the TOP of the screen when the ground moves down:
/// against the ground's apparent motion). Pitch about the world's x and
/// roll about its y, in degrees, for each way the ground can move.
///
/// Up the screen, in the world, is north and upward (the camera looks
/// down at 55 degrees): pointing the engine there is a pitch of 90 + 35.
/// A first version tipped 70 degrees toward north, which pointed the
/// engine mostly into the screen, away from the camera: the bell and its
/// exhaust hid behind the lander, and its dome, at the bottom, read as an
/// engine pointing down (John: "the engines should point towards the TOP
/// of the screen").
fn tip_for(ground_moves: u32) -> (f32, f32) {
    let e = CAMERA_ELEVATION_DEGREES;
    match ground_moves {
        direction::UP => (-e, 0.0),
        direction::LEFT => (0.0, -90.0),
        direction::RIGHT => (0.0, 90.0),
        _ => (180.0 - e, 0.0),
    }
}

/// How big it looks at `height` (0 or below, in starting distances).
fn height_scale(height: f32) -> f32 {
    1.0 / (1.0 - height)
}
/// The most moves in one flyover, the last of them the return home.
const MAX_MOVES: usize = 8;
/// The lander's square, as a share of the screen's shorter side. The render
/// frames the lander to fill about 92% of its square, so this makes it
/// about a quarter of the screen tall (on a 1440-pixel-high screen, about
/// 330 pixels; the frame is rendered at 512, so it is only ever shrunk).
pub const SCREEN_SHARE: f32 = 0.27;
/// How strongly the blueprint drawing's lines add their ice blue, and how
/// much of the map its body hides (ink on a chart).
const LINE_LIGHT: f32 = 0.6;
const BODY_SHADE: f32 = 0.75;

/// The pre-rendered lander: `count` frames of `size` x `size`.
pub struct Frames {
    pub size: usize,
    pub count: usize,
    /// RGBA, premultiplied by alpha, every frame one after another, rows
    /// top to bottom.
    pub textured: Vec<u8>,
    /// The blueprint's line coverage, 0 to 255, in the same layout.
    pub lines: Vec<u8>,
}

/// Read the frames file (see render-lander.py for its layout).
pub fn parse(bytes: &[u8]) -> Result<Frames, String> {
    let bad = |why: &str| Err(format!("{LANDER_FILE}: {why}"));
    if bytes.len() < 12 || &bytes[..4] != b"LND1" {
        return bad("not a lander frames file");
    }
    let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize;
    let (size, count) = (word(4), word(8));
    if !(16..=2048).contains(&size) || !(1..=256).contains(&count) {
        return bad("implausible size or frame count");
    }
    let per = size * size;
    if bytes.len() != 12 + count * per * 5 {
        return bad("wrong length");
    }
    let mut textured = Vec::with_capacity(count * per * 4);
    let mut lines = Vec::with_capacity(count * per);
    for frame in 0..count {
        let start = 12 + frame * per * 5;
        textured.extend_from_slice(&bytes[start..start + per * 4]);
        lines.extend_from_slice(&bytes[start + per * 4..start + per * 5]);
    }
    Ok(Frames { size, count, textured, lines })
}

static FRAMES: OnceLock<Option<Frames>> = OnceLock::new();

/// The frames, loaded the first time they are wanted, or `None` if the
/// file is not there (or is not right).
pub fn frames() -> Option<&'static Frames> {
    FRAMES
        .get_or_init(|| {
            let path = crate::sound::locate(LANDER_FILE).ok()?;
            parse(&std::fs::read(path).ok()?).ok()
        })
        .as_ref()
}

/// For the offscreen tools: read the frames from this file instead.
pub fn use_file(path: &std::path::Path) {
    let _ = FRAMES.set(std::fs::read(path).ok().and_then(|b| parse(&b).ok()));
}

/// Where the lander is this instant: its square's centre and side in
/// pixels, which pre-rendered frame to show (0 for a still), how it is
/// turned, and which way its thrusters are pushing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub cx: f32,
    pub cy: f32,
    pub size: f32,
    pub frame: f32,
    /// Away from the still's attitude, in radians: yaw about its own
    /// vertical, pitch about the screen's horizontal (the world's x),
    /// roll about the world's y. Only the live 3D model shows it.
    pub attitude: [f32; 3],
    /// The thrusters turning it, per axis (yaw, pitch, roll): signed, 0
    /// when none fire, about 1 while a pulse fires (a little more as it
    /// lights).
    pub spin: [f32; 3],
    /// The thrusters pushing it across the screen: the way it is being
    /// accelerated, screen x and y (down), on the same scale.
    pub push: [f32; 2],
    /// The main engine, under the lander: 0 off, about 1 at full thrust.
    pub engine: f32,
    /// What each nozzle (the side jets, then the main engine) has put out
    /// lately: how much exhaust is still about, 0 to about 1, and how old it
    /// is on average, 0 (just out) to 1 (half a second). In vacuum the
    /// exhaust itself gives off almost no light; what shows is that cloud,
    /// where the Sun catches it (see `puffs`).
    pub puffs: [[f32; 2]; NOZZLES + 1],
    /// How hot the main engine's bell is, 0 cold to 1: it heats while the
    /// engine burns and cools for a few seconds after, glowing as it does.
    pub engine_heat: f32,
}

impl Pose {
    /// A still lander, not turned and not firing (for tests and tools).
    pub fn still(cx: f32, cy: f32, size: f32) -> Pose {
        Pose { cx, cy, size, frame: 0.0, attitude: [0.0; 3], spin: [0.0; 3], push: [0.0; 2], engine: 0.0, puffs: [[0.0; 2]; NOZZLES + 1], engine_heat: 0.0 }
    }
}

// ---------------------------------------------------------------------------
// The live 3D model
// ---------------------------------------------------------------------------

/// The live model's file, written by render-lander.py beside the frames.
pub const MESH_FILE: &str = "lander_mesh.bin";

/// A simplified copy of the lander for the graphics card to draw in 3D, so
/// the coloured lander can turn smoothly at any angle (the blueprint stays
/// the still drawing). In world space at the still's heading, with the
/// still's own camera, so that unturned it lands exactly on the still.
pub struct Mesh {
    /// Position x, y, z, normal x, y, z, texture u, v: 8 floats a vertex.
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
    pub texture_size: usize,
    /// RGBA, rows top to bottom.
    pub texture: Vec<u8>,
    /// World to clip (OpenGL's: z from -1 to 1), row-major.
    pub clip: [f32; 16],
    pub toward_sun: [f32; 3],
    /// How far it turns, in degrees, about the vertical through its centre.
    pub sweep_degrees: f32,
}

/// Read the live model's file (see render-lander.py for its layout).
pub fn parse_mesh(bytes: &[u8]) -> Result<Mesh, String> {
    let bad = |why: &str| Err(format!("{MESH_FILE}: {why}"));
    if bytes.len() < 16 || &bytes[..4] != b"LNM1" {
        return bad("not a lander model file");
    }
    let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize;
    let float = |at: usize| f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let (vertex_count, index_count, texture_size) = (word(4), word(8), word(12));
    if vertex_count == 0 || index_count % 3 != 0 || !(16..=4096).contains(&texture_size) {
        return bad("implausible counts");
    }
    let header = 16 + 16 * 4 + 3 * 4 + 4;
    let vertices_at = header;
    let indices_at = vertices_at + vertex_count * 32;
    let texture_at = indices_at + index_count * 4;
    if bytes.len() != texture_at + texture_size * texture_size * 4 {
        return bad("wrong length");
    }
    let mut clip = [0.0f32; 16];
    for (i, value) in clip.iter_mut().enumerate() {
        *value = float(16 + i * 4);
    }
    let toward_sun = [float(80), float(84), float(88)];
    let sweep_degrees = float(92);
    let vertices: Vec<f32> = (0..vertex_count * 8).map(|i| float(vertices_at + i * 4)).collect();
    let indices: Vec<u32> = (0..index_count).map(|i| word(indices_at + i * 4) as u32).collect();
    if indices.iter().any(|&i| i as usize >= vertex_count) {
        return bad("a triangle points past the vertices");
    }
    Ok(Mesh { vertices, indices, texture_size, texture: bytes[texture_at..].to_vec(), clip, toward_sun, sweep_degrees })
}

static MESH: OnceLock<Option<Mesh>> = OnceLock::new();

/// The live model, loaded the first time it is wanted, or `None` if the
/// file is not there (the still frame is then used, unturned).
pub fn mesh() -> Option<&'static Mesh> {
    MESH.get_or_init(|| {
        let path = crate::sound::locate(MESH_FILE).ok()?;
        parse_mesh(&std::fs::read(path).ok()?).ok()
    })
    .as_ref()
}

/// For the offscreen tools: read the live model from this file instead.
pub fn use_mesh_file(path: &std::path::Path) {
    let _ = MESH.set(std::fs::read(path).ok().and_then(|b| parse_mesh(&b).ok()));
}

/// How much of its turn the live model may make, for a photo mix `mix`: all
/// of it while only the photographs show, none while the blueprint shows at
/// all, so that whenever the two are seen together they are at the same
/// heading and line up (a turned model over the still drawing would be a
/// double image). The blueprint's weight is `1 - smoothstep(0.5, 1, mix)`;
/// this is what is left, to the fourth power, so during a fade the model is
/// within a degree or so of the still until the drawing has all but gone.
pub fn turn_allowed(mix: f32) -> f32 {
    let t = ((mix - 0.5) / 0.5).clamp(0.0, 1.0);
    let photo_only = t * t * (3.0 - 2.0 * t);
    photo_only.powi(4)
}

/// When the flyovers happen: the first, seconds after the saver starts,
/// and how long from the start of one to the start of the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flights {
    pub first: f32,
    pub period: f32,
}

/// The flyovers for a lander that flies every `every_minutes`, over a map
/// that crossfades (holding each view `hold` seconds, fading over `fade`)
/// or, with `None`, does not.
///
/// The live 3D model, its moves and its thrusters are seen only over the
/// photographs, so with the crossfade on each flyover is timed to be
/// centred on the photographs' hold: at the defaults (hold 40 s, fade
/// 10 s) the first starts at 45 s and its whole crossing of the screen is
/// over the photographs. (It first started at once, which put its whole
/// first pass over the blueprint: John "still hadn't seen" the new model.)
/// Later ones come a whole number of crossfade cycles apart, as near
/// `every_minutes` as that allows.
pub fn flights(every_minutes: u32, crossfade: Option<(f32, f32)>) -> Flights {
    let every = (every_minutes.max(1) as f32 * 60.0).max(FLIGHT_SECONDS + 1.0);
    match crossfade {
        Some((hold, fade)) => {
            let (hold, fade) = (hold.max(0.0), fade.max(0.001));
            let cycle = 2.0 * (hold + fade);
            let photo_middle = hold + fade + hold / 2.0;
            let first = (photo_middle - FLIGHT_SECONDS / 2.0).rem_euclid(cycle);
            let mut period = (every / cycle).round().max(1.0) * cycle;
            while period < FLIGHT_SECONDS + 1.0 {
                period += cycle;
            }
            Flights { first, period }
        }
        None => Flights { first: 0.0, period: every },
    }
}

/// A number from 0 to 1 that depends only on its inputs: which flyover
/// this is, and the monitor's seed.
fn hash(k: u64, seed: u64) -> f32 {
    let mut x = k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seed.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// One move: starting `start` seconds into the flyover and lasting
/// `length`, changing yaw, pitch, roll (radians), how far ahead of its
/// path it is and how far to the side (lander sizes), and its height
/// (in starting distances from the camera, 0 or below: it only ever
/// sinks) by `delta`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Move {
    start: f32,
    length: f32,
    delta: [f32; AXES],
    /// A descent: its ahead and height deltas run on the descent's own
    /// timetable (DESCENT_LENGTH and the phases above), with the turns
    /// and engine burns that go with them.
    descent: bool,
}

/// Yaw, pitch, roll, ahead, to the side, height.
const AXES: usize = 6;

/// How far through a move it has got, 0 to 1, `tau` (0 to 1) of the way
/// through in time: accelerating for the first BURN, coasting, braking
/// for the last BURN. Speed is continuous; at the ends it is at rest.
fn travelled(tau: f32) -> f32 {
    let (a, tau) = (BURN, tau.clamp(0.0, 1.0));
    let scale = 1.0 / (2.0 * a * (1.0 - a));
    if tau < a {
        tau * tau * scale
    } else if tau <= 1.0 - a {
        (tau - a / 2.0) / (1.0 - a)
    } else {
        1.0 - (1.0 - tau) * (1.0 - tau) * scale
    }
}

/// The thrusters' pulses: real attitude thrusters fire in short pulses
/// (here 0.14 s on, 0.06 s off), each brightest as it lights. `since` is
/// seconds since the burn began; 0 when off.
fn pulse(since: f32) -> f32 {
    const PERIOD: f32 = 0.2;
    const ON: f32 = 0.14;
    let into = since.rem_euclid(PERIOD);
    if since < 0.0 || into >= ON {
        0.0
    } else {
        1.0 + 0.5 * (-into / 0.035).exp()
    }
}

/// The moves of flyover `k`: each flyover its own, from the monitor's
/// seed. Some turn it (yaw), some tilt it (pitch or roll), some drift it
/// sideways or surge it ahead, some turn and drift at once; then a last
/// move brings it back to the still's attitude before it leaves.
fn plan(k: u64, seed: u64) -> ([Move; MAX_MOVES], usize) {
    let mut draws = 0u64;
    let mut random = || {
        draws += 1;
        hash(k.wrapping_mul(97).wrapping_add(draws), seed ^ 0x5EED_1A4D)
    };
    let degrees = |d: f32| d.to_radians();
    let mut moves = [Move::default(); MAX_MOVES];
    let mut count = 0;
    // Where the moves so far have taken it.
    let mut state = [0.0f32; AXES];
    let limits: [(f32, f32); 5] = [(-MAX_YAW, MAX_YAW), (-MAX_TILT, MAX_TILT), (-MAX_TILT, MAX_TILT), (0.0, MAX_AHEAD), (-MAX_LATERAL, MAX_LATERAL)];
    const HOME_LENGTH: f32 = 5.0;
    let mut t = MOVES_FROM + 1.5 * random();
    // Every flyover makes at least one descent, among its first moves.
    let descent_at = (random() * 2.0) as usize;
    while count < MAX_MOVES - 1 {
        let length = 3.5 + 3.0 * random();
        if t + length > MOVES_TO - HOME_LENGTH - 0.5 {
            break;
        }
        let (mut pick, size, side) = (random(), random(), random());
        if count == descent_at {
            pick = 0.75;
        }
        let descent = (0.67..0.85).contains(&pick);
        let length = if descent { DESCENT_LENGTH } else { length };
        if t + length > MOVES_TO - HOME_LENGTH - 0.5 {
            break;
        }
        let mut wanted = [0.0f32; AXES];
        let mut axis = |i: usize, amount: f32| {
            // Away from the middle as often as not, but back toward it once
            // past half its limit, so it never presses against one.
            let (low, high) = limits[i];
            let sign = if state[i] > high * 0.5 { -1.0 } else if state[i] < low * 0.5 || (low == 0.0 && state[i] <= 0.0) { 1.0 } else if side < 0.5 { -1.0 } else { 1.0 };
            wanted[i] = (state[i] + sign * amount).clamp(low, high) - state[i];
        };
        if pick < 0.24 {
            axis(0, degrees(12.0 + 20.0 * size));
        } else if pick < 0.41 {
            axis(if size < 0.5 { 1 } else { 2 }, degrees(4.0 + 5.0 * side));
        } else if pick < 0.57 {
            axis(4, 0.2 + 0.25 * size);
        } else if pick < 0.67 {
            axis(3, 0.2 + 0.3 * size);
        } else if pick < 0.85 {
            // A descent (see DESCENT_LENGTH): the retro burn slows it, so it
            // drops back along its path (a little behind it at most, which
            // still leaves it off the screen at the end, being smaller
            // then), and it sinks toward the surface.
            let ahead = state[3];
            drop(axis);
            wanted[5] = (state[5] - (0.8 + 0.7 * size)).max(-MAX_DESCENT) - state[5];
            wanted[3] = (ahead - 0.35).max(-0.2) - ahead;
        } else {
            axis(0, degrees(10.0 + 15.0 * size));
            axis(4, 0.15 + 0.2 * side);
        }
        if wanted.iter().any(|d| d.abs() > 1e-4) {
            moves[count] = Move { start: t, length, delta: wanted, descent };
            count += 1;
            for (s, d) in state.iter_mut().zip(wanted) {
                *s += d;
            }
        }
        t += length + 0.8 + 2.0 * random();
    }
    // Home: back to the still's attitude (not its place: it carries on
    // from wherever it drifted to).
    if state[..3].iter().any(|v| v.abs() > 1e-5) {
        let start = t.min(MOVES_TO - HOME_LENGTH);
        moves[count] = Move { start, length: HOME_LENGTH, delta: [-state[0], -state[1], -state[2], 0.0, 0.0, 0.0], descent: false };
        count += 1;
    }
    (moves, count)
}

/// Where the moves of flyover `k` have taken it `t` seconds in, and what
/// is firing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Motion {
    /// Yaw, pitch, roll, ahead, to the side, height.
    state: [f32; AXES],
    /// The side jets, per axis, signed (height is never pushed by them).
    firing: [f32; AXES],
    /// How far it has pitched over engine-first for a descent, 0 to 1, and
    /// the side jets doing it (signed, the same way).
    tip: f32,
    tip_firing: f32,
    /// The main engine, 0 to about 1.
    engine: f32,
}

/// Where a phase `(from, to)` has got `x` seconds in: the move's shape
/// (accelerate, coast, brake), and the side jets' signed firing for it.
fn phase(x: f32, (from, to): (f32, f32)) -> (f32, f32) {
    let tau = (x - from) / (to - from);
    let firing = if (0.0..BURN).contains(&tau) {
        pulse(x - from)
    } else if (1.0 - BURN..1.0).contains(&tau) {
        -pulse(x - (to - BURN * (to - from)))
    } else {
        0.0
    };
    (travelled(tau), firing)
}

/// The main engine `x` seconds in, for a burn `(from, to)`: lighting over
/// a fifth of a second, steady, cut off at once, with a little roughness.
fn engine_burn(x: f32, (from, to): (f32, f32)) -> f32 {
    if !(from..to).contains(&x) {
        return 0.0;
    }
    let lit = ((x - from) / 0.2).min(1.0);
    lit * (0.92 + 0.08 * (x * 47.0).sin() * (x * 29.0).cos())
}

fn maneuver(k: u64, seed: u64, t: f32) -> Motion {
    let (moves, count) = plan(k, seed);
    let mut m_out = Motion::default();
    let mut burning = false;
    for m in &moves[..count] {
        if m.descent {
            let x = t - m.start;
            let (out, out_firing) = phase(x, TIP_OUT);
            let (back, back_firing) = phase(x, TIP_BACK);
            m_out.tip += out - back;
            m_out.tip_firing += out_firing - back_firing;
            m_out.state[3] += m.delta[3] * phase(x, SLOWING).0;
            m_out.state[5] += m.delta[5] * phase(x, SINKING).0;
            m_out.engine += engine_burn(x, RETRO) + 0.7 * engine_burn(x, SETTLE);
            burning |= (0.0..m.length).contains(&x);
            continue;
        }
        let tau = (t - m.start) / m.length;
        let f = travelled(tau);
        let burn_time = BURN * m.length;
        // Accelerating, then braking: the opposite thrusters.
        let (sign, since) = if (0.0..BURN).contains(&tau) {
            (1.0, t - m.start)
        } else if (1.0 - BURN..1.0).contains(&tau) {
            (-1.0, t - (m.start + m.length - burn_time))
        } else {
            (0.0, 0.0)
        };
        let lit = sign * pulse(since);
        burning |= sign != 0.0;
        for i in 0..5 {
            m_out.state[i] += m.delta[i] * f;
            if m.delta[i].abs() > 1e-5 {
                m_out.firing[i] += m.delta[i].signum() * lit;
            }
        }
    }
    // Between moves, now and then a single short pulse on one axis: the
    // autopilot holding its attitude within a small dead band, as real
    // ones do. Too brief to move it visibly.
    if !burning && (MOVES_FROM - 4.0..MOVES_TO + 4.0).contains(&t) {
        const SLOT: f32 = 0.9;
        let slot = (t / SLOT).floor();
        let r = hash(k.wrapping_mul(7919).wrapping_add(slot as u64), seed ^ 0xDEAD_BA4D);
        let since = t - slot * SLOT;
        if r < 0.3 && since < 0.1 {
            let axis = ((r / 0.3) * 6.0) as usize;
            m_out.firing[axis / 2] = if axis % 2 == 0 { 0.8 } else { -0.8 };
        }
    }
    m_out
}

/// The lander's pose `age` seconds in, on a `w` x `h` screen whose ground
/// moves in `ground_moves` (a `direction::*`), flying when `flights` says;
/// `None` between flyovers. `count` is how many pre-rendered frames there
/// are; `seed` makes each monitor's path and moves its own.
pub fn pose(age: f32, w: i32, h: i32, ground_moves: u32, flights: Flights, count: usize, seed: u64) -> Option<Pose> {
    let now = bare_pose(age, w, h, ground_moves, flights, count, seed)?;
    let (puffs, engine_heat) = exhaust(age, |a| bare_pose(a, w, h, ground_moves, flights, count, seed));
    Some(Pose { puffs, engine_heat, ..now })
}

/// How long exhaust lingers where it can be seen, in seconds, and how
/// finely its history is sampled.
const PUFF_SECONDS: f32 = 0.5;
const PUFF_STEPS: usize = 8;

/// The exhaust clouds and the bell's heat at `age`, from what the nozzles
/// did over the moments before (`at` gives the pose at any age).
///
/// What a real thruster shows in vacuum (NASA's shuttle RCS observations,
/// Apollo descent films): no flame, as the exhaust expands and cools at
/// once; a small cloud of propellant as it lights and a larger one as it
/// shuts off, seen only where sunlight catches it, drifting off and fading
/// within a fraction of a second. So each nozzle's cloud here is what it
/// put out over the last half second, the shut-offs counting double, and
/// how old that is on average sets how far it has drifted and spread.
fn exhaust(age: f32, at: impl Fn(f32) -> Option<Pose>) -> ([[f32; 2]; NOZZLES + 1], f32) {
    let firing = |a: f32| -> [f32; NOZZLES + 1] {
        match at(a) {
            Some(p) => {
                let j = jets(&p, 1.0);
                std::array::from_fn(|i| if i < NOZZLES { j[i].min(1.0) } else { p.engine.min(1.0) })
            }
            None => [0.0; NOZZLES + 1],
        }
    };
    let dt = PUFF_SECONDS / PUFF_STEPS as f32;
    let mut amount = [0.0f32; NOZZLES + 1];
    let mut aged = [0.0f32; NOZZLES + 1];
    let mut later = firing(age);
    for step in 0..=PUFF_STEPS {
        let back = step as f32 * dt;
        let then = if step == 0 { later } else { firing(age - back) };
        let fade = (-back / (PUFF_SECONDS * 0.45)).exp();
        for i in 0..NOZZLES + 1 {
            // Firing puts a little out; shutting off (firing then, not a
            // moment later) puts out more.
            let shut = if step > 0 && then[i] > 0.0 && later[i] == 0.0 { 1.0 } else { 0.0 };
            let out = (then[i] * 0.35 + shut) * fade;
            amount[i] += out;
            aged[i] += out * back / PUFF_SECONDS;
        }
        later = then;
    }
    let puffs = std::array::from_fn(|i| if amount[i] > 1e-4 { [amount[i].min(1.5), (aged[i] / amount[i]).min(1.0)] } else { [0.0, 0.0] });
    // The bell's heat: the engine's burning over the last few seconds,
    // cooling with a time constant of two seconds.
    let mut heat = 0.0;
    for step in 0..24 {
        let back = step as f32 * 0.25;
        heat += firing(age - back)[NOZZLES] * 0.25 * (-back / 2.0).exp();
    }
    (puffs, (heat / 2.2).min(1.0))
}

/// The pose without its exhaust history (see `pose`).
fn bare_pose(age: f32, w: i32, h: i32, ground_moves: u32, flights: Flights, count: usize, seed: u64) -> Option<Pose> {
    if age < flights.first || count == 0 {
        return None;
    }
    let period = flights.period.max(FLIGHT_SECONDS + 1.0);
    let since = age - flights.first;
    let k = (since / period).floor();
    let t = since - k * period;
    if t > FLIGHT_SECONDS {
        return None;
    }
    let k = k as u64;
    let p = t / FLIGHT_SECONDS;
    let (w, h) = (w as f32, h as f32);
    let size = w.min(h) * SCREEN_SHARE;
    // Across the travel: somewhere in the middle 40% of the screen, its
    // own place each flyover. Along it: from just off one edge to just off
    // the other, against the way the ground moves.
    let lateral = 0.3 + 0.4 * hash(k, seed);
    let (cx, cy) = match ground_moves {
        direction::UP => (w * lateral, -size / 2.0 + p * (h + size)),
        direction::LEFT => (-size / 2.0 + p * (w + size), h * lateral),
        direction::RIGHT => (w + size / 2.0 - p * (w + size), h * lateral),
        _ => (w * lateral, h + size / 2.0 - p * (h + size)),
    };
    // Its moves, laid along and across the way it travels on screen.
    let ahead_dir: [f32; 2] = match ground_moves {
        direction::UP => [0.0, 1.0],
        direction::LEFT => [1.0, 0.0],
        direction::RIGHT => [-1.0, 0.0],
        _ => [0.0, -1.0],
    };
    let side_dir = [-ahead_dir[1], ahead_dir[0]];
    let motion = maneuver(k, seed, t);
    let (state, firing) = (motion.state, motion.firing);
    let along = |a: f32, s: f32| [(a * ahead_dir[0] + s * side_dir[0]), (a * ahead_dir[1] + s * side_dir[1])];
    let offset = along(state[3] * size, state[4] * size);
    // Pitching over engine-first (see `tip_for`).
    let (tip_pitch, tip_roll) = tip_for(ground_moves);
    let (tip_pitch, tip_roll) = (tip_pitch.to_radians(), tip_roll.to_radians());
    let largest = tip_pitch.abs().max(tip_roll.abs());
    Some(Pose {
        cx: cx + offset[0],
        cy: cy + offset[1],
        size: size * height_scale(state[5]),
        frame: 0.0,
        attitude: [state[0], state[1] + tip_pitch * motion.tip, state[2] + tip_roll * motion.tip],
        spin: [firing[0], firing[1] + motion.tip_firing * tip_pitch / largest, firing[2] + motion.tip_firing * tip_roll / largest],
        push: along(firing[3], firing[4]),
        engine: motion.engine,
        puffs: [[0.0; 2]; NOZZLES + 1],
        engine_heat: 0.0,
    })
}

// ---------------------------------------------------------------------------
// The thrusters
// ---------------------------------------------------------------------------

/// How many thruster nozzles: four quads of four, as on Apollo's lander.
pub const NOZZLES: usize = 16;
/// The quads' pods: on the four corner columns of the frame between the
/// tanks (the lander's diagonals, where its legs are), high up level with
/// the upper tanks, for the most leverage on pitch and roll. Model units
/// (the lander is about 1.9 tall), in its own frame before the model's
/// heading. The hull there reaches 0.40 out; the pods stand just outside.
pub const POD_RADIUS: f32 = 0.43;
pub const POD_HEIGHT: f32 = 0.66;
/// How far each nozzle sits out from its pod's centre.
const NOZZLE_OUT: f32 = 0.035;

/// The main engines' nozzle exits, in the mesh's frame: four bells under
/// the lander, measured from the model (each about 0.17 across the mouth,
/// 0.255 out from the lander's axis, ending 0.78 below its centre). They
/// fire together; each plume points straight down the lander's own axis.
/// (A first version drew one plume from the middle, where there is no
/// engine: John "there are 4 engines on the lander".)
pub const ENGINES: [[f32; 3]; 4] = [[0.232, 0.100, -0.778], [-0.028, 0.254, -0.778], [-0.234, -0.100, -0.778], [0.030, -0.254, -0.778]];

/// One nozzle, in the mesh's frame (the still's attitude): where it is,
/// and the way its plume points (away from the push it gives).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nozzle {
    pub at: [f32; 3],
    pub out: [f32; 3],
}

/// The four pods' centres and their outward directions, in the mesh's frame.
pub fn pods() -> [([f32; 3], [f32; 3]); 4] {
    let heading = MODEL_HEADING_DEGREES.to_radians();
    std::array::from_fn(|q| {
        let azimuth = (45.0 + 90.0 * q as f32).to_radians() + heading;
        let (s, c) = azimuth.sin_cos();
        ([POD_RADIUS * c, POD_RADIUS * s, POD_HEIGHT], [c, s, 0.0])
    })
}

/// All sixteen nozzles: on each pod, one up, one down, and one each way
/// around the lander.
pub fn nozzles() -> [Nozzle; NOZZLES] {
    let pods = pods();
    std::array::from_fn(|i| {
        let (centre, radial) = pods[i / 4];
        let tangent = [-radial[1], radial[0], 0.0];
        let out = match i % 4 {
            0 => [0.0, 0.0, 1.0],
            1 => [0.0, 0.0, -1.0],
            2 => tangent,
            _ => [-tangent[0], -tangent[1], 0.0],
        };
        Nozzle { at: [centre[0] + out[0] * NOZZLE_OUT, centre[1] + out[1] * NOZZLE_OUT, centre[2] + out[2] * NOZZLE_OUT], out }
    })
}

/// The attitude as a turn of the mesh: yaw about its own vertical first,
/// then roll about the world's y and pitch about its x. Rows.
pub fn attitude_matrix(attitude: [f32; 3]) -> [[f32; 3]; 3] {
    let (sy, cy) = attitude[0].sin_cos();
    let (sp, cp) = attitude[1].sin_cos();
    let (sr, cr) = attitude[2].sin_cos();
    let yaw = [[cy, -sy, 0.0], [sy, cy, 0.0], [0.0, 0.0, 1.0]];
    let roll = [[cr, 0.0, sr], [0.0, 1.0, 0.0], [-sr, 0.0, cr]];
    let pitch = [[1.0, 0.0, 0.0], [0.0, cp, -sp], [0.0, sp, cp]];
    let times = |a: [[f32; 3]; 3], b: [[f32; 3]; 3]| -> [[f32; 3]; 3] { std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum())) };
    times(pitch, times(roll, yaw))
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Into the lander's own frame: the transpose of `attitude_matrix`.
fn to_body(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|c| (0..3).map(|r| m[r][c] * v[r]).sum())
}

/// How hard each nozzle fires this instant, 0 to about 1.5, choosing them
/// as a real lander's jet selection does: to turn, nozzles in pairs on
/// opposite sides whose pushes cancel and whose twists add (the side
/// nozzles for yaw, the up and down ones for pitch and roll); to drift,
/// the side nozzles pushing the way it is to go, on all four pods so
/// their twists cancel, with the up and down ones cancelling the tip that
/// a push high on the lander gives. `gate` is how much of its turning the model may
/// show (see `turn_allowed`): turns, and the jets that make them, are
/// scaled by it; drifts are not (they move the still drawing too).
pub fn jets(pose: &Pose, gate: f32) -> [f32; NOZZLES] {
    let m = attitude_matrix([pose.attitude[0] * gate, pose.attitude[1] * gate, pose.attitude[2] * gate]);
    // The turn wanted, in the world: yaw about its own vertical, pitch and
    // roll about the world's x and y; then in the lander's frame.
    let up = [m[0][2], m[1][2], m[2][2]];
    let spin = pose.spin.map(|s| s * gate);
    let twist = to_body(&m, [spin[0] * up[0] + spin[1], spin[0] * up[1] + spin[2], spin[0] * up[2]]);
    // The push wanted: screen x is the world's x, and up the screen (y
    // down, so minus) is the world's y, away from the camera.
    let push = to_body(&m, [pose.push[0], -pose.push[1], 0.0]);
    let push_size = (push[0] * push[0] + push[1] * push[1]).sqrt();
    let all = nozzles();
    let torque_of = |n: &Nozzle| cross(n.at, n.out.map(|v| -v));
    let mut levels = [0.0f32; NOZZLES];
    for (level, n) in levels.iter_mut().zip(&all) {
        let force = n.out.map(|v| -v);
        let torque = torque_of(n);
        if n.out[2].abs() > 0.5 {
            // Up or down: pitch and roll only.
            let t = [torque[0], torque[1], 0.0];
            *level += (dot(t, twist) / dot(t, t).sqrt().max(1e-6)).max(0.0);
        } else {
            // Around: yaw, and drifts.
            *level += (torque[2].signum() * twist[2]).max(0.0);
            // Each pod's side nozzle that pushes the right way, as hard as
            // it lines up: the four tangents are at right angles, so the
            // pushes add up to exactly the way wanted, and opposite pods
            // push alike from opposite sides, so their twists cancel.
            if push_size > 1e-6 {
                *level += (force[0] * push[0] + force[1] * push[1]).max(0.0);
            }
        }
    }
    // The pods are high above the middle, so side nozzles pushing it
    // sideways would also tip it over. As a real autopilot does, cancel
    // that with the up and down nozzles: on each pod the one twisting the
    // other way, all four together, so their pushes cancel too.
    let mut tipping = [0.0f32; 3];
    for (level, n) in levels.iter().zip(&all) {
        if n.out[2].abs() <= 0.5 {
            let t = torque_of(n);
            tipping[0] += level * t[0];
            tipping[1] += level * t[1];
        }
    }
    let tipping_size = dot(tipping, tipping).sqrt();
    if tipping_size > 1e-6 {
        let wanted = tipping.map(|v| -v / tipping_size);
        for (level, n) in levels.iter_mut().zip(&all) {
            if n.out[2].abs() > 0.5 {
                let t = torque_of(n);
                let reach = (t[0] * t[0] + t[1] * t[1]).sqrt();
                // Each chosen nozzle carries its share: the four of them,
                // in two parallel pairs at right angles, add up to the
                // twist wanted when each fires in proportion to how well it
                // lines up with it.
                let lines_up = (t[0] * wanted[0] + t[1] * wanted[1]) / reach;
                if lines_up > 0.05 {
                    *level += lines_up * tipping_size / (2.0 * reach);
                }
            }
        }
    }
    // A real jet selector does not fire a nozzle for a sliver of push: below
    // a tenth of a pulse, none (it also keeps rounding from flickering
    // stray nozzles on and off).
    levels.map(|l| if l < MIN_FIRING { 0.0 } else { l.min(1.5) })
}

/// The least a nozzle fires, if it fires at all.
const MIN_FIRING: f32 = 0.1;

/// The lander's textured colour (premultiplied RGBA, 0 to 1) and blueprint
/// line coverage at a point of its square, `u`, `v` from 0 to 1, blending
/// between the two nearest headings and, within each, the four nearest
/// pixels.
pub fn sample(frames: &Frames, frame: f32, u: f32, v: f32) -> ([f32; 4], f32) {
    let n = frames.size;
    let f0 = frame.floor();
    let blend = frame - f0;
    let first = (f0 as usize) % frames.count;
    let second = (first + 1) % frames.count;
    let x = (u * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
    let y = (v * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let mut rgba = [0.0f32; 4];
    let mut line = 0.0;
    for (index, weight) in [(first, 1.0 - blend), (second, blend)] {
        if weight <= 0.0 {
            continue;
        }
        let base = index * n * n;
        for (px, py, w) in [(x0, y0, (1.0 - fx) * (1.0 - fy)), (x1, y0, fx * (1.0 - fy)), (x0, y1, (1.0 - fx) * fy), (x1, y1, fx * fy)] {
            let i = base + py * n + px;
            let w = w * weight;
            for (c, value) in rgba.iter_mut().enumerate() {
                *value += frames.textured[i * 4 + c] as f32 / 255.0 * w;
            }
            line += frames.lines[i] as f32 / 255.0 * w;
        }
    }
    (rgba, line)
}

/// Lay the lander over one pixel of the map (`under`, 0 to 1 each), for a
/// photo mix `mix`: the textured lander comes in with the photographs, the
/// drawing goes with the contours, by the same curves as the map's own
/// crossfade. The shader does the same (`lander_over` in shaders.hlsl).
pub fn composite(under: [f32; 3], tex: [f32; 4], line: f32, mix: f32) -> [f32; 3] {
    let smooth = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let image = smooth(0.0, 0.5, mix);
    let contours = 1.0 - smooth(0.5, 1.0, mix);
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        // The drawing's body darkens the map under it...
        let shaded = under[c] + (GROUND[c] - under[c]) * tex[3] * contours * BODY_SHADE;
        // ...the textured lander lies over it as the photographs come in...
        let laid = shaded * (1.0 - tex[3] * image) + tex[c] * image;
        // ...and the drawing's lines add their ice blue.
        out[c] = (laid + ICE[c] * LINE_LIGHT * line * contours).clamp(0.0, 1.0);
    }
    out
}

/// Draw the lander into a frame of 0x00RRGGBB pixels.
pub fn draw(out: &mut [u32], w: i32, h: i32, frames: &Frames, pose: Pose, mix: f32) {
    let half = pose.size / 2.0;
    let (left, top) = ((pose.cx - half).floor().max(0.0) as i32, (pose.cy - half).floor().max(0.0) as i32);
    let (right, bottom) = (((pose.cx + half).ceil() as i32).min(w), ((pose.cy + half).ceil() as i32).min(h));
    for y in top..bottom {
        for x in left..right {
            let u = (x as f32 + 0.5 - (pose.cx - half)) / pose.size;
            let v = (y as f32 + 0.5 - (pose.cy - half)) / pose.size;
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            let (tex, line) = sample(frames, pose.frame, u, v);
            if tex[3] <= 0.0 && line <= 0.0 {
                continue;
            }
            let pixel = &mut out[(y * w + x) as usize];
            let under = [((*pixel >> 16) & 0xFF) as f32 / 255.0, ((*pixel >> 8) & 0xFF) as f32 / 255.0, (*pixel & 0xFF) as f32 / 255.0];
            let c = composite(under, tex, line, mix);
            let byte = |v: f32| (v * 255.0).round() as u32;
            *pixel = (byte(c[0]) << 16) | (byte(c[1]) << 8) | byte(c[2]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny frames file: 2 frames of 16 x 16, a solid white square in the
    /// middle of each (premultiplied), and a line round it.
    pub fn test_frames() -> Frames {
        let (size, count) = (16usize, 2usize);
        let mut bytes = b"LND1".to_vec();
        bytes.extend_from_slice(&(size as u32).to_le_bytes());
        bytes.extend_from_slice(&(count as u32).to_le_bytes());
        for _ in 0..count {
            for y in 0..size {
                for x in 0..size {
                    let inside = (4..12).contains(&x) && (4..12).contains(&y);
                    bytes.extend_from_slice(if inside { &[255, 255, 255, 255] } else { &[0, 0, 0, 0] });
                }
            }
            for y in 0..size {
                for x in 0..size {
                    let edge = (x == 3 || x == 12) && (3..13).contains(&y) || (y == 3 || y == 12) && (3..13).contains(&x);
                    bytes.push(if edge { 255 } else { 0 });
                }
            }
        }
        parse(&bytes).unwrap()
    }

    #[test]
    fn the_file_is_checked_before_it_is_trusted() {
        let f = test_frames();
        assert_eq!((f.size, f.count), (16, 2));
        assert!(parse(b"nope").is_err());
        let mut short = b"LND1".to_vec();
        short.extend_from_slice(&16u32.to_le_bytes());
        short.extend_from_slice(&2u32.to_le_bytes());
        assert!(parse(&short).is_err(), "header but no frames");
    }

    const EVERY: Flights = Flights { first: 0.0, period: 180.0 };

    #[test]
    fn it_flies_now_and_then_and_not_in_between() {
        let late = Flights { first: 30.0, period: 180.0 };
        assert!(pose(29.0, 1920, 1080, direction::DOWN, late, 1, 1).is_none(), "not before the first");
        assert!(pose(31.0, 1920, 1080, direction::DOWN, late, 1, 1).is_some());
        assert!(pose(30.0 + FLIGHT_SECONDS + 5.0, 1920, 1080, direction::DOWN, late, 1, 1).is_none(), "gap between flyovers");
        assert!(pose(30.0 + 180.0 + 1.0, 1920, 1080, direction::DOWN, late, 1, 1).is_some(), "the next one, 3 minutes on");
    }

    #[test]
    fn with_the_crossfade_it_flies_over_the_photographs() {
        // The defaults: hold 40 s, fade 10 s, every 3 minutes.
        let f = flights(3, Some((40.0, 10.0)));
        assert_eq!(f.first, 45.0, "the first waits for the photographs");
        assert_eq!(f.period, 200.0, "two whole crossfade cycles, the nearest to 3 minutes");
        for n in 0..4 {
            let start = f.first + n as f32 * f.period;
            // While it is well onto the screen, only the photographs show.
            for i in 0..=40 {
                let t = start + 5.0 + i as f32;
                assert_eq!(super::super::cycle_mix(t, 40.0, 10.0), 1.0, "flyover {n}, {t} s");
            }
        }
        // A short cycle: still centred on a photo hold, and never closer
        // than a flyover's length apart.
        let f = flights(1, Some((2.0, 1.0)));
        let middle = f.first + FLIGHT_SECONDS / 2.0;
        assert_eq!(super::super::cycle_mix(middle, 2.0, 1.0), 1.0);
        assert!(f.period > FLIGHT_SECONDS);
        // No crossfade: at once, every so many minutes.
        assert_eq!(flights(5, None), Flights { first: 0.0, period: 300.0 });
    }

    #[test]
    fn it_crosses_the_screen_against_the_ground() {
        let (w, h) = (1920, 1080);
        for seed in 0..20 {
            for (dir, sign_x, sign_y) in [(direction::DOWN, 0.0, -1.0), (direction::UP, 0.0, 1.0), (direction::LEFT, 1.0, 0.0), (direction::RIGHT, -1.0, 0.0)] {
                let a = pose(1.0, w, h, dir, EVERY, 1, seed).unwrap();
                let b = pose(40.0, w, h, dir, EVERY, 1, seed).unwrap();
                assert!((b.cx - a.cx) * sign_x >= 0.0 && (b.cy - a.cy) * sign_y >= 0.0, "direction {dir}");
                assert!(((b.cx - a.cx).abs() + (b.cy - a.cy).abs()) > 100.0, "direction {dir}: it moves");
                // It starts and ends just off the screen, so it never pops
                // in or out, wherever its moves took it.
                let start = pose(0.0, w, h, dir, EVERY, 1, seed).unwrap();
                let end = pose(FLIGHT_SECONDS, w, h, dir, EVERY, 1, seed).unwrap();
                for p in [start, end] {
                    let half = p.size / 2.0;
                    let off = p.cx + half <= 0.5 || p.cx - half >= w as f32 - 0.5 || p.cy + half <= 0.5 || p.cy - half >= h as f32 - 0.5;
                    assert!(off, "seed {seed}, direction {dir}: on screen at an end, {p:?}");
                }
                // And never leaves the screen sideways.
                for i in 0..=100 {
                    let p = pose(i as f32 * FLIGHT_SECONDS / 100.0, w, h, dir, EVERY, 1, seed).unwrap();
                    let (x, y) = if matches!(dir, direction::LEFT | direction::RIGHT) { (p.cy, h as f32) } else { (p.cx, w as f32) };
                    assert!(x - p.size / 2.0 >= 0.0 && x + p.size / 2.0 <= y, "seed {seed}, direction {dir}: off the side");
                }
            }
        }
    }

    #[test]
    fn each_flyover_makes_its_own_moves_and_comes_home() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..6u64 {
            for k in 0..6u64 {
                let (moves, count) = plan(k, seed);
                assert!(count >= 2, "flyover {k} seed {seed}: only {count} moves");
                seen.insert(format!("{:?}", &moves[..count]));
                // In order, not overlapping, all within the window.
                for pair in moves[..count].windows(2) {
                    assert!(pair[1].start >= pair[0].start + pair[0].length, "overlap: {pair:?}");
                }
                let last = moves[count - 1];
                assert!(moves[0].start >= MOVES_FROM && last.start + last.length <= MOVES_TO + 1e-3);
                // Home again: the still's attitude after the last move.
                let state = maneuver(k, seed, MOVES_TO + 1.0).state;
                assert!(state[..3].iter().all(|v| v.abs() < 1e-4), "not home: {state:?}");
            }
        }
        assert_eq!(seen.len(), 36, "every flyover different");
    }

    #[test]
    fn the_moves_are_smooth_and_stay_within_bounds() {
        for seed in 0..10u64 {
            let mut last: Option<Pose> = None;
            let mut turned = 0.0f32;
            for i in 0..=5000 {
                let p = pose(i as f32 * FLIGHT_SECONDS / 5000.0, 1920, 1080, direction::DOWN, EVERY, 1, seed).unwrap();
                // Tilts stay small, but for pitching over engine-first in
                // a descent.
                let tilt = MAX_TILT + (180.0 - CAMERA_ELEVATION_DEGREES).to_radians() + 1e-4;
                assert!(p.attitude[0].abs() <= MAX_YAW + 1e-4 && p.attitude[1].abs() <= tilt && p.attitude[2].abs() <= tilt, "{p:?}");
                // Moved: turned, or sunk (smaller than it started).
                turned = turned.max(p.attitude[0].abs().max(p.attitude[1].abs()).max(p.attitude[2].abs())).max(1.0 - p.size / (1080.0 * SCREEN_SHARE));
                if let Some(q) = last {
                    // 10 ms apart: no jumps in place or attitude.
                    assert!((p.attitude[0] - q.attitude[0]).abs() < 0.002, "yaw jumped, seed {seed} step {i}");
                    assert!((p.cx - q.cx).abs() < 3.0 && (p.cy - q.cy).abs() < 3.0, "jumped, seed {seed} step {i}");
                }
                last = Some(p);
            }
            assert!(turned > 0.05, "seed {seed}: it hardly moved");
        }
    }

    #[test]
    fn the_thrusters_fire_only_to_start_and_stop_a_move() {
        let seed = 3;
        let (moves, count) = plan(0, seed);
        for m in moves[..count].iter().filter(|m| !m.descent) {
            let coast = m.start + m.length / 2.0;
            let firing = maneuver(0, seed, coast).firing;
            assert!(firing.iter().all(|&f| f == 0.0 || f.abs() <= 0.8), "coasting: no burn, at most a dead-band blip");
            // Starting it and stopping it are opposite pushes.
            let start = maneuver(0, seed, m.start + 0.01).firing;
            let stop = maneuver(0, seed, m.start + m.length - BURN * m.length + 0.01).firing;
            for i in 0..5 {
                if m.delta[i].abs() > 1e-5 {
                    assert!(start[i] * m.delta[i] > 0.0 && stop[i] * m.delta[i] < 0.0, "axis {i}: {start:?} then {stop:?}");
                }
            }
        }
    }

    /// The total push and twist of the nozzles firing at `levels`.
    fn net(levels: &[f32; NOZZLES]) -> ([f32; 3], [f32; 3]) {
        let (mut force, mut torque) = ([0.0f32; 3], [0.0f32; 3]);
        for (n, &l) in nozzles().iter().zip(levels) {
            let f = n.out.map(|v| -v * l);
            let t = cross(n.at, f);
            for c in 0..3 {
                force[c] += f[c];
                torque[c] += t[c];
            }
        }
        (force, torque)
    }

    #[test]
    fn the_thrusters_are_chosen_like_a_real_landers() {
        let firing = |spin: [f32; 3], push: [f32; 2]| Pose { spin, push, ..Pose::still(0.0, 0.0, 1.0) };
        // Yaw: a pure twist about the vertical, no push.
        for sign in [1.0, -1.0] {
            let levels = jets(&firing([sign, 0.0, 0.0], [0.0; 2]), 1.0);
            assert_eq!(levels.iter().filter(|&&l| l > 0.0).count(), 4, "one side nozzle on each pod");
            let (f, t) = net(&levels);
            assert!(f.iter().all(|v| v.abs() < 1e-4) && t[2] * sign > 0.1 && t[0].abs() < 1e-4 && t[1].abs() < 1e-4, "yaw {sign}: {f:?} {t:?}");
        }
        // Pitch and roll: up and down nozzles in opposite pairs.
        for (axis, spin) in [(0usize, [0.0, 1.0, 0.0]), (1, [0.0, 0.0, 1.0])] {
            let levels = jets(&firing(spin, [0.0; 2]), 1.0);
            let (f, t) = net(&levels);
            assert!(f.iter().all(|v| v.abs() < 1e-3), "a turn, not a push: {f:?}");
            assert!(t[axis] > 0.1, "axis {axis}: {t:?}");
            for (i, n) in nozzles().iter().enumerate() {
                if levels[i] > 0.0 {
                    assert!(n.out[2].abs() > 0.5, "only up and down nozzles");
                }
            }
        }
        // A drift across the screen: a push that way and no twist.
        for push in [[1.0, 0.0], [0.0, -1.0], [-0.6, 0.8]] {
            let levels = jets(&firing([0.0; 3], push), 1.0);
            let (f, t) = net(&levels);
            let wanted = [push[0], -push[1]];
            let along = (f[0] * wanted[0] + f[1] * wanted[1]) / (wanted[0].hypot(wanted[1]) * f[0].hypot(f[1]));
            assert!(along > 0.9, "push {push:?} gave {f:?}");
            assert!(t.iter().all(|v| v.abs() < 1e-3), "push {push:?} twisted {t:?}");
        }
        // Turned, it still picks the right ones in its own frame.
        let turned = Pose { attitude: [0.5, 0.1, -0.1], spin: [1.0, 0.0, 0.0], ..Pose::still(0.0, 0.0, 1.0) };
        let (f, _) = net(&jets(&turned, 1.0));
        assert!(f.iter().all(|v| v.abs() < 1e-3));
        // Nothing fires when nothing is asked, and turns are gated.
        assert!(jets(&Pose::still(0.0, 0.0, 1.0), 1.0).iter().all(|&l| l == 0.0));
        assert!(jets(&firing([1.0, 1.0, 1.0], [0.0; 2]), 0.0).iter().all(|&l| l == 0.0));
    }

    #[test]
    fn a_descent_turns_engine_first_and_both_its_burns_are_retrograde() {
        let mut descents = 0;
        let at = |k: u64, seed: u64, m: &Move, x: f32| maneuver(k, seed, m.start + x);
        for seed in 0..20u64 {
            for k in 0..4u64 {
                let (moves, count) = plan(k, seed);
                for m in moves[..count].iter().filter(|m| m.descent) {
                    descents += 1;
                    // It sinks, and drops back unless already as far back as it goes.
                    assert!(m.delta[5] < 0.0 && m.delta[3] <= 0.0, "it sinks and slows: {m:?}");
                    // Turning engine-first: the side jets, the main engine off.
                    let turning = at(k, seed, m, 0.05);
                    assert!(turning.tip_firing > 0.0 && turning.engine == 0.0);
                    // The first retro burn: fully turned over, main engine on.
                    let retro = at(k, seed, m, (RETRO.0 + RETRO.1) / 2.0);
                    assert!((retro.tip - 1.0).abs() < 1e-4 && retro.engine > 0.8, "retro: {retro:?}");
                    // Still engine-first through the sink, engine off.
                    let coast = at(k, seed, m, (RETRO.1 + SETTLE.0) / 2.0);
                    assert!((coast.tip - 1.0).abs() < 1e-4 && coast.engine == 0.0, "coast: {coast:?}");
                    // The second burn is retrograde too: still turned over.
                    let settle = at(k, seed, m, (SETTLE.0 + SETTLE.1) / 2.0);
                    assert!((settle.tip - 1.0).abs() < 1e-4 && settle.engine > 0.5, "settle: {settle:?}");
                    // Upright again, engine off, by the end.
                    let end = at(k, seed, m, m.length - 0.05);
                    assert!(end.tip.abs() < 1e-3 && end.engine == 0.0, "end: {end:?}");
                    // It sinks and drops back by the move's amounts.
                    let (before, after) = (at(k, seed, m, -0.01).state, at(k, seed, m, m.length + 0.01).state);
                    assert!((after[5] - before[5] - m.delta[5]).abs() < 1e-4 && (after[3] - before[3] - m.delta[3]).abs() < 1e-4);
                }
                // Never deeper than the limit, never back up, and smaller
                // on screen the lower it is.
                let mut last = 0.0f32;
                for i in 0..=500 {
                    let t = i as f32 * FLIGHT_SECONDS / 500.0;
                    let height = maneuver(k, seed, t).state[5];
                    assert!(height >= -MAX_DESCENT - 1e-4 && height <= last + 1e-5);
                    last = height;
                    let p = pose(k as f32 * EVERY.period + t, 1920, 1080, direction::DOWN, EVERY, 1, seed).unwrap();
                    assert!((p.size - 1080.0 * SCREEN_SHARE * height_scale(height)).abs() < 1e-2);
                }
            }
        }
        assert!(descents >= 80, "at least one descent every flyover: {descents} in 80");
        // At the deepest, a third of its size.
        assert!((height_scale(-MAX_DESCENT) - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn for_both_burns_the_engine_points_the_way_it_travels_flat_in_the_picture() {
        // Whichever way the ground moves, during both burns the engine's
        // axis (the lander's own straight down) points along its travel
        // across the SCREEN, lying in the picture: to the top of the screen
        // when the ground moves down. Screen up, in the world, is north and
        // upward, as the camera looks down at 55 degrees.
        let e = CAMERA_ELEVATION_DEGREES.to_radians();
        let screen_up = [0.0, e.sin(), e.cos()];
        for (dir, axis) in [
            (direction::DOWN, screen_up),
            (direction::UP, screen_up.map(|v| -v)),
            (direction::LEFT, [1.0, 0.0, 0.0]),
            (direction::RIGHT, [-1.0, 0.0, 0.0]),
        ] {
            let seed = 4;
            let (moves, count) = plan(0, seed);
            let m = moves[..count].iter().find(|m| m.descent).unwrap();
            for burn in [RETRO, SETTLE] {
                let t = m.start + (burn.0 + burn.1) / 2.0;
                let p = pose(t, 1920, 1080, dir, EVERY, 1, seed).unwrap();
                let r = attitude_matrix(p.attitude);
                let down = [-r[0][2], -r[1][2], -r[2][2]];
                let along = down[0] * axis[0] + down[1] * axis[1] + down[2] * axis[2];
                assert!(along > 0.97, "direction {dir}: engine points {down:?}, wanted {axis:?}");
                assert!(p.engine > 0.5);
            }
        }
    }

    #[test]
    fn exhaust_lingers_after_a_jet_stops_and_the_bell_glows_after_a_burn() {
        let seed = 4;
        let (moves, count) = plan(0, seed);
        let at = |t: f32| pose(t, 1920, 1080, direction::DOWN, EVERY, 1, seed).unwrap();
        // A side jet's pulse: once it stops, its cloud is still there,
        // older, and gone within about half a second.
        let m = moves[..count].iter().find(|m| !m.descent).unwrap();
        let mut seen_after = false;
        for i in 0..200 {
            let t = m.start + i as f32 * 0.005;
            let (now, levels) = (at(t), jets(&at(t), 1.0));
            for n in 0..NOZZLES {
                if levels[n] == 0.0 && now.puffs[n][0] > 0.05 {
                    seen_after = true;
                    assert!(now.puffs[n][1] > 0.0, "a cloud left behind is not brand new");
                }
            }
        }
        assert!(seen_after, "a cloud left after a pulse");
        let quiet = at(m.start - 1.5);
        assert!(quiet.puffs.iter().all(|p| p[0] < 0.3), "only dead-band blips at most before a move");
        // The main engine: cold before a descent, hot after its retro
        // burn, still warm a moment after, cooling.
        let d = moves[..count].iter().find(|m| m.descent).unwrap();
        let before = at(d.start - 0.1).engine_heat;
        let after_retro = at(d.start + RETRO.1 + 0.1).engine_heat;
        let later = at(d.start + RETRO.1 + 3.0).engine_heat;
        assert!(before < 0.05 && after_retro > 0.4 && later < after_retro && later > 0.0, "{before} {after_retro} {later}");
        // And its haze lingers just after it cuts off.
        let cut = at(d.start + RETRO.1 + 0.1);
        assert!(cut.engine == 0.0 && cut.puffs[NOZZLES][0] > 0.1);
    }

    #[test]
    fn the_four_engines_sit_round_the_axis_under_the_lander() {
        for (n, e) in ENGINES.iter().enumerate() {
            let out = e[0].hypot(e[1]);
            assert!((out - 0.255).abs() < 0.01 && (e[2] + 0.778).abs() < 1e-3, "engine {n}: {e:?}");
        }
        // One on each side, a quarter turn apart in pairs: opposite engines
        // are opposite each other.
        for (a, b) in [(0, 2), (1, 3)] {
            assert!((ENGINES[a][0] + ENGINES[b][0]).abs() < 0.01 && (ENGINES[a][1] + ENGINES[b][1]).abs() < 0.01);
        }
    }

    #[test]
    fn the_pods_sit_on_the_corner_columns_just_outside_the_hull() {
        for (centre, radial) in pods() {
            let r = centre[0].hypot(centre[1]);
            assert!((r - POD_RADIUS).abs() < 1e-5 && (radial[0].hypot(radial[1]) - 1.0).abs() < 1e-5);
            // On a diagonal of the lander's own frame (where its legs are).
            let own = (centre[1].atan2(centre[0]).to_degrees() - MODEL_HEADING_DEGREES).rem_euclid(90.0);
            assert!((own - 45.0).abs() < 1e-3, "{own}");
        }
    }

    #[test]
    fn the_textured_lander_comes_with_the_photographs_and_the_drawing_with_the_contours() {
        let f = test_frames();
        let (tex, line) = sample(&f, 0.0, 0.5, 0.5);
        assert!(tex[3] > 0.99 && line < 0.01, "middle of the square: solid, no line");
        let under = [0.3, 0.3, 0.3];
        // Photo view: the lander's own white.
        let photo = composite(under, tex, line, 1.0);
        assert!(photo.iter().all(|&c| c > 0.99));
        // Contour view: no white body, the map darkened toward the ground.
        let chart = composite(under, tex, line, 0.0);
        assert!(chart[0] < under[0] && chart[0] > GROUND[0] - 1e-3);
        // A line pixel, in the contour view, adds ice blue.
        let (tex, line) = sample(&f, 0.0, 3.5 / 16.0, 8.0 / 16.0);
        assert!(line > 0.9);
        let lit = composite(GROUND, tex, line, 0.0);
        assert!(lit[2] > GROUND[2] + 0.3);
    }

    /// A one-triangle model file, laid out as render-lander.py writes it.
    fn tiny_mesh_bytes(texture_size: u32) -> Vec<u8> {
        let mut b = b"LNM1".to_vec();
        for v in [3u32, 3, texture_size] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for i in 0..16 {
            b.extend_from_slice(&(if i % 5 == 0 { 1.0f32 } else { 0.0 }).to_le_bytes());
        }
        for v in [0.0f32, 0.0, 1.0, 15.0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for vertex in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            for v in vertex.iter().chain(&[0.0, 0.0, 1.0, 0.5, 0.5]) {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        for i in [0u32, 1, 2] {
            b.extend_from_slice(&i.to_le_bytes());
        }
        b.extend(std::iter::repeat_n(200u8, (texture_size * texture_size * 4) as usize));
        b
    }

    #[test]
    fn the_model_file_is_read_and_checked() {
        let m = parse_mesh(&tiny_mesh_bytes(16)).unwrap();
        assert_eq!((m.vertices.len(), m.indices.len(), m.texture_size), (24, 3, 16));
        assert_eq!(m.clip[0], 1.0);
        assert_eq!(m.toward_sun, [0.0, 0.0, 1.0]);
        assert_eq!(m.sweep_degrees, 15.0);
        let mut short = tiny_mesh_bytes(16);
        short.pop();
        assert!(parse_mesh(&short).is_err(), "wrong length");
        let mut wild = tiny_mesh_bytes(16);
        let at = 96 + 3 * 32 + 8; // the third index
        wild[at..at + 4].copy_from_slice(&9u32.to_le_bytes());
        assert!(parse_mesh(&wild).is_err(), "a triangle pointing past the vertices");
    }

    #[test]
    fn it_turns_only_while_the_photographs_alone_show() {
        assert_eq!(turn_allowed(0.0), 0.0, "contours: the still blueprint only");
        assert_eq!(turn_allowed(0.5), 0.0, "both at full strength: no turn");
        assert_eq!(turn_allowed(1.0), 1.0, "photographs alone: the whole turn");
        // Part way through the fade, while the drawing still shows at half
        // strength, the model is within a degree of the still (of 15).
        let drawing = |mix: f32| {
            let t = ((mix - 0.5) / 0.5).clamp(0.0, 1.0);
            1.0 - t * t * (3.0 - 2.0 * t)
        };
        for k in 0..=100 {
            let mix = k as f32 / 100.0;
            if drawing(mix) >= 0.5 {
                assert!(turn_allowed(mix) * 15.0 < 1.0, "at mix {mix} the drawing shows at {:.2} and the model is {:.2} degrees off", drawing(mix), turn_allowed(mix) * 15.0);
            }
        }
    }

    #[test]
    fn drawing_touches_only_the_landers_square() {
        let f = test_frames();
        let (w, h) = (64, 64);
        let mut out = vec![0x0012_161Cu32; (w * h) as usize];
        draw(&mut out, w, h, &f, Pose::still(32.0, 32.0, 32.0), 1.0);
        assert_eq!(out[0], 0x0012_161C, "corner untouched");
        assert_eq!(out[(32 * w + 32) as usize], 0x00FF_FFFF, "centre is the lander");
    }
}
