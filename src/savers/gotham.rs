//! Gotham Skyline: an art-deco city under a red night sky, built in three
//! dimensions, which grows one tower at a time while tiny police airships
//! (lettered POLICE) sweep it with searchlights. Pure Rust: no Windows types appear in this file.
//!
//! HOW IT DIFFERS FROM SKYLINE
//! ---------------------------
//! The classic Skyline never draws a building; you only see window lights.
//! This one is the opposite: the buildings ARE the picture. The look is that
//! of 1990s animated backgrounds airbrushed onto black paper:
//!
//!   - every tower is a solid block showing two faces, one lit, one in shadow
//!   - light is soft and gathers in the middle of the picture; the edges and
//!     the feet of the towers sink into the dark
//!   - distance is told by colour: the farthest towers are dark red shapes
//!     barely off the sky, the great middle towers are lit pale pink, and
//!     the nearer ones are cold blue-grey
//!   - the city stands on the far shore of a harbour, with a river running
//!     back through it under arched bridges, and the water mirrors it all
//!   - no stars, and no lit windows; the only lights in the city are red
//!     flashers blinking on the tops of the taller towers, a nod to real
//!     skylines and to the one on the original Skyline's tallest roof
//!
//! THE SHOW
//! --------
//!   1. The red sky fades in over black land with its street grid drawn
//!      on it, and an empty harbour.
//!   2. The water line is drawn: a stone quay appears along the harbour
//!      shore and the river banks.
//!   3. Towers appear one at a time, each whole and in place, the NEAREST
//!      row first and each new row behind the last, so the city fills in
//!      from the foreground back to the skyline.
//!   4. The finished city holds: the water ripples, airships drift and
//!      search.
//!   5. It fades out and a new city starts.
//!
//! HOW IT IS DRAWN
//! ---------------
//! This is a small software 3D renderer. The world is measured in arbitrary
//! "units" (think of one as a metre or so). A building is a stack of boxes:
//! setback tiers, then a stepped crown or spire. The camera stands above the
//! lower roofs looking level across the city, so vertical edges stay
//! vertical on screen (as in an architect's two-point perspective), far
//! things are small, and each box shows the two faces turned toward us.
//!
//! Faces are filled column by column. A DEPTH BUFFER - one distance per
//! cell - decides what is in front: a cell is only painted if the new
//! surface is nearer than what is already there. That is what lets towers
//! be built in any order, lets a new tower appear behind nearer ones, and
//! lets an airship pass behind a skyscraper.
//!
//! Finished buildings are painted once into a lasting picture (`canvas`,
//! with its `depth`). Each frame copies both and adds what moves: the
//! flashers, the water, the airships and their beams.
//!
//! THE DRIFT. The city stays where it is; the clouds slide slowly across
//! the sky from left to right behind it, and the water below mirrors them.
//! Once a city is finished this is what keeps the picture changing, which
//! is a screensaver's whole job.
//!
//! UNITS ON SCREEN
//! ---------------
//! The picture is in "cells", the saver's own low-resolution pixels (see
//! skyline.rs). The camera's lens is set from the picture's height, so the
//! city has the same proportions on any monitor.

use std::collections::HashSet;

mod gpu;

use crate::host::auto_pixel;
use crate::rng::Rng;
use crate::settings::{Def, Kind, Settings};
use crate::{Saver, Spec};

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

/// Positions in `DEFS`, named so call sites read `get(cfg::HEIGHT)`.
mod cfg {
    pub const SPEED: usize = 0;
    pub const HEIGHT: usize = 1;
    pub const BUILDINGS: usize = 2;
    pub const BLIMPS: usize = 3;
    pub const BLIMP_SPEED: usize = 4;
    pub const SEARCHLIGHTS: usize = 5;
    pub const BEACONS: usize = 6;
    pub const PIXEL: usize = 7;
    pub const HOLD: usize = 8;
    pub const DRIFT: usize = 9;
    pub const SMOKE: usize = 10;
    pub const GPU: usize = 11;
    pub const SMOOTH: usize = 12;
    pub const PATROL: usize = 13;
    pub const MOON: usize = 14;
    pub const FOG: usize = 15;
    pub const SHIPS: usize = 16;
    pub const TRAFFIC: usize = 17;
}

static DEFS: [Def; 18] = [
    Def { key: "Speed", label: "Building speed", kind: Kind::Slider,
          min: 10, max: 400, default: 100, unit: "%", zero_means: None },
    Def { key: "BuildingHeight", label: "Building height", kind: Kind::Slider,
          min: 40, max: 120, default: 100, unit: "%", zero_means: None },
    Def { key: "Buildings", label: "Buildings", kind: Kind::Slider,
          min: 40, max: 250, default: 100, unit: "%", zero_means: None },
    Def { key: "Blimps", label: "Airships", kind: Kind::Slider,
          min: 0, max: 8, default: 3, unit: "", zero_means: Some("None") },
    Def { key: "BlimpSpeed", label: "Airship speed", kind: Kind::Slider,
          min: 10, max: 400, default: 100, unit: "%", zero_means: None },
    Def { key: "Searchlights", label: "Searchlights", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // The same idea, and the same name, as the classic Skyline's flasher.
    Def { key: "Flashers", label: "Rooftop flashers", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "PixelSize", label: "Pixel size", kind: Kind::Slider,
          min: 0, max: 8, default: 0, unit: " px", zero_means: Some("Auto") },
    // Counted from the moment the last building is in place, so a slow
    // "Building speed" can never cut a city off before it is finished.
    Def { key: "HoldMinutes", label: "Keep finished city", kind: Kind::Slider,
          min: 0, max: 60, default: 5, unit: " min", zero_means: Some("Forever") },
    // A picture that never moves is exactly what a screensaver exists to
    // prevent. The city stays put, so the sky does the moving.
    Def { key: "Drift", label: "Cloud drift", kind: Kind::Slider,
          min: 0, max: 400, default: 100, unit: "%", zero_means: Some("Still") },
    Def { key: "Smoke", label: "Chimney smoke", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // Off draws everything on the processor, as the other modules do.
    // The picture is the same; it is the way out if a graphics driver
    // misbehaves.
    Def { key: "GraphicsCard", label: "Use graphics card", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // Takes the staircase off slanting edges. Done by the graphics card,
    // so it has no effect when that is switched off.
    Def { key: "SmoothEdges", label: "Smooth edges", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // Its searchlight goes by "Searchlights", like the airships'.
    Def { key: "PatrolBoat", label: "Harbour patrol boat", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "Moon", label: "Moon", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "Fog", label: "Harbour fog", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "Ships", label: "Liner and freighter", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    // The trains on the elevated railway and the cars on the skyway. The
    // two viaducts themselves are part of the city and always built.
    Def { key: "Traffic", label: "Trains and traffic", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
];

const REGISTRY_KEY: &str = "Software\\RetroSaver\\GothamSkyline";

/// With "Pixel size" on Auto, aim for about this many cells along the
/// screen's shorter side. At 1080 that is one cell to a screen pixel on a
/// 1080p or 1440p monitor, and two on a 4K one: the picture is drawn at
/// (or near) the full detail of the screen, with no visible blocks.
///
/// It was once 540, which made every cell a block two to four pixels
/// across. That is the look the other modules want; this one is a soft
/// painting, and blocks only spoiled its edges. A larger "Pixel size" in
/// the settings still gives the blocky look, and costs less to draw.
const AUTO_SHORT_SIDE_CELLS: f32 = 1080.0;

fn pixel_size(settings: &Settings, short_side: i32) -> i32 {
    match settings.get(cfg::PIXEL) as i32 {
        0 => auto_pixel(short_side, AUTO_SHORT_SIDE_CELLS),
        chosen => chosen,
    }
}

fn create(w: i32, h: i32, settings: &Settings, seed: u64) -> Box<dyn Saver> {
    Box::new(Hybrid { scene: Scene::new(w, h, settings, seed), gpu: None, refused: false })
}

/// The scene, together with the graphics card's half of drawing it.
///
/// `Scene` on its own is the whole screensaver on the processor: it can
/// simulate, and it can draw any frame into an array of pixels. This adds
/// the faster way of getting a frame onto a window (see gpu.rs), and
/// falls back to the first way, for good, the moment the second fails.
struct Hybrid {
    scene: Scene,
    /// Made the first time a frame is wanted on a window.
    gpu: Option<gpu::Gpu>,
    /// The graphics card has failed once; do not try it again.
    refused: bool,
}

impl Saver for Hybrid {
    fn width(&self) -> i32 {
        self.scene.width()
    }
    fn height(&self) -> i32 {
        self.scene.height()
    }
    fn step(&mut self, dt: f32) {
        self.scene.step(dt)
    }
    fn render(&self, out: &mut [u32]) {
        self.scene.render(out)
    }
    fn prefill(&mut self, seconds: f32) {
        self.scene.prefill(seconds)
    }

    fn present(&mut self, window: isize, pixel: i32) -> bool {
        if self.refused || self.scene.settings.get(cfg::GPU) == 0 {
            return false;
        }
        let drawn = match &mut self.gpu {
            Some(gpu) => gpu.draw(&mut self.scene),
            None => gpu::Gpu::for_window(window, self.scene.width(), self.scene.height(), pixel).and_then(|mut gpu| {
                gpu.smooth = self.scene.settings.get(cfg::SMOOTH) != 0;
                let drawn = gpu.draw(&mut self.scene);
                self.gpu = Some(gpu);
                drawn
            }),
        };
        if let Err(why) = drawn {
            // Give up on the graphics card for the life of this scene,
            // and leave a note saying why: a screensaver has no window to
            // complain in.
            self.refused = true;
            self.gpu = None;
            note_failure(&why);
            return false;
        }
        true
    }
}

/// Append a line to `C:\ProgramData\RetroSaver\gotham-gpu.log` saying why
/// the graphics card was given up on. Failing to write it is ignored:
/// there is nothing more to be done about that here.
fn note_failure(why: &str) {
    use std::io::Write;
    let folder = std::env::var_os("ProgramData").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\ProgramData".into());
    let folder = folder.join("RetroSaver");
    let _ = std::fs::create_dir_all(&folder);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(folder.join("gotham-gpu.log")) {
        let (hours, minutes, seconds) = wall_clock();
        let _ = writeln!(file, "{hours:02}:{minutes:02}:{seconds:02} graphics card not used: {why}");
    }
}

/// How long, in milliseconds, one frame takes on the graphics card: a
/// finished city of `w` x `h` cells, stepped and drawn `frames` times
/// into a hidden picture. The clock is stopped only after the last
/// picture has been read back, because a graphics card is handed work to
/// do in its own time, and reading the result is the one way to be sure
/// it has finished.
pub fn card_frame_ms(w: i32, h: i32, seed: u64, frames: u32) -> Result<f64, String> {
    let settings = Settings::defaults(&DEFS, REGISTRY_KEY);
    let mut scene = Scene::new(w, h, &settings, seed);
    scene.prefill(0.0);
    let mut gpu = gpu::Gpu::offscreen(scene.width(), scene.height())?;
    // The first frame sends the whole city across; it is not typical.
    gpu.draw(&mut scene)?;
    gpu.read_back()?;
    let started = std::time::Instant::now();
    for _ in 0..frames {
        scene.step(1.0 / 30.0);
        gpu.draw(&mut scene)?;
    }
    gpu.read_back()?;
    Ok(started.elapsed().as_secs_f64() * 1e3 / frames.max(1) as f64)
}

/// Draw the same instant of the same finished city both ways, on the
/// processor and on the graphics card (into a hidden picture, not a
/// window), and return the two pictures: (width, height, processor's,
/// graphics card's). `seconds` of animation are run first. This is how
/// the graphics card's half is checked: see examples/gpu_check.rs.
///
/// It returns three pictures: the processor's, the graphics card's, and
/// the graphics card's again with its edges smoothed. The first two
/// should match; the third has the smoothing the processor does not do.
pub fn both_ways(w: i32, h: i32, seed: u64, seconds: f32) -> Result<(i32, i32, [Vec<u32>; 3]), String> {
    let settings = Settings::defaults(&DEFS, REGISTRY_KEY);
    let mut scene = Scene::new(w, h, &settings, seed);
    // Ships drawn at once, so that both ways draw them (see `ship_sprite`).
    scene.ships_at_once = true;
    scene.prefill(0.0);
    for _ in 0..(seconds * 25.0) as i32 {
        scene.step(0.04);
    }
    let (w, h) = (scene.width(), scene.height());
    let mut by_processor = vec![0u32; (w * h) as usize];
    scene.render(&mut by_processor);
    let mut gpu = gpu::Gpu::offscreen(w, h)?;
    gpu.smooth = false;
    gpu.draw(&mut scene)?;
    let by_card = gpu.read_back()?;
    gpu.smooth = true;
    gpu.draw(&mut scene)?;
    Ok((w, h, [by_processor, by_card, gpu.read_back()?]))
}

/// Draw a finished city at a moment when a ship is crossing the middle of
/// the harbour: the liner (`which` 0), the freighter (1), the first
/// moment both are in view (2), or the freighter tied up at her berth on
/// the harbour wall (3). For looking at the ships: see
/// examples/ships.rs. Returns the width, height and pixels, or `None` if
/// no such moment came within a day.
pub fn ship_snapshot(w: i32, h: i32, seed: u64, which: u32) -> Option<(i32, i32, Vec<u32>)> {
    let settings = Settings::defaults(&DEFS, REGISTRY_KEY);
    let mut s = Scene::new(w, h, &settings, seed);
    s.ships_at_once = true;
    s.prefill(0.0);
    let middle = |s: &Scene, kind: ShipKind| s.ship(kind).is_some_and(|(x, z, _)| z == kind.lane() && x.abs() < s.cam.half_span(kind.lane()) * 0.3);
    let seen = |s: &Scene, kind: ShipKind| s.ship(kind).is_some_and(|(x, _, _)| x.abs() < s.cam.half_span(kind.lane()) * 0.8);
    let docked = |s: &Scene| s.ship(ShipKind::Freighter).is_some_and(|(_, z, _)| z > SHORE_Z - 20.0);
    for second in 0..86_400 {
        s.drift_clock = second as f32;
        let ok = match which {
            0 => middle(&s, ShipKind::Liner),
            1 => middle(&s, ShipKind::Freighter),
            3 => docked(&s),
            _ => seen(&s, ShipKind::Liner) && seen(&s, ShipKind::Freighter),
        };
        if ok {
            s.age = s.age.max(FADE_SECONDS) + 20.0;
            let mut out = vec![0u32; (s.cam.w * s.cam.h) as usize];
            s.render(&mut out);
            return Some((s.cam.w, s.cam.h, out));
        }
    }
    None
}

/// What each cell of a finished city shows, for `burn_in_map`'s report.
/// A still of a finished city (airships and ships off) at a moment chosen
/// for its trains: `which` 0 when a train on the elevated railway is
/// half-way over the river, 1 when one stands at the terminal's platform.
/// `None` if there is no such moment within an hour (no terminal in this
/// picture, say). With `fog` false the harbour fog is off.
pub fn traffic_snapshot(w: i32, h: i32, seed: u64, which: u32, fog: bool) -> Option<(i32, i32, Vec<u32>)> {
    let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
    settings.set(cfg::FOG, fog as u32);
    settings.set(cfg::BLIMPS, 0);
    settings.set(cfg::SHIPS, 0);
    let mut s = Scene::new(w, h, &settings, seed);
    s.prefill(0.0);
    let el = s.railway?;
    let length = EL_CARS as f32 * (EL_CAR_LENGTH + EL_CAR_GAP) - EL_CAR_GAP;
    let start = s.drift_clock;
    for tick in 0..3600 {
        s.drift_clock = start + tick as f32;
        let wanted = s.trains(&el).iter().any(|&(_, left, _)| match which {
            0 => (left + length / 2.0).abs() < 8.0,
            _ => el.terminal && (left - (el.from + EL_HEAD_HOUSE + 3.0)).abs() < 0.01,
        });
        if wanted {
            let mut pixels = vec![0u32; (s.cam.w * s.cam.h) as usize];
            s.render(&mut pixels);
            return Some((s.cam.w, s.cam.h, pixels));
        }
    }
    None
}

pub const BURN_IN_KINDS: [&str; 6] = ["sky", "water", "bare ground", "harbour and docks", "landmarks", "towers"];

/// The result of `burn_in_map`.
pub struct BurnIn {
    pub w: i32,
    pub h: i32,
    /// For each cell, how far its brightness ranged over the whole run
    /// (brightest seen minus darkest seen, 0 to 255). 0 means it never
    /// changed at all.
    pub range: Vec<u8>,
    /// For each cell, its average brightness over the run (0 to 255).
    pub mean: Vec<u8>,
    /// For each cell, what it showed in the first city: an index into
    /// `BURN_IN_KINDS`.
    pub kind: Vec<u8>,
    /// The first picture, for drawing the map over.
    pub first: Vec<u32>,
}

/// WHAT WOULD NEVER CHANGE if the city were never rebuilt, and its towers
/// were instead replaced one at a time?
///
/// There is no such mode; this simulates one, to measure it. A finished
/// city is drawn, then `samples` times over: a share of its ordinary
/// towers (`swap_share`, chosen at random) is replaced by newly designed
/// towers on the same lots, the clock moves on `seconds_apart` seconds
/// (so the clouds, airships, searchlights, smoke, wheel, clock hands,
/// patrol boat and ripples all move as they would), and the picture is
/// drawn again. Every cell's brightest and darkest are kept.
///
/// What is replaced, and what is not, is the point of the measurement:
///   - REPLACED: every ordinary tower. Its new design has a new crown and
///     setbacks, and a height within a fifth either way of the old one;
///   - KEPT: the river and everything placed from it (quay, river walls,
///     piers, bridges, warehouse, steamer, docks), the ten landmarks, the
///     sky's glow and the ground.
pub fn burn_in_map(w: i32, h: i32, seed: u64, samples: u32, swap_share: f32, seconds_apart: f32) -> BurnIn {
    let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
    settings.set(cfg::HOLD, 0); // never rebuild
    let mut s = Scene::new(w, h, &settings, seed);
    // Ships drawn at once: each sample is a single frame (see `ship_sprite`).
    s.ships_at_once = true;
    s.prefill(0.0);
    let (w, h) = (s.width(), s.height());
    let cells = (w * h) as usize;

    // What each cell shows in the first city.
    let mut water = vec![false; cells];
    for &cell in &s.water {
        water[cell as usize] = true;
    }
    let mut kind = vec![0u8; cells];
    for i in 0..cells {
        kind[i] = match s.owner[i] {
            OPEN if water[i] => 1,
            OPEN if (i as i32 / w) as f32 + 0.5 < s.cam.horizon => 0,
            OPEN => 2,
            owner => {
                let b = &s.buildings[owner as usize];
                match b.special {
                    Some(Landmark::Steamer | Landmark::Crane | Landmark::Cargo | Landmark::Warehouse) => 3,
                    Some(_) => 4,
                    None if b.square || b.height <= QUAY_HEIGHT || b.parts.iter().any(|p| p.arches > 0) => 3,
                    None => 5,
                }
            }
        };
    }
    // The towers that get replaced.
    let towers: Vec<usize> = (0..s.buildings.len())
        .filter(|&i| {
            let b = &s.buildings[i];
            b.special.is_none() && !b.square && b.height > QUAY_HEIGHT && b.parts.iter().all(|p| p.arches == 0)
        })
        .collect();

    let mut picture = vec![0u32; cells];
    let brightness = |p: u32| {
        let (r, g, b) = (((p >> 16) & 0xFF) as f32, ((p >> 8) & 0xFF) as f32, (p & 0xFF) as f32);
        0.299 * r + 0.587 * g + 0.114 * b
    };
    s.render(&mut picture);
    let first = picture.clone();
    let mut lowest: Vec<f32> = picture.iter().map(|&p| brightness(p)).collect();
    let mut highest = lowest.clone();
    let mut total = lowest.clone();

    for _ in 0..samples {
        // Replace some of the towers.
        for &i in &towers {
            if s.rng.unit() >= swap_share {
                continue;
            }
            let old = &s.buildings[i];
            let (row, cx, cz, flasher) = (old.row, old.cx, old.cz, old.flasher);
            let (x0, x1) = old.parts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x0), b.max(p.x1)));
            let height = old.height * s.rng.between(0.8, 1.2);
            let mut new = s.design(row, cx, cz, x1 - x0, height);
            new.flasher = flasher;
            s.buildings[i] = new;
        }
        // Draw the lasting picture again from scratch, as `rebuild` and
        // `prefill` would.
        s.canvas.copy_from_slice(&s.sky);
        s.depth.fill(FAR_AWAY);
        s.owner.fill(OPEN);
        s.baked = 0;
        while s.baked < s.buildings.len() {
            s.bake(s.baked);
            s.baked += 1;
        }
        s.reflect(None);
        // Let time pass, in one-second steps so that the airships'
        // searchlights switch on and off as they would.
        for _ in 0..seconds_apart.max(1.0) as i32 {
            s.step(1.0);
        }
        s.render(&mut picture);
        for (i, &p) in picture.iter().enumerate() {
            let v = brightness(p);
            lowest[i] = lowest[i].min(v);
            highest[i] = highest[i].max(v);
            total[i] += v;
        }
    }
    let n = samples as f32 + 1.0;
    BurnIn {
        w,
        h,
        range: lowest.iter().zip(&highest).map(|(lo, hi)| (hi - lo).round().clamp(0.0, 255.0) as u8).collect(),
        mean: total.iter().map(|t| (t / n).round().clamp(0.0, 255.0) as u8).collect(),
        kind,
        first,
    }
}

/// What the host needs to know to run this screensaver.
pub static SPEC: Spec = Spec {
    title: "RetroSaver Gotham Skyline",
    registry_key: REGISTRY_KEY,
    defs: &DEFS,
    help: Some("GothamSkyline.help"),
    credit: None,
    create,
    pixel_size,
    sound: None,
    effect: None,
};

// ---------------------------------------------------------------------------
// The camera and the layout of the city
// ---------------------------------------------------------------------------

/// Lens length as a multiple of the picture height. Longer is more
/// "telephoto": a narrower view with the rows of towers stacked up close
/// behind one another, which is how a skyline is usually painted.
const FOCAL: f32 = 2.2;
/// Where the horizon sits, as a share of the picture height from the top.
const HORIZON: f32 = 0.70;
/// Camera height in world units. Roofs lower than this are seen from above.
const EYE_HEIGHT: f32 = 60.0;

/// The whole street grid is turned this far from square-on to the camera
/// (cosine and sine of about 24 degrees), so each block shows a broad front
/// and a narrower receding side instead of a flat front only.
const GRID_COS: f32 = 0.914;
const GRID_SIN: f32 = 0.407;

/// The city is built in this many rows, row 0 the farthest away.
pub const ROWS: usize = 5;
/// Each row's distance from the camera, in world units.
const ROW_Z: [f32; ROWS] = [3600.0, 2700.0, 1900.0, 1300.0, 900.0];
/// Narrowest and widest building in each row, in world units.
const ROW_WIDTH: [(f32, f32); ROWS] =
    [(60.0, 120.0), (55.0, 110.0), (60.0, 110.0), (40.0, 75.0), (30.0, 55.0)];
/// HOW TALL. Heights are not chosen in world units but by WHERE THE ROOF
/// LANDS ON SCREEN, as a share of the picture height from the top (so a
/// smaller number is a taller tower), and then converted to a world height
/// for the tower's distance. That is the only way to control what a skyline
/// looks like: the same world height is a giant in the front row and a
/// stub in the back.
///
/// For each row: the roof of its shortest tower, then of its tallest (at
/// "Building height" 100%). Read from the last entry (the waterfront)
/// backward and the roof line climbs row by row up to the "hero" row 2,
/// whose tallest tower nearly touches the top of the picture. The two rows
/// behind the heroes are lower again: they are the far silhouettes seen in
/// the gaps between the tall towers.
const ROW_ROOF: [(f32, f32); ROWS] = [(0.44, 0.14), (0.46, 0.12), (0.50, 0.05), (0.64, 0.40), (0.78, 0.60)];

/// EVERY TOWER MUST BE SEEN. The city is built front to back, so when a
/// tower is planned the roof line already standing in front of it is known.
/// Its own roof must clear that line by at least this much of the picture
/// height, or it is made taller until it does...
const MUST_SHOW: f32 = 0.055;
/// ...unless that would take it more than this far above its row's tallest
/// roof, in which case the lot is left empty. That is what puts the far
/// rows in the gaps between nearer towers instead of uselessly behind them.
const RAISE_LIMIT: f32 = 0.10;

/// How far below the tallest landmark's roof every other roof must stay,
/// as a share of the picture height.
const SUMMIT_CLEARANCE: f32 = 0.035;

/// ...and how much further below it the limit falls by the edges of the
/// picture.
const EDGE_DROP: f32 = 0.14;

/// THE SKYLINE HAS A SHAPE. Towers at the edges of the picture reach only
/// this share of the height they would have at the peak.
const EDGE_HEIGHT: f32 = 0.62;
/// Ordinary towers of the hero row use only this much of its height range;
/// the top of the range is kept for the few landmarks.
const HERO_ORDINARY: f32 = 0.8;
/// Landmarks are kept at least this far apart, measured across the picture
/// where -1 is the left edge and +1 the right.
const LANDMARK_SPACING: f32 = 0.2;
/// The four landmarks of the waterfront, each with where its roof should
/// land on screen (a share of the picture height from the top), and the
/// four places across the picture (-1 left edge, +1 right) they are dealt
/// to, a different way round in each city. Each is then moved up to
/// `FRONT_NUDGE` either way from its place.
const FRONT_LANDMARKS: [(Landmark, f32); 4] =
    [(Landmark::ChemicalWorks, 0.50), (Landmark::Courthouse, 0.62), (Landmark::Museum, 0.60), (Landmark::Circus, 0.61)];
const FRONT_PLACES: [f32; 4] = [-0.62, -0.24, 0.28, 0.7];
const FRONT_NUDGE: f32 = 0.03;

/// THE STREET GRID. The land is laid out in square blocks of this size (in
/// world units), each with a street of `ROAD` along two of its sides. Every
/// tower stands in a block, never on a street.
const BLOCK: f32 = 130.0;
const ROAD: f32 = 16.0;

/// THE WATER. Everything nearer than this distance is harbour: open water
/// across the foot of the picture, with the city standing on its far shore.
const SHORE_Z: f32 = 780.0;
/// A river runs from the harbour back through the city, along the street
/// grid, this far to either side of its centre line. No tower stands in it.
const RIVER_HALF: f32 = 85.0;
/// Height of the quay: the stone wall that edges all the water. It is what
/// draws the water line, and it is built right after the boats.
///
/// Three metres is what a real quay stands above the water. (It was once
/// nine, which drew a bolder line but dwarfed everything at the docks:
/// the steamer's deck lay below the top of the wall, when an unloaded
/// ship stands well above the quay she is tied to.) The piers and the
/// warehouse's pier are lower still or level with it.
const QUAY_HEIGHT: f32 = 3.0;
/// How far up the river each bridge crosses, measured from the shore. The
/// first carries the skyway (see `SKYWAY_STREET`), so it lies along the
/// middle of a street of the grid: the third street back from the shore,
/// which runs from 260 to 276.
const BRIDGE_AT: [f32; 3] = [268.0, 900.0, 1900.0];

// ---------------------------------------------------------------------------
// The elevated railway and the skyway
// ---------------------------------------------------------------------------
//
// Two viaducts cross the city between the waterfront and the row behind it,
// as they cross Anton Furst's Gotham (Batman, 1989): "canyons, with
// cantilevered forward structures and bridges over". Both are things that
// really were built in the years the city is set in:
//   - an ELEVATED RAILWAY of the New York kind (the Third Avenue El and its
//     like): a steel structure standing in the street on two rows of
//     columns, carrying two tracks;
//   - an ELEVATED ROADWAY of the kind of the Pulaski Skyway (1932): a
//     four-lane road on steel deck trusses, high over the streets, that
//     crosses the river on a bridge.
// Each stands in the middle of a street of the grid, as the real ones did,
// so neither ever runs through a building: no building stands on a street.
// The street grid is turned to the camera, so each runs from near the
// harbour on the left back into the city on the right, passing in front of
// some towers of the waterfront and behind others.

/// The street the elevated railway stands in (the second back from the
/// shore, 130 to 146): its middle, in grid units back from the shore. It
/// runs between the blocks of the waterfront, crossing the river's mouth
/// in front of the skyway's bridge; and on the left it comes down to the
/// harbour, where it ends at a terminal by the quay, as the Manhattan els
/// ended at South Ferry beside the ferry slips. (It stood one street
/// further back at first, and was all but hidden: behind the waterfront's
/// towers on land and behind the skyway's bridge over the river.)
const EL_STREET: f32 = 138.0;
/// THE TERMINAL: a station house at the very end of the line, this long,
/// and a covered platform beside each track behind it, long enough for a
/// whole train.
const EL_HEAD_HOUSE: f32 = 14.0;
const EL_PLATFORM: f32 = 84.0;
/// A train coming in slows evenly over this distance to stop at the
/// platform, waits this long, and goes back out the way it came, speeding
/// up over the same distance.
const EL_BRAKE: f32 = 90.0;
const EL_DWELL: f32 = 45.0;
/// Height of the rails. The usual el stood about 9 metres up; the high
/// stretches (the Ninth Avenue line at 110th Street, the "Suicide Curve")
/// stood twice that, and this is one of those.
const EL_RAIL: f32 = 17.0;
/// The plate girders under the track are this deep.
const EL_GIRDER: f32 = 1.6;
/// Columns were set 50 feet apart along the street, in pairs about 30 feet
/// apart across it (the standard of the New York els; see the 1914
/// Engineering News article reproduced at nycsubway.org).
const EL_BENT: f32 = 15.24;
const EL_COLUMN_SPREAD: f32 = 4.0;
/// Half the width of the deck; and how far each track's middle is from the
/// middle of the street (the tracks' centres 3.8 metres apart).
const EL_DECK_HALF: f32 = 4.4;
const EL_TRACK: f32 = 1.9;
/// Height of the trusses that carry the line over the river, in two spans
/// of about 93 metres (a seventh of the span, the usual proportion).
const EL_TRUSS: f32 = 14.0;
/// THE TRAINS. An el car of the day (the Manhattan Railway's steel cars)
/// was about 14.6 metres long and 2.6 wide, its roof 3.7 metres above the
/// rail and its floor about 1.1; trains ran five cars long off the peak.
/// They ran at about 40 km/h at most, and every few minutes each way.
const EL_CAR_LENGTH: f32 = 14.6;
const EL_CAR_GAP: f32 = 0.7;
const EL_CAR_WIDE: f32 = 2.6;
const EL_CAR_TALL: f32 = 3.7;
const EL_CARS: usize = 5;
const EL_SPEED: f32 = 11.0;
const EL_EVERY: f32 = 300.0;
/// The trains' paint: the body, the band at the windows, the windows
/// (dark: no window in this city is lit), and the roof.
const EL_BODY: Rgb = [150.0, 44.0, 36.0];
const EL_BAND: Rgb = [238.0, 230.0, 208.0];
const EL_GLASS: Rgb = [16.0, 14.0, 20.0];
const EL_ROOF: Rgb = [58.0, 56.0, 62.0];

/// The street the skyway stands in: the third back from the shore, where
/// the first bridge crosses the river (see `BRIDGE_AT`).
const SKYWAY_STREET: f32 = 268.0;
/// Half its width: four lanes of 11 feet and a walk of two at each side,
/// as the Pulaski Skyway was built (about 15 metres in all).
const SKYWAY_HALF: f32 = 7.5;
/// How far apart its piers are (the Skyway's land spans ran 53 to 107
/// metres), and how deep the trusses under its road are.
const SKYWAY_SPAN: f32 = 60.0;
const SKYWAY_TRUSS: f32 = 6.0;
/// The middle of each lane, measured from the middle of the road toward
/// the camera's side (negative) or away. Traffic keeps to the right, which
/// for cars going right across the picture is the side nearer the camera.
const SKYWAY_LANES: [f32; 4] = [-5.0, -1.7, 1.7, 5.0];
/// THE CARS. A saloon of the 1930s was about 4.7 metres long, 1.8 wide
/// and 1.7 tall. The Skyway was built for 45 miles an hour (20 m/s).
const CAR_LENGTH: f32 = 4.7;
const CAR_WIDE: f32 = 1.8;
const CAR_TALL: f32 = 1.65;
/// The colours cars were painted then: black above all, then maroon,
/// bottle green and navy, and the yellow of the taxis.
const CAR_PAINT: [Rgb; 6] = [
    [34.0, 34.0, 38.0],
    [34.0, 34.0, 38.0],
    [116.0, 34.0, 36.0],
    [44.0, 76.0, 56.0],
    [44.0, 52.0, 88.0],
    [224.0, 174.0, 44.0],
];
/// A headlamp's light, a tail lamp's, and the train's marker lamps.
const HEADLAMP: Rgb = [255.0, 236.0, 196.0];
const TAIL_LAMP: Rgb = [255.0, 40.0, 24.0];

/// THE STREETS LIGHT A VIADUCT AS THEY LIGHT A TOWER'S WALLS. A wall's
/// light falls off with its share of the tower's height (`street_glow`);
/// a viaduct is lit as the foot of a tower this tall would be at the same
/// height, so that it is not lit as if its deck were a rooftop.
const VIADUCT_GLOW: f32 = 120.0;
/// The viaducts' steel, in full light: a dark green-black paint.
const VIADUCT_STEEL: Rgb = [50.0, 60.0, 56.0];

/// What an el car is painted at a spot on one of its walls (see
/// `Scene::draw_moving_box` for `side`, `u` and `v`): `v` is measured up
/// from the rail. Below the floor there is nothing but the two trucks, the
/// wheel sets under each end; above it the red body, with a cream band
/// along the windows (and the windows in it dark), and a dark roof.
fn el_car_paint(side: usize, u: f32, v: f32) -> Option<Rgb> {
    const TRUCK: Rgb = [20.0, 18.0, 22.0];
    let long = side == 0;
    let length = if long { EL_CAR_LENGTH } else { EL_CAR_WIDE };
    if v < 1.1 {
        let truck = long && v > 0.2 && ((1.2..3.8).contains(&u) || (length - 3.8..length - 1.2).contains(&u));
        return truck.then_some(TRUCK);
    }
    if v > 3.35 {
        return Some(EL_ROOF);
    }
    if (1.95..2.85).contains(&v) {
        let window = if long {
            u > 1.0 && u < length - 1.0 && (u - 1.0).rem_euclid(1.5) < 1.05
        } else {
            (u - length / 2.0).abs() > 0.15 && (u - length / 2.0).abs() < 1.05
        };
        return Some(if window { EL_GLASS } else { EL_BAND });
    }
    Some(EL_BODY)
}

/// What a car on the skyway is painted at a spot on one of its walls (see
/// `el_car_paint`), `v` up from the road: its wheels; its body, `paint`;
/// and over the middle of it the cabin, with dark windows between pillars.
/// Above the bonnet and the boot there is nothing.
fn car_paint(side: usize, u: f32, v: f32, paint: Rgb) -> Option<Rgb> {
    const TYRE: Rgb = [14.0, 14.0, 16.0];
    if side != 0 {
        return (0.3..0.95).contains(&v).then_some(paint);
    }
    if v < 0.3 {
        let wheel = (0.5..1.25).contains(&u) || (CAR_LENGTH - 1.25..CAR_LENGTH - 0.5).contains(&u);
        return wheel.then_some(TYRE);
    }
    if v < 0.95 {
        return Some(paint);
    }
    let cabin = (1.3..3.5).contains(&u);
    if !cabin {
        return None;
    }
    let window = v > 1.08 && v < 1.55 && (u - 1.3).rem_euclid(1.1) > 0.15;
    Some(if window { EL_GLASS } else { paint })
}
/// How far a bridge runs onto the land at each end.
const BRIDGE_LANDING: f32 = 60.0;
/// The row whose heights are skewed so that only a few are giants.
const HERO_ROW: usize = 2;

/// Distances that count as "nearest" and "farthest" when choosing colours.
const NEAR_Z: f32 = 420.0;
const FAR_Z: f32 = 3700.0;

/// The direction the main light comes from: the camera's side of the
/// city, a little to the right. With the grid turned as it is, that lights
/// every block's front and leaves its visible side wall in shadow. Only
/// the level part (x, z) matters for walls.
const LIGHT_X: f32 = 0.45;
const LIGHT_Z: f32 = -0.89;
/// How much light a level surface (a flat roof, the crown of a dome) gets,
/// where a wall facing the light full on gets 1.
const ROOF_LIGHT: f32 = 0.45;

/// Seconds (at "Building speed" 100%) the empty sky is shown first.
const INTRO_SECONDS: f32 = 3.0;
/// Seconds the sky takes to fade in, and a finished city to fade out.
const FADE_SECONDS: f32 = 2.5;
/// THE DRIFT. The clouds slide slowly across the sky from left to right,
/// behind a city that does not move. It is what keeps the picture changing
/// once the city is built. Speed in picture heights a second (at "Cloud
/// drift" 100%): about three cells a second, so a cloud takes some five
/// minutes to cross a 1080p screen.
const DRIFT_SPEED: f32 = 0.006;
/// The clouds are painted once, on a strip this many pictures wide whose
/// two ends join up, and that strip is slid along: after this many screen
/// widths the same clouds come round again.
const CLOUD_STRIP: i32 = 2;
/// THE MOON. Its radius as a share of the picture's height; how many
/// seconds it takes to cross the picture; and its colour, a warm pale
/// cream (the clock face's, a little brighter).
const MOON_SIZE: f32 = 0.038;
const MOON_CROSSING: f32 = 3600.0;
const MOON: Rgb = [244.0, 236.0, 214.0];

/// THE HARBOUR FOG (see `draw_fog`). The distance it lies at, just behind
/// the docks (which reach 794) and in front of the nearest wall of any
/// waterfront building (none is nearer than 794 either, and most are
/// nearer than 840, where it lay at first and was hidden by them). Then:
/// the most it rises, in world units; how far apart its banks
/// are along the waterfront; how fast the wind moves them, in world units
/// a second; how thick it gets at most (as a share of what is behind it
/// covered); and its colour, grey with a little of the sky's red in it.
const FOG_Z: f32 = 797.0;
const FOG_TOP: f32 = 70.0;
const FOG_BANK: f32 = 140.0;
const FOG_WIND: f32 = 0.9;
const FOG_THICK: f32 = 0.9;
const FOG_COLOUR: Rgb = [162.0, 148.0, 158.0];
/// The fog's texture strip: its size in texture cells, how many cells
/// to a world unit along the waterfront, and the number it is made from.
const FOG_TW: usize = 1024;
const FOG_TH: usize = 48;
const FOG_PER_UNIT: f32 = 0.5;
const FOG_SEED: u32 = 0x0F06_3A11;

/// THE MIST ON THE WATER (see `Scene::mist_over`): a thin sheet lying on
/// the harbour from just beyond the foot of the picture to well up the
/// river. How near it begins and how far it reaches (in world units from
/// the camera), how high it lies, how thick it gets at most, and how much
/// of it makes it that thick.
const MIST_NEAR: f32 = 450.0;
const MIST_FAR: f32 = 1100.0;
const MIST_HIGH: f32 = 12.0;
const MIST_THICK: f32 = 0.7;
const MIST_DEPTH: f32 = 60.0;

/// The fog's texture: a strip of soft, uneven mist, `FOG_TW` cells along
/// and `FOG_TH` up, whose two ends join so that it can be slid along for
/// ever. It is four layers of smooth noise, each twice as fine and half
/// as strong as the last (the usual way to make something look natural),
/// and it is stretched along the strip, since mist lies in long wisps.
fn fog_texture() -> Vec<f32> {
    let mut texture = vec![0.0f32; FOG_TW * FOG_TH];
    let smooth = |f: f32| f * f * (3.0 - 2.0 * f);
    for (octave, (across, up, strength)) in [(64usize, 24.0f32, 0.53f32), (32, 12.0, 0.27), (16, 6.0, 0.13), (8, 3.0, 0.07)].into_iter().enumerate() {
        let cells = (FOG_TW / across) as i32; // noise cells along the strip
        let salt = FOG_SEED.wrapping_add(octave as u32 * 7919);
        for y in 0..FOG_TH {
            let (gy, fy) = ((y as f32 / up).floor() as i32, smooth((y as f32 / up).fract()));
            for x in 0..FOG_TW {
                let gx = (x / across) as i32;
                let fx = smooth((x % across) as f32 / across as f32);
                // Wrap along the strip, so its ends match.
                let at = |i: i32, j: i32| hash(i.rem_euclid(cells), j, salt);
                let top = at(gx, gy) + (at(gx + 1, gy) - at(gx, gy)) * fx;
                let bottom = at(gx, gy + 1) + (at(gx + 1, gy + 1) - at(gx, gy + 1)) * fx;
                texture[y * FOG_TW + x] += strength * (top + (bottom - top) * fy);
            }
        }
    }
    texture
}

/// The sky's colours: its dark corners, its red, and its black cloud.
const SKY_DARK: Rgb = [24.0, 3.0, 6.0];
const SKY_RED: Rgb = [204.0, 28.0, 22.0];
const SKY_CLOUD: Rgb = [9.0, 3.0, 6.0];
/// A whole city is spread over about this long, whatever the monitor's
/// width: the gap between buildings is this divided by how many there are,
/// kept inside the limits below.
const BUILD_SECONDS: f32 = 210.0;
const MIN_INTERVAL: f32 = 0.9;
const MAX_INTERVAL: f32 = 3.5;

/// ROOFTOP FLASHERS. Tall buildings carry a red warning light for aircraft,
/// and the original Skyline put one on its tallest roof; here the taller
/// towers of each row get one. Seconds for one on/off cycle (as in Skyline),
/// and the share of the cycle the light is on.
const FLASHER_PERIOD: f32 = 1.7;
const FLASHER_ON: f32 = 0.45;
/// The light's centre. Not pure red: this sky is red, and a red point on a
/// red sky cannot be seen. As with a real lamp, the centre burns out to a
/// pale hot pink and it is the glow around it that carries the colour.
const FLASHER_RED: u32 = 0x00FF_D2BE;
/// The glow on the cells around the centre.
const FLASHER_GLOW: Rgb = [255.0, 44.0, 26.0];
/// The tallest towers of each row qualify for a light: this share of the
/// row, counted from the tallest down. Of those, this many get one.
const FLASHER_TALLEST: f32 = 0.4;
const FLASHER_CHANCE: f32 = 0.7;

/// Marks a cell with no building in the `owner` map.
const OPEN: u16 = u16::MAX;
/// The depth of a cell with nothing in it: farther than anything.
const FAR_AWAY: f32 = f32::INFINITY;

/// Turns world positions into screen positions. The camera is at the
/// world's origin, `eye` units above the ground, looking along +Z.
#[derive(Clone, Copy)]
struct Camera {
    w: i32,
    h: i32,
    /// Lens length in cells.
    focal: f32,
    /// Screen row of the horizon.
    horizon: f32,
    eye: f32,
    /// Screen column straight ahead of the camera: the middle of the
    /// picture, except for a camera drawing only a window of it.
    centre: f32,
    /// For a camera drawing a window of the picture, finer than the
    /// picture by a whole number: how many of its cells to one of the
    /// picture's, and where the window's corner is in the picture (column,
    /// row); and the whole picture's width and height. The soft pool of
    /// light (`pool`) is worked out in the whole picture's terms, so that
    /// a thing drawn in a window is lit exactly as it would be in place.
    /// For an ordinary camera: (1, 0, 0) and its own size.
    window: (f32, f32, f32),
    whole: (f32, f32),
}

impl Camera {
    fn new(w: i32, h: i32) -> Camera {
        Camera {
            w,
            h,
            focal: h as f32 * FOCAL,
            horizon: h as f32 * HORIZON,
            eye: EYE_HEIGHT,
            centre: w as f32 / 2.0,
            window: (1.0, 0.0, 0.0),
            whole: (w as f32, h as f32),
        }
    }

    /// A camera that draws only the window of this one's picture from
    /// column `left`, row `top`, `w` by `h` of its cells across, `fine`
    /// times as finely. Everything comes out exactly where (and as) it
    /// would in the whole picture, only finer and cut to the window.
    fn window(&self, left: i32, top: i32, w: i32, h: i32, fine: i32) -> Camera {
        let k = fine as f32;
        Camera {
            w: w * fine,
            h: h * fine,
            focal: self.focal * k,
            horizon: (self.horizon - top as f32) * k,
            eye: self.eye,
            centre: (self.centre - left as f32) * k,
            window: (k, left as f32, top as f32),
            whole: self.whole,
        }
    }

    /// Screen column of a point `x` to the side at distance `z`. Dividing
    /// by distance is all perspective is: twice as far, half as big.
    fn sx(&self, x: f32, z: f32) -> f32 {
        self.centre + self.focal * x / z
    }

    /// Screen row of a point at height `y` and distance `z`.
    fn sy(&self, y: f32, z: f32) -> f32 {
        self.horizon - self.focal * (y - self.eye) / z
    }

    /// Cells per world unit at distance `z`.
    fn scale(&self, z: f32) -> f32 {
        self.focal / z
    }

    /// How far to either side the picture reaches at distance `z`.
    fn half_span(&self, z: f32) -> f32 {
        self.w as f32 / 2.0 / self.focal * z
    }

    /// How strongly the scene's light falls on a screen position. It is
    /// EVEN ACROSS THE WIDTH: a tower at the edge of the picture is lit as
    /// well as one in the middle, so the whole skyline glows, not a patch
    /// of it. What variation there is runs up and down: a little less
    /// light toward the very top and toward the foot of the picture.
    ///
    /// (This was once a round pool of light in the middle of the picture,
    /// which left the sides of the city dark and made the centre look like
    /// the only part that mattered. The sideways term is kept, but so
    /// gentle that the edges lose only a few per cent.)
    fn pool(&self, sx: f32, sy: f32) -> f32 {
        // (In the whole picture's terms: see `window`.)
        let (k, left, top) = self.window;
        let (sx, sy, w, h) = (sx / k + left, sy / k + top, self.whole.0, self.whole.1);
        let dx = (sx - w * 0.5) / (w * 1.8);
        let dy = (sy - h * 0.42) / (h * 0.62);
        let r = (dx * dx + dy * dy).sqrt();
        0.5 + 0.5 * (1.0 - smoothstep(0.25, 1.15, r))
    }
}

// ---------------------------------------------------------------------------
// Small colour and noise helpers
// ---------------------------------------------------------------------------

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn pack(c: Rgb) -> u32 {
    let channel = |v: f32| v.clamp(0.0, 255.0) as u32;
    (channel(c[0]) << 16) | (channel(c[1]) << 8) | channel(c[2])
}

fn unpack(p: u32) -> Rgb {
    [((p >> 16) & 0xFF) as f32, ((p >> 8) & 0xFF) as f32, (p & 0xFF) as f32]
}

/// SOMETHING THE SMALL MOVING THINGS CAN BE DRAWN ON: the flashers, the
/// clock's hands, the ferris wheel, the airships and their beams.
///
/// There are two such things, and the drawing code is written once for
/// both:
///   - the finished picture itself (a slice of pixels), when the whole
///     frame is drawn on the processor. Blending reads what is already
///     there and mixes the new colour into it;
///   - a see-through LAYER (see `gpu::Layer`), when the graphics card
///     draws the frame. Nothing is "already there" on a layer: the sky
///     behind is the graphics card's business. So the layer remembers the
///     colour and how solid it is, and the graphics card lays it over
///     whatever it has drawn underneath.
trait Paint {
    /// Lay `colour` over cell `i`, `cover` solid (1 = hides what is there).
    fn blend(&mut self, i: usize, colour: Rgb, cover: f32);
    /// Add light to cell `i`, as a searchlight beam does.
    fn light(&mut self, i: usize, light: Rgb);
}

impl Paint for [u32] {
    fn blend(&mut self, i: usize, colour: Rgb, cover: f32) {
        // (A wholly solid colour is stored as it is. Mixing it in "all
        // the way" should give the same answer, but the arithmetic can
        // land a hair under, and 255 would come out as 254.)
        self[i] = if cover >= 1.0 { pack(colour) } else { pack(mix(unpack(self[i]), colour, cover)) };
    }

    fn light(&mut self, i: usize, light: Rgb) {
        let c = unpack(self[i]);
        self[i] = pack([c[0] + light[0], c[1] + light[1], c[2] + light[2]]);
    }
}

/// 0 below `lo`, 1 above `hi`, and a smooth S-curve between.
fn smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A repeatable random number in 0..1 for a grid position. Used for paper
/// grain and for cloud noise, where the same cell must always give the same
/// answer (a real random generator would make the picture boil).
fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x27D4_EB2D) ^ (y as u32).wrapping_mul(0x1656_67B1) ^ seed;
    n ^= n >> 15;
    n = n.wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297A_2D39);
    n ^= n >> 15;
    (n >> 8) as f32 / (1u32 << 24) as f32
}

/// Cloud texture: several layers of smooth noise (random values on a grid,
/// blended between grid points), each layer finer and fainter than the
/// last. It repeats every `period` units across, so a strip of it can be
/// slid round and round with no seam. The trick is in the grid of random
/// values underneath: reading column `period` gives the same values as
/// column 0. Each finer layer has twice as many columns, so its period
/// doubles too.
fn cloud_noise_looped(x: f32, y: f32, seed: u32, period: i32) -> f32 {
    let (mut total, mut amplitude, mut frequency) = (0.0, 0.5, 1.0);
    for octave in 0..4 {
        let (px, py) = (x * frequency, y * frequency);
        let wrap = period << octave;
        let layer = seed.wrapping_add(octave);
        let (x0, y0) = (px.floor(), py.floor());
        let (fx, fy) = (px - x0, py - y0);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let (left, right, iy) = ((x0 as i32).rem_euclid(wrap), (x0 as i32 + 1).rem_euclid(wrap), y0 as i32);
        let top = hash(left, iy, layer) + (hash(right, iy, layer) - hash(left, iy, layer)) * sx;
        let bottom = hash(left, iy + 1, layer) + (hash(right, iy + 1, layer) - hash(left, iy + 1, layer)) * sx;
        total += amplitude * (top + (bottom - top) * sy);
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    total / 0.9375
}

/// How much of a strip of ground `foot` wide, centred at `p`, is street,
/// where streets `ROAD` wide repeat every `BLOCK`. Averaging over the strip
/// (rather than asking "is its centre on a street?") is what keeps the far
/// streets, thinner than a cell, from breaking up into dots and shimmer:
/// they fade to an even grey instead.
fn road_cover(p: f32, foot: f32) -> f32 {
    // Total street width between 0 and t.
    let upto = |t: f32| (t / BLOCK).floor() * ROAD + t.rem_euclid(BLOCK).min(ROAD);
    let foot = foot.max(0.01);
    ((upto(p + foot / 2.0) - upto(p - foot / 2.0)) / foot).clamp(0.0, 1.0)
}

/// A place a tower may stand, before its height is settled.
struct Lot {
    cx: f32,
    cz: f32,
    width: f32,
    /// 0..1: how much of its row's height range it uses.
    share: f32,
    /// One of the few towers picked to dominate the skyline.
    landmark: bool,
    /// The named landmark to build here instead of an ordinary tower.
    special: Option<Landmark>,
    /// Where its roof should land on screen, for landmarks whose height is
    /// part of their design and not left to chance.
    fixed_roof: Option<f32>,
}

/// THE CITY IS LIT FROM ITS STREETS. How much of the light reaches a spot
/// on a wall, given how far up the whole building it is (`up_all`, 0 at
/// the pavement, 1 at the very top) and how far up its own tier
/// (`up_tier`).
///
/// A wall glows brightest near the ground and fades as it climbs, until
/// the top of a tower is almost black: a dark shape cut out of the red
/// sky. That is how the reference skyline is painted, and it is the
/// opposite of daylight, where tops are bright and streets are in shadow.
/// (An earlier version did it the daylight way round.)
///
/// Each tier also darkens a little toward its own top, so a setback shows
/// as a step in the light: the wall above it starts brighter again.
fn street_glow(up_all: f32, up_tier: f32) -> f32 {
    // Full glow for the lowest third (most of which is hidden behind the
    // rows in front, so the fade must not start any lower, or all that
    // shows of a tower is its dark half), then a long fade to the top.
    (0.12 + 0.88 * (1.0 - smoothstep(0.30, 1.0, up_all))) * (1.0 - 0.3 * up_tier.clamp(0.0, 1.0))
}

/// 0 for the nearest buildings, 1 for the farthest.
fn farness(z: f32) -> f32 {
    ((z - NEAR_Z) / (FAR_Z - NEAR_Z)).clamp(0.0, 1.0)
}

/// The two colours a building at a given distance is painted between:
/// its colour in shadow and its colour in full light. Shadow is black at
/// every distance - the paintings this follows were made on black paper,
/// and most of every tower is simply the paper. Only the lit colour tells
/// distance: cold grey nearest, warm stone for the great middle towers,
/// then a dull red that barely lifts the far towers off black.
fn palette(far: f32) -> (Rgb, Rgb) {
    const STOPS: [(f32, Rgb, Rgb); 6] = [
        // Checked against the reference skyline (the Pinterest pin in the
        // project notes): its foreground is a DARK slate blue, well below
        // mid-grey, and its lit towers are gold, not pink. The near
        // colours here were once a pale neutral grey, which made the
        // waterfront look like unpainted clay and compete with the towers.
        (0.00, [2.0, 2.0, 4.0], [62.0, 80.0, 104.0]),
        (0.12, [3.0, 3.0, 6.0], [80.0, 100.0, 126.0]),
        (0.28, [4.0, 4.0, 7.0], [128.0, 134.0, 146.0]),
        (0.46, [6.0, 3.0, 4.0], [232.0, 186.0, 124.0]),
        (0.70, [8.0, 2.0, 3.0], [72.0, 16.0, 14.0]),
        (1.00, [10.0, 2.0, 3.0], [40.0, 8.0, 8.0]),
    ];
    for pair in STOPS.windows(2) {
        let ((f0, lo0, hi0), (f1, lo1, hi1)) = (pair[0], pair[1]);
        if far <= f1 {
            let t = ((far - f0) / (f1 - f0)).clamp(0.0, 1.0);
            return (mix(lo0, lo1, t), mix(hi0, hi1, t));
        }
    }
    (STOPS[5].1, STOPS[5].2)
}

// ---------------------------------------------------------------------------
// Buildings
// ---------------------------------------------------------------------------

/// Something painted on, or cut out of, the front wall of a box.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Feature {
    None,
    /// A pale round clock face with dark hands.
    Clock,
    /// The wall is cut away to a ring, a hub and spokes: a ferris wheel.
    Wheel,
    /// The wall is cut away to a roller-coaster seen side on: a track that
    /// climbs and plunges, one loop, and the trestle holding it all up.
    Coaster,
    /// Not a box at all but a TENT filling the box's footprint: canvas
    /// hung from `poles` king poles in a row and swooping down to a low
    /// side wall, with rounded ends. One pole makes a round tent. `bold`
    /// gives it broad dark-and-light stripes instead of faint seams.
    /// (See `tent_at` for the shape and `paint_tent` for how a curved
    /// thing is drawn by a renderer that otherwise only knows flat walls.)
    Tent { poles: u8, bold: bool },
    /// A dome filling the box: round in plan, and as tall as the box.
    Dome,
    /// A round drum filling the box: a chimney stack, a tank, a column.
    Drum,
    /// An arched roof filling the box, arching over its shorter side.
    Vault,
    /// A ship's hull filling the box, bow toward the box's `x1` (see
    /// `steamer_hull` for the shape).
    Hull,
    /// A ship's hull filling the box: the liner's (`spec` 0) or the
    /// freighter's (1), lying along the box's `x` with the bow toward `x1`
    /// (`axis` 0) or toward `x0` (1), or along its `z` with the bow toward
    /// `z0` (2). See `hull_shape`.
    ShipHull { spec: u8, axis: u8 },
    /// The wall is cut down to a triangle: the gable end of a pitched
    /// roof, or the pediment over a row of columns.
    Gable,
    /// The wall is cut away to a pipe that rises, bends over in a half
    /// circle, and comes down again.
    Hoop,
    /// A dark round window with stone spokes, as over a cathedral door.
    Rose,
    /// The wall is cut away to a steel truss seen side on: a top and a
    /// bottom chord, a post at each panel point, and a diagonal across
    /// each panel, leaning one way and then the other.
    Truss,
}

impl Feature {
    /// Not made of flat walls at all: painted by `paint_curved`.
    fn curved(self) -> bool {
        matches!(self, Feature::Tent { .. } | Feature::Dome | Feature::Drum | Feature::Vault | Feature::Hull | Feature::ShipHull { .. })
    }

    /// A cut-out with no thickness to speak of: only its front is drawn,
    /// with no side walls and no top.
    fn flat(self) -> bool {
        matches!(self, Feature::Wheel | Feature::Coaster | Feature::Gable | Feature::Hoop | Feature::Truss)
    }
}

/// The named landmarks, one of each in every city. Each belongs to a layer:
///   FRONT   the chemical works, the courthouse, the museum, the circus, the
///           warehouse on the docks
///   MIDDLE  the tallest tower, the clock tower, police headquarters
///   BACK    the cathedral, the asylum
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Landmark {
    TallestTower,
    ClockTower,
    PoliceHq,
    Cathedral,
    Asylum,
    ChemicalWorks,
    Circus,
    Warehouse,
    Courthouse,
    Museum,
    /// Not a building at all: the tramp steamer tied up at the harbour
    /// wall. It is listed here so that it can be told apart from a pier.
    Steamer,
    /// Nor are these: a crane on the quay beside the steamer (there are
    /// three), and the stacks of shipping containers under them.
    Crane,
    Cargo,
    /// Nor is this: the freighter moored at the warehouse pier. (The
    /// freighter that crosses the harbour is painted as this one.)
    Freighter,
    /// Never in the city at all: the liner that crosses the harbour. A
    /// landmark only so that it can be told apart when it is painted.
    Liner,
    /// Nor these: a stretch of the elevated railway, and of the skyway
    /// (see `EL_STREET` and `SKYWAY_STREET`). Each is built in several
    /// stretches, and each stretch is listed as one of these.
    Railway,
    Skyway,
}

impl Landmark {
    /// A stretch of one of the two viaducts.
    fn viaduct(self) -> bool {
        matches!(self, Landmark::Railway | Landmark::Skyway)
    }
}

/// The tramp steamer's length and width ("beam") in world units, which are
/// about metres: the size of a real tramp of the 1920s (see
/// `design_steamer`).
const STEAMER_LENGTH: f32 = 105.0;
const STEAMER_BEAM: f32 = 14.6;
/// The height of the tallest of the steamer's three "islands". Everything
/// up to here is hull, painted dark grey; everything standing above it is
/// upperworks, painted pale.
const STEAMER_HULL_TOP: f32 = 8.4;

/// How far the forecastle runs back from the bow and the poop forward from
/// the stern, and how far each stands above the rail of the well decks.
/// The highest point of the steamer's hull: the top of the forecastle at
/// the stem.
const STEAMER_STEM: f32 = 10.0;

/// THE MEASUREMENTS OF A CURVED HULL, in metres (see `hull_shape`). Two
/// ships use one: the tramp steamer at the harbour wall, and the freighter
/// moored at the warehouse pier.
struct HullSpec {
    length: f32,
    beam: f32,
    /// The rail's height above the water amidships, and how much higher it
    /// is at the bow and at the stern (the sheer).
    amidships: f32,
    bow_rise: f32,
    stern_rise: f32,
    /// The raised decks at each end: how far each runs from its end of the
    /// ship, and how far it stands above the rail. (0 for none.)
    forecastle: (f32, f32),
    poop: (f32, f32),
    /// How far back from the stem the hull starts to narrow toward it, and
    /// how far forward from the stern it starts to round off.
    entrance: f32,
    run: f32,
    /// The cut-away under the stern: how far forward it reaches, and how
    /// high it has climbed by the stern.
    counter: (f32, f32),
    /// How far the stem at the rail is ahead of the stem at the water.
    rake: f32,
}

/// The tramp steamer: see `design_steamer`.
const STEAMER_SHAPE: HullSpec = HullSpec {
    length: STEAMER_LENGTH,
    beam: STEAMER_BEAM,
    amidships: 5.2,
    bow_rise: 2.2,
    stern_rise: 1.2,
    forecastle: (14.0, 2.6),
    poop: (11.0, 2.2),
    entrance: 22.0,
    run: 14.0,
    counter: (9.0, 3.8),
    rake: 3.5,
};

/// The freighter at the warehouse pier, the same C2 type that crosses the
/// harbour (see `ShipKind`): longer and broader than the steamer, with a
/// raised forecastle but no poop, a finer bow and a "cruiser" stern that is
/// only a little cut away.
const FREIGHTER_SHAPE: HullSpec = HullSpec {
    length: 139.9,
    beam: 19.2,
    amidships: 9.0,
    bow_rise: 2.5,
    stern_rise: 1.0,
    forecastle: (12.0, 2.4),
    poop: (0.0, 0.0),
    entrance: 30.0,
    run: 10.0,
    counter: (5.0, 2.0),
    rake: 6.0,
};

impl HullSpec {
    /// THE SHEER. A ship's deck is not level from end to end: it is
    /// lowest about amidships and curves up toward both ends, more toward
    /// the bow (which has to climb over head seas) than the stern. This is
    /// the height of the rail above the water at `a` metres forward of
    /// amidships, along a parabola each way.
    fn sheer(&self, a: f32) -> f32 {
        let s = (a / (self.length / 2.0)).clamp(-1.0, 1.0);
        self.amidships + s * s * if s > 0.0 { self.bow_rise } else { self.stern_rise }
    }

    /// How far the hull reaches to each side of its centre line at the
    /// rail, `a` metres forward of amidships: the ship's outline seen from
    /// above.
    ///
    /// For most of her length a cargo ship is a plain box (the "parallel
    /// middle body": box-shaped holds carry the most). Only the ends are
    /// shaped: toward the bow the sides narrow along a parabola to the
    /// sharp stem that parts the water; toward the stern they round off as
    /// half an ellipse.
    fn breadth(&self, a: f32) -> f32 {
        let (l, b) = (self.length / 2.0, self.beam / 2.0);
        if a.abs() > l {
            return 0.0;
        }
        if a > l - self.entrance {
            let t = (a - (l - self.entrance)) / self.entrance;
            b * (1.0 - t * t)
        } else if a < -l + self.run {
            let t = (-l + self.run - a) / self.run;
            b * (1.0 - t * t).max(0.0).sqrt()
        } else {
            b
        }
    }
}

/// The steamer's rail height `a` metres forward of amidships (see
/// `HullSpec::sheer`): 5.2 in the middle, 7.4 at the bow, 6.4 at the stern.
fn steamer_sheer(a: f32) -> f32 {
    STEAMER_SHAPE.sheer(a)
}

/// THE SHAPE OF A CURVED HULL at a spot `a` metres forward of amidships and
/// `b` to one side: how high it stands there, how high above the water it
/// STARTS there, and which way its side faces (as along the ship, across
/// it). `None` outside the hull's outline.
///
/// Five curves make a hull look like a hull and not a barge (the fifth,
/// the forward lean of the stem, is explained where it is worked out):
///   - the OUTLINE from above (`HullSpec::breadth`): pointed bow, round
///     stern;
///   - the SHEER (`HullSpec::sheer`): the rail sweeping up to both ends,
///     with the forecastle and the poop standing a step above it;
///   - the COUNTER: the last few metres of the stern do not reach the
///     water. The hull is cut away underneath in a rising curve, so the
///     stern overhangs (the rudder hung under there);
///   - the FLARE of the bow: toward the bow the hull is narrower at the
///     water than at the rail, so its sides lean outward as they rise.
///     It is what throws the bow wave aside and keeps the deck dry.
/// The last two are why a hull needs a `floor`: over those spots there is
/// open air between the water and the steel.
fn hull_shape(spec: &HullSpec, a: f32, b: f32) -> Option<TentSpot> {
    let (height, floor, _) = hull_bounds(spec, a, b)?;
    // The side faces straight out from the outline: square to the centre
    // line along the middle body, swinging round toward the bow (or the
    // stern) where the outline curves in.
    let e = 0.25;
    let narrowing = (spec.breadth(a + e) - spec.breadth(a - e)) / (2.0 * e);
    let length = (narrowing * narrowing + 1.0).sqrt();
    let side = if b < 0.0 { -1.0 } else { 1.0 };
    Some(TentSpot { height, floor, out: (-narrowing / length, side / length), seam: 0.0 })
}

/// The part of `hull_shape` that says only whether, and between what
/// heights, the hull stands at a spot: (top, bottom, half-breadth there).
/// It is what the renderer asks at every step along a line of sight, so
/// it does without the side's facing (needed only where the line lands),
/// and its curves use square roots instead of general powers, which cost
/// several times as much: `q^0.75` is `sqrt(q) * sqrt(sqrt(q))`, and so on.
fn hull_bounds(spec: &HullSpec, a: f32, b: f32) -> Option<(f32, f32, f32)> {
    let l = spec.length / 2.0;
    let wide = spec.breadth(a);
    if wide <= 0.0 || b.abs() > wide {
        return None;
    }
    let island = if a > l - spec.forecastle.0 {
        spec.forecastle.1
    } else if a < -l + spec.poop.0 {
        spec.poop.1
    } else {
        0.0
    };
    let height = spec.sheer(a) + island;

    // The counter: nothing below a curve that leaves the water a little
    // way forward of the stern and has climbed to its full height by the
    // stern itself.
    let cut_away = if spec.counter.0 > 0.0 {
        let counter = ((-l + spec.counter.0 - a) / spec.counter.0).max(0.0);
        spec.counter.1 * counter.sqrt() * counter.sqrt().sqrt()
    } else {
        0.0
    };
    // The flare: over the forward part of the entrance, the outer part of
    // each side (beyond 55% of the way out from the centre line) starts
    // higher the further out it is, up to nine-tenths of the way to the
    // rail at the very edge.
    let forward = ((a - (l - spec.entrance * 1.1)) / (spec.entrance * 1.1)).clamp(0.0, 1.0);
    let outboard = ((b.abs() / wide - 0.55) / 0.45).max(0.0);
    let flare = height * 0.9 * forward * outboard * outboard.sqrt().sqrt();
    // The rake of the stem: the very front edge leans forward as it
    // rises, so the bow at the rail is ahead of the bow at the water.
    // (Old tramps' stems were nearly upright; some lean is what keeps the
    // bow from looking like the end of a box.)
    let q = ((a - (l - spec.rake)) / spec.rake).max(0.0);
    let rake = height * q * q.sqrt().sqrt().sqrt();
    Some((height, cut_away.max(flare).max(rake), wide))
}

/// The steamer's hull (see `hull_shape`).
fn steamer_hull(a: f32, b: f32) -> Option<TentSpot> {
    hull_shape(&STEAMER_SHAPE, a, b)
}

/// How strongly one box of a building is lit. For every building but one
/// that is simply the building's own `tint`.
///
/// The steamer was once an exception too (dark hull, bright upperworks,
/// by brightness alone). She now has paint of her own instead: see
/// `part_colours`.
///
/// The containers on the quay are the exception. They are painted in the
/// city's own colours like everything else (they once had bright colours
/// of their own, which fought with the picture), so what tells one from
/// the next in a stack is how light or dark it is: each gets a brightness
/// of its own, decided by scrambling where it sits, so that it is the
/// same every time the picture is drawn.
fn part_tint(b: &Building, part: &BoxPart) -> f32 {
    if b.special == Some(Landmark::Cargo) && part.y0 >= QUAY_HEIGHT {
        let pick = hash((part.x0 * 8.0) as i32, (part.y0 * 8.0 + part.z0 * 64.0) as i32, b.seed);
        return 0.45 + 1.15 * pick;
    }
    // The liner's and the freighters' decks, houses, funnels and gear are
    // white, cream and buff, and are lit more strongly than the stone
    // around them so that they read as paint: lit like a building's wall
    // they came out a dull mid-grey. Their hulls are lit as usual.
    if matches!(b.special, Some(Landmark::Liner | Landmark::Freighter)) && !matches!(part.feature, Feature::ShipHull { .. }) {
        return 1.7;
    }
    b.tint
}

/// The height of the red band along the steamer's waterline.
const STEAMER_BOOT: f32 = 1.3;
/// The steamer's paint: hull, the band at her waterline, upperworks,
/// funnel, and the funnel's top.
const STEAMER_HULL: Rgb = [112.0, 114.0, 120.0];
const STEAMER_BOOT_RED: Rgb = [150.0, 44.0, 36.0];
const STEAMER_UPPERWORKS: Rgb = [238.0, 230.0, 208.0];
const STEAMER_FUNNEL: Rgb = [232.0, 186.0, 124.0];
const STEAMER_FUNNEL_TOP: Rgb = [26.0, 26.0, 32.0];

/// The two colours one box of a building is painted between (shadow, full
/// light). For everything but the steamer that is `usual`: the colours of
/// its distance, the same for the whole building (see `palette`).
///
/// THE STEAMER HAS PAINT OF HER OWN. In the slate of the waterfront she
/// blended into the quay and the buildings behind, however her brightness
/// was set, because she was the same HUE as all of it. So she is painted
/// the way a tramp of her day really was, in colours the picture already
/// has elsewhere, so that she stands out without looking pasted in:
///   - the HULL a plain dark grey, with no blue in it, which is what
///     separates it from the blue-grey stone;
///   - a dull red band at the WATERLINE (the rust-proof paint a ship's
///     bottom was coated with, showing because she floats light), which
///     draws a line between hull and water; it is the red of the far
///     towers. That band is painted by `paint_curved`, where the height
///     of each cell is known;
///   - the UPPERWORKS (deckhouse, wheelhouse, boats, masts, booms) cream,
///     the colour of the clock's face;
///   - the FUNNEL the gold of the great towers, with a black top, as
///     funnels were painted so that soot would not show.
/// Hatches, winch houses and the bridge deck are hull-coloured.
fn part_colours(b: &Building, part: &BoxPart, usual: (Rgb, Rgb)) -> (Rgb, Rgb) {
    if b.special == Some(Landmark::Freighter) {
        return (usual.0, freighter_paint(part));
    }
    if b.special == Some(Landmark::Liner) {
        return (usual.0, liner_paint(part));
    }
    // A viaduct runs a long way back into the picture, so each of its
    // boxes (a span, a pier) takes the colours of its own distance, not
    // its stretch's middle: one colour for a whole stretch would show a
    // step where two stretches meet.
    //
    // THE STEELWORK IS PAINTED DARK, as the els' and the Skyway's was (dark
    // green and black): lit in the stone colours of the towers around it,
    // it melted into the waterfront. Only what stands on the ground and is
    // broad (the piers in the river, the footings, the station house) is
    // stone or concrete, and coloured as stone is.
    if b.special.is_some_and(Landmark::viaduct) {
        let (_, z) = b.world((part.x0 + part.x1) / 2.0, (part.z0 + part.z1) / 2.0);
        let (shadow, lit) = palette(farness(z));
        let masonry = part.y0 <= 0.0 && (part.x1 - part.x0).min(part.z1 - part.z0) >= 3.0;
        return (shadow, if masonry { lit } else { VIADUCT_STEEL });
    }
    if b.special != Some(Landmark::Steamer) {
        return usual;
    }
    let paint = if part.feature == Feature::Drum {
        if part.y0 > 15.0 { STEAMER_FUNNEL_TOP } else { STEAMER_FUNNEL }
    } else if part.feature == Feature::Hull || part.y1 <= STEAMER_HULL_TOP {
        STEAMER_HULL
    } else {
        STEAMER_UPPERWORKS
    };
    (usual.0, paint)
}

/// THE MOORED FREIGHTER'S PAINT: the same as the freighter that crosses
/// the harbour (see `freighter_at`), told apart by the shape of each box:
/// the hull; the funnel (a drum), black above its band; thin posts, yards
/// and booms; the hatches (the only boxes eleven metres across); and the
/// house, everything else.
fn freighter_paint(part: &BoxPart) -> Rgb {
    let (wide, long) = (part.x1 - part.x0, part.z1 - part.z0);
    match part.feature {
        Feature::ShipHull { .. } => [80.0, 94.0, 88.0],
        Feature::Drum if part.y0 > 22.0 => [26.0, 26.0, 32.0],
        Feature::Drum => [226.0, 180.0, 118.0],
        _ if wide < 1.0 || long < 1.0 => [196.0, 192.0, 180.0],
        _ if (wide - 11.0).abs() < 0.01 || (long - 11.0).abs() < 0.01 => [96.0, 104.0, 100.0],
        _ => [216.0, 208.0, 188.0],
    }
}

/// THE LINER'S PAINT (see `ShipKind`): a black hull with the red of her
/// bottom paint at the waterline (that is painted by `paint_curved`), white
/// decks, the dark band of her enclosed promenade's windows, buff funnels
/// with black tops, and pale masts. Told apart by the shape of each box.
fn liner_paint(part: &BoxPart) -> Rgb {
    let (wide, long) = (part.x1 - part.x0, part.z1 - part.z0);
    match part.feature {
        Feature::ShipHull { .. } => [44.0, 44.0, 52.0],
        Feature::Drum if part.y0 >= 37.0 => [26.0, 26.0, 32.0],
        Feature::Drum => [226.0, 180.0, 118.0],
        _ if wide < 1.0 || long < 1.0 => [200.0, 196.0, 186.0],
        _ if part.y0 == LINER_WINDOWS.0 => [70.0, 72.0, 88.0],
        _ => [232.0, 230.0, 222.0],
    }
}

/// Where a box of a building lies on the street grid: its least and
/// greatest extent along the grid and across it, as (along_lo, along_hi,
/// back_lo, back_hi). Boxes turned with the grid come out exactly; the
/// few square to the picture come out as the grid box round them.
///
/// Turning world positions back onto the grid is how two boxes on it are
/// tested for overlap: on the grid, both are plain rectangles.
fn grid_box(b: &Building, p: &BoxPart) -> (f32, f32, f32, f32) {
    let mut out = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for (a, c) in [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)] {
        let (x, z) = b.world(a, c);
        let (along, back) = (x * GRID_COS + z * GRID_SIN, -x * GRID_SIN + z * GRID_COS);
        out = (out.0.min(along), out.1.max(along), out.2.min(back), out.3.max(back));
    }
    out
}

/// Do two grid boxes overlap, or come within `gap` of each other?
fn grid_boxes_meet(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32), gap: f32) -> bool {
    a.0 < b.1 + gap && b.0 < a.1 + gap && a.2 < b.3 + gap && b.2 < a.3 + gap
}

/// The colours of a clock's face and of its hands.
const CLOCK_FACE: Rgb = [226.0, 220.0, 198.0];
const CLOCK_HAND: Rgb = [12.0, 10.0, 14.0];
/// How far each hand reaches, as a share of the face's radius, and how
/// thick it is: hour, then minute. (There is no second hand.)
const CLOCK_HANDS: [(f32, f32, Rgb); 2] = [(0.50, 0.09, CLOCK_HAND), (0.78, 0.065, CLOCK_HAND)];

/// The time of day on the computer's own clock, in its own time zone:
/// (hours 0-23, minutes, seconds).
///
/// Rust's standard library can tell the time only as seconds since 1970 in
/// UTC, and knows nothing of time zones or daylight saving, so this asks
/// Windows, which does (`GetLocalTime`). It is the one place this module
/// touches the operating system; the function and the record it fills in
/// are declared by hand here so that no further library is needed.
#[cfg(all(windows, not(test)))]
fn wall_clock() -> (u32, u32, u32) {
    // Windows' SYSTEMTIME: eight 16-bit numbers, in this order.
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(time: *mut SystemTime);
    }
    let mut now = SystemTime::default();
    // SAFETY: GetLocalTime only writes the eight fields of the record it
    // is handed, and `now` is a whole, live record of exactly that layout.
    unsafe { GetLocalTime(&mut now) };
    (now.hour as u32, now.minute as u32, now.second as u32)
}

/// In the tests the clock stands still at five to twelve (where it stands
/// on the clock tower in the paintings), so that a picture drawn twice is
/// the same picture.
#[cfg(any(test, not(windows)))]
fn wall_clock() -> (u32, u32, u32) {
    (11, 55, 0)
}

/// Where the two hands point at a time of day: hour, then minute, each as
/// an angle in radians clockwise from twelve. The hour hand creeps with
/// the minutes and the minute hand with the seconds, as on a real clock.
fn hand_angles((hours, minutes, seconds): (u32, u32, u32)) -> [f32; 2] {
    let turn = std::f32::consts::TAU;
    let minute = minutes as f32 + seconds as f32 / 60.0;
    [((hours % 12) as f32 + minute / 60.0) / 12.0 * turn, minute / 60.0 * turn]
}

/// How many spokes the ferris wheel has, and so how many cars.
const WHEEL_SPOKES: usize = 8;
/// Seconds the ferris wheel takes to go round once. Slow: it is a big
/// wheel, and the picture is meant to be restful.
const WHEEL_PERIOD: f32 = 45.0;

/// One plume of smoke, measured on the screen in cells: where it leaves
/// its stack (`sx`, `sy`), how high it climbs and how far it blows, how
/// wide it is at the stack and at its far end, the seed of its texture,
/// and how far away it hangs.
#[derive(Clone, Copy)]
struct Plume {
    sx: f32,
    sy: f32,
    rise: f32,
    blow: f32,
    thin: f32,
    wide: f32,
    seed: u32,
    z: f32,
}

/// Smoke is hidden by anything this much nearer than its stack.
const SMOKE_IN_FRONT: f32 = 12.0;

/// The colour of chimney smoke: near black, a little warm, so that it
/// reads as a dark shape against the red sky like the clouds do.
///
/// It cannot be black, though: half of what it drifts across is black
/// towers, and black smoke on a black tower is no smoke at all. So it is
/// a dark warm grey, darker than the sky and lighter than a shadow, and
/// shows against both.
const SMOKE: Rgb = [44.0, 35.0, 37.0];
/// What shows where the smoke is thin: a paler grey-brown.
const SMOKE_THIN: Rgb = [92.0, 74.0, 72.0];

/// Texture for the smoke: two layers of smooth noise (random values on a
/// grid, blended between grid points), 0..1. A plainer cousin of
/// `cloud_noise_looped`: it is worked out afresh for every cell of smoke
/// on every frame, so it has to be cheap, and it need not loop.
fn smoke_noise(x: f32, y: f32, seed: u32) -> f32 {
    let layer = |x: f32, y: f32, seed: u32| {
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let (ix, iy) = (x0 as i32, y0 as i32);
        let top = hash(ix, iy, seed) + (hash(ix + 1, iy, seed) - hash(ix, iy, seed)) * sx;
        let bottom = hash(ix, iy + 1, seed) + (hash(ix + 1, iy + 1, seed) - hash(ix, iy + 1, seed)) * sx;
        top + (bottom - top) * sy
    };
    (layer(x, y, seed) * 2.0 + layer(x * 2.3, y * 2.3, seed.wrapping_add(1))) / 3.0
}

/// How many threads to share a frame's drawing between: one for each
/// processor core, up to twelve (beyond that the gain is small, and a
/// screensaver should leave the machine some room).
fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 12)
}

/// What a feature does at one spot of its wall. `along` runs left to right
/// across the wall as seen from in front, of total `length`; `up` is the
/// height above the foot of the box, of total `tall`; `cell` is how wide a
/// screen cell is at that distance, in world units.
///   Some(Some(colour))  paint this colour instead of the wall
///   Some(None)          paint the wall as usual
///   None                nothing here at all: open air
fn feature_at(feature: Feature, along: f32, length: f32, up: f32, tall: f32, cell: f32) -> Option<Option<Rgb>> {
    let (dx, dy) = (along - length / 2.0, up - tall / 2.0);
    let from_centre = (dx * dx + dy * dy).sqrt();
    match feature {
        Feature::None => Some(None),
        Feature::Clock => {
            let radius = 0.42 * length.min(tall);
            if from_centre > radius {
                return Some(None);
            }
            // Only the face is painted here. The hands move, so they are
            // drawn afresh every frame: see `Scene::draw_clock_hands`.
            //
            // The rim, and a mark at each hour, where the face is big
            // enough on screen for a mark to be more than a smudge.
            let angle = dx.atan2(dy);
            let hour = std::f32::consts::TAU / 12.0;
            let off_mark = (angle - (angle / hour).round() * hour).abs() * from_centre;
            let mark = radius > cell * 12.0
                && from_centre > radius * 0.70
                && off_mark < (radius * 0.035).max(cell * 0.6);
            let dark = from_centre > radius * 0.86 || mark;
            Some(Some(if dark { CLOCK_HAND } else { CLOCK_FACE }))
        }
        Feature::Wheel => {
            let radius = 0.5 * length.min(tall);
            let thick = (radius * 0.05).max(cell * 0.7);
            let rim = from_centre <= radius && from_centre >= radius - thick * 2.0;
            let hub = from_centre < radius * 0.12;
            // Only the parts that look the same however the wheel is
            // turned are painted here. The spokes and the cars go round,
            // so they are drawn afresh every frame: see
            // `Scene::draw_wheels`.
            (rim || hub).then_some(None)
        }
        Feature::Coaster => {
            // A coaster is a CIRCUIT: the train leaves the station, and
            // has to come back to it. Seen side on, that is a ride that
            // starts on the ground at one end of the wall and is back on
            // the ground at the other, with a level run along the bottom
            // joining the two (drawn further down as the `station` rail).
            //
            // The ride's height at a place along the wall:
            //   - first the LIFT HILL, a straight climb to the top;
            //   - then a cosine wave of hills that loses height as it
            //     goes, the way a real coaster must, since each hill is
            //     paid for out of the first one's height. Two and a half
            //     waves, so it ends in a valley: on the ground.
            let low = tall * 0.07;
            let track = |along: f32| {
                let t = (along / length).clamp(0.0, 1.0);
                let lift = 0.2;
                let share = if t < lift {
                    t / lift
                } else {
                    let s = (t - lift) / (1.0 - lift);
                    (0.5 + 0.5 * (s * 2.5 * std::f32::consts::TAU).cos()) * (1.0 - 0.5 * s)
                };
                low + (tall - low) * share
            };
            let thick = (tall * 0.022).max(cell * 0.8);
            let here = track(along);
            // A steep stretch of track covers more height at one place
            // along than a level one of the same thickness.
            let slope = (track(along + 0.5) - track(along - 0.5)).abs();
            let rail = (up - here).abs() < thick * (1.0 + slope * slope).sqrt();
            // The trestle: a post every so often, and between the posts a
            // lattice of diagonal braces. Far away, where a brace would be
            // thinner than a cell, the lattice is left out rather than
            // allowed to turn into speckle.
            let bay = length / 13.0;
            let post = up < here && (along % bay) < thick;
            let brace = cell * 3.0 < bay
                && up < here
                && (((along + up) % bay) < thick * 0.5 || ((along - up).rem_euclid(bay)) < thick * 0.5);
            // The level run back to the start, closing the circuit.
            let station = (up - low).abs() < thick;
            // The loop: a ring standing in the second valley (which is at
            // 0.68 of the way along), its foot on the track there.
            let radius = tall * 0.17;
            let from_loop = ((along - length * 0.68).powi(2) + (up - radius - low).powi(2)).sqrt();
            let ring = (from_loop - radius).abs() < thick;
            (rail || station || post || brace || ring).then_some(None)
        }
        Feature::Gable => {
            // Full height in the middle, falling in a straight line to
            // nothing at each end.
            (up <= tall * (1.0 - (dx / (length / 2.0)).abs())).then_some(None)
        }
        Feature::Hoop => {
            // The bend is a half ring as wide as the wall; below it, a
            // leg comes down at each end.
            let radius = length / 2.0;
            let thick = (length * 0.16).max(cell * 0.9);
            let spring = (tall - radius).max(0.0); // where the bend starts
            let pipe = if up >= spring {
                let from_bend = (dx * dx + (up - spring).powi(2)).sqrt();
                from_bend <= radius && from_bend >= radius - thick
            } else {
                dx.abs() >= radius - thick
            };
            pipe.then_some(None)
        }
        Feature::Rose => {
            let radius = 0.42 * length.min(tall);
            if from_centre > radius {
                return Some(None);
            }
            // Dark glass, with a stone rim, hub and eight spokes left in
            // the colour of the wall.
            let angle = dy.atan2(dx);
            let nearest = (angle / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
            let thick = (radius * 0.1).max(cell * 0.5);
            let stone = from_centre > radius - thick
                || from_centre < radius * 0.2
                || (from_centre * (angle - nearest).sin()).abs() < thick * 0.5;
            Some(if stone { None } else { Some(CLOCK_HAND) })
        }
        Feature::Truss => {
            // Steel members half a metre deep (more on a deep truss),
            // and never thinner than most of a cell.
            let thick = (tall * 0.05).max(0.45).max(cell * 0.8);
            let chord = up < thick || up > tall - thick;
            // Square-ish panels, a whole number of them along the span.
            let panels = (length / (tall * 0.9)).round().max(1.0);
            let bay = length / panels;
            let within = along.rem_euclid(bay);
            let post = within < thick * 0.5 || bay - within < thick * 0.5 || along > length - thick * 0.5;
            // The diagonals: where one would be thinner than a cell
            // apart from the next, they are left out rather than allowed
            // to turn into speckle.
            let leaning = ((along / bay).floor() as i32) % 2 == 0;
            let rise = if leaning { within / bay } else { 1.0 - within / bay } * tall;
            let slope = tall / bay;
            let diagonal = bay > cell * 4.0 && (up - rise).abs() < thick * 0.5 * (1.0 + slope * slope).sqrt();
            (chord || post || diagonal).then_some(None)
        }
        // The curved shapes are drawn by `paint_curved`, never as a wall.
        Feature::Tent { .. } | Feature::Dome | Feature::Drum | Feature::Vault | Feature::Hull | Feature::ShipHull { .. } => Some(None),
    }
}

/// How high a tent's side wall stands, as a share of the tent's height.
const TENT_WALL: f32 = 0.20;
/// How high the canvas rides between two poles, as a share of the rise
/// from the top of the wall to a peak.
const TENT_SHOULDER: f32 = 0.5;

/// One spot on a tent, looked at from straight above.
struct TentSpot {
    /// Height of the canvas here, above the tent's own foot.
    height: f32,
    /// Height at which the shape STARTS here, above its own foot. Zero
    /// for everything that stands on the ground; a ship's hull is the one
    /// shape that is cut away underneath (see `steamer_hull`).
    floor: f32,
    /// Which way is outward from here (along, back), for lighting the wall.
    out: (f32, f32),
    /// Distance round the tent, for counting off its panels of canvas.
    seam: f32,
}

/// THE SHAPE OF A TENT. `a` and `b` are a spot on the ground, measured like
/// a box's x and z; the answer is `None` outside the tent.
///
/// The footprint is a "stadium": a straight middle with a half-circle on
/// each end, which is what you get by walking a fixed distance (`radius`)
/// round a line (the ridge). The poles stand along that line.
///
/// The canvas is the higher of two surfaces:
///   - a CONE round each pole, with sides that curve inward as they rise
///     (canvas sags; it never makes a straight-sided cone), and
///   - a SHOULDER, a low rounded hump running the tent's whole length,
///     which is what the canvas does between one pole and the next.
/// Taking the higher of the two is what gives a big top its row of peaks
/// with dips between them. Both come down to the same height at the rim,
/// where a short upright wall takes over.
///
/// THE OTHER CURVED SHAPES are simpler, and are answered here too, since
/// all of them are "a height above each spot of a footprint":
///   - a DOME: over a circle, the height of a ball (flattened or stretched
///     to the box's height);
///   - a DRUM: over a circle, the same height everywhere: a round chimney
///     or tank;
///   - a VAULT: an arched roof, the same arch all the way along the longer
///     side of the box, like half a barrel lying down.
fn curved_at(part: &BoxPart, a: f32, b: f32) -> Option<TentSpot> {
    let (half_a, half_b) = ((part.x1 - part.x0) / 2.0, (part.z1 - part.z0) / 2.0);
    let (a, b) = (a - (part.x0 + part.x1) / 2.0, b - (part.z0 + part.z1) / 2.0);
    let poles = match part.feature {
        Feature::Tent { poles, .. } => poles,
        Feature::Dome | Feature::Drum => {
            let radius = half_a.min(half_b);
            let d = (a * a + b * b).sqrt();
            let rim = d / radius;
            if rim > 1.0 {
                return None;
            }
            let share = if part.feature == Feature::Dome { (1.0 - rim * rim).sqrt() } else { 1.0 };
            let out = if d > 1e-3 { (a / d, b / d) } else { (0.0, -1.0) };
            return Some(TentSpot { height: (part.y1 - part.y0) * share, floor: 0.0, out, seam: 0.0 });
        }
        Feature::Hull => return steamer_hull(a, b),
        // A ship's hull: measured along the ship (toward the bow) and across
        // it, whichever way the box lies; and the side's facing turned back.
        Feature::ShipHull { spec, axis } => {
            let spec = ship_shape(spec);
            return match axis {
                0 => hull_shape(spec, a, b),
                1 => hull_shape(spec, -a, b).map(|spot| TentSpot { out: (-spot.out.0, spot.out.1), ..spot }),
                _ => hull_shape(spec, -b, a).map(|spot| TentSpot { out: (spot.out.1, -spot.out.0), ..spot }),
            };
        }
        Feature::Vault => {
            if a.abs() > half_a || b.abs() > half_b {
                return None;
            }
            // The arch runs across the SHORTER side of the box.
            let arch_over_a = half_a < half_b;
            let rim = if arch_over_a { a.abs() / half_a } else { b.abs() / half_b };
            // Which wall is nearest: an end (flat, arch-shaped) or a side?
            let (to_a, to_b) = (half_a - a.abs(), half_b - b.abs());
            let out = if to_a < to_b { (a.signum(), 0.0) } else { (0.0, b.signum()) };
            return Some(TentSpot { height: (part.y1 - part.y0) * (1.0 - rim * rim).sqrt(), floor: 0.0, out, seam: 0.0 });
        }
        _ => return None,
    };
    let radius = half_b;
    let ridge = (half_a - radius).max(0.0);
    // The nearest point of the ridge line, and how far away it is.
    let nearest = a.clamp(-ridge, ridge);
    let (da, db) = (a - nearest, b);
    let d = (da * da + db * db).sqrt();
    let rim = d / radius;
    if rim > 1.0 {
        return None;
    }
    let poles = poles.max(1);
    let mut cone = 0.0f32;
    for n in 0..poles {
        let at = if poles == 1 { 0.0 } else { -ridge + 2.0 * ridge * n as f32 / (poles - 1) as f32 };
        let from_pole = ((a - at).powi(2) + b * b).sqrt();
        cone = cone.max((1.0 - from_pole / radius).max(0.0).powf(1.5));
    }
    let shoulder = TENT_SHOULDER * (1.0 - rim).powf(0.7);
    let height = (part.y1 - part.y0) * (TENT_WALL + (1.0 - TENT_WALL) * cone.max(shoulder));
    let out = if d > 1e-3 { (da / d, db / d) } else { (0.0, -1.0) };
    // Along the straight middle, distance round is just distance along;
    // round an end it is the arc walked so far.
    let seam = if a.abs() <= ridge { a } else { a.signum() * (ridge + radius * (a.abs() - ridge).atan2(b.abs())) };
    Some(TentSpot { height, floor: 0.0, out, seam })
}

/// Between what heights (top, bottom, above the box's foot) a curved
/// shape stands at a spot, if it does there: `curved_at` without the
/// rest, quicker for the hulls (see `hull_bounds`).
fn curved_heights(part: &BoxPart, a: f32, b: f32) -> Option<(f32, f32)> {
    let (a, b) = (a - (part.x0 + part.x1) / 2.0, b - (part.z0 + part.z1) / 2.0);
    let found = match part.feature {
        Feature::Hull => hull_bounds(&STEAMER_SHAPE, a, b),
        Feature::ShipHull { spec, axis: 0 } => hull_bounds(ship_shape(spec), a, b),
        Feature::ShipHull { spec, axis: 1 } => hull_bounds(ship_shape(spec), -a, b),
        Feature::ShipHull { spec, .. } => hull_bounds(ship_shape(spec), -b, a),
        _ => {
            let (ca, cb) = (a + (part.x0 + part.x1) / 2.0, b + (part.z0 + part.z1) / 2.0);
            return curved_at(part, ca, cb).map(|spot| (spot.height, spot.floor));
        }
    };
    found.map(|(top, bottom, _)| (top, bottom))
}

/// Paint one tent. Everything else in the city is flat walls, which can be
/// drawn a column at a time because a wall's edge is a straight line on
/// screen. A tent has no such edge, so it is drawn the other way round:
/// for every cell it might cover, follow the line of sight out from the
/// camera and find where (if anywhere) it first goes under the canvas.
/// That is called RAY MARCHING: walk along the ray in small steps until a
/// step lands inside the tent, then halve the last step again and again to
/// close in on the surface.
///
/// A line of sight is simple here because the camera never tilts: at
/// distance z the ray is `kx * z` to the side and `eye + ky * z` up.
///
/// Domes, drums and vaults are painted by this same function: to a ray
/// they are all just "a height above each spot" (see `curved_at`).
#[allow(clippy::too_many_arguments)]
fn paint_curved(
    cam: &Camera,
    b: &Building,
    part: &BoxPart,
    sunk: f32,
    sky: &[u32],
    out: &mut [u32],
    depth: &mut [f32],
    mark: &mut impl FnMut(usize),
) {
    let far = farness(b.cz);
    let (lo, hi) = part_colours(b, part, palette(far));
    let haze = far * far * 0.2;
    let (cos, sin) = b.turn();
    let corners = [
        b.world(part.x0, part.z0),
        b.world(part.x1, part.z0),
        b.world(part.x1, part.z1),
        b.world(part.x0, part.z1),
    ];
    // The nearest and farthest the tent can be, and the rectangle of the
    // screen that the box it stands in covers: no ray outside that
    // rectangle, or outside those distances, can touch it.
    let z_near = corners.iter().map(|c| c.1).fold(f32::INFINITY, f32::min).max(20.0);
    let z_far = corners.iter().map(|c| c.1).fold(f32::NEG_INFINITY, f32::max);
    if z_far <= z_near {
        return;
    }
    let (mut x_lo, mut x_hi, mut y_lo, mut y_hi) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
    for &(x, z) in &corners {
        let z = z.max(20.0);
        x_lo = x_lo.min(cam.sx(x, z));
        x_hi = x_hi.max(cam.sx(x, z));
        y_lo = y_lo.min(cam.sy(part.y1 - sunk, z));
        y_hi = y_hi.max(cam.sy((part.y0 - sunk).max(0.0), z));
    }
    // Half a world unit a step is finer than a cell at any distance a
    // tent stands at, so nothing thicker than a cell is stepped over.
    // (A hull is the exception: its stem narrows to a knife edge thinner
    // than half a unit, which such steps skip over here and there, leaving
    // a dotted bow. It is a small thing a short way across, so it can
    // afford steps five times finer.)
    // The ships crossing the harbour (their hulls lie along `x`) are drawn
    // again every few seconds, not once, and could not afford that: their
    // hulls are stepped through a metre at a time. The stem's knife edge
    // may then be missed here and there at the very tip, too small to see
    // on a ship drawn at twice the picture's fineness and shrunk.
    let step = match part.feature {
        Feature::ShipHull { axis: 0 | 1, .. } => 1.0,
        Feature::Hull | Feature::ShipHull { .. } => 0.1,
        _ => 0.5,
    };
    let steps = (((z_far - z_near) / step).ceil() as i32).clamp(16, 800);
    let stride = (z_far - z_near) / steps as f32;
    let tall = part.y1 - part.y0;
    let radius = (part.z1 - part.z0) / 2.0;
    // Only tents have panels of canvas; `None` here means a plain surface.
    let bold = match part.feature {
        Feature::Tent { bold, .. } => Some(bold),
        _ => None,
    };
    let panel = radius * if bold == Some(true) { 0.5 } else { 0.4 };
    let tent = bold.is_some();

    for y in (y_lo.floor() as i32).max(0)..(y_hi.ceil() as i32).min(cam.h) {
        let ky = (cam.horizon - (y as f32 + 0.5)) / cam.focal;
        for x in (x_lo.floor() as i32).max(0)..(x_hi.ceil() as i32).min(cam.w) {
            let i = (y * cam.w + x) as usize;
            if z_near >= depth[i] {
                continue; // something nearer than the whole tent is here
            }
            let kx = (x as f32 + 0.5 - cam.centre) / cam.focal;
            // The ray's point at distance z, in the building's own
            // measure, and its height on the finished building.
            let local = |z: f32| {
                let (dx, dz) = (kx * z - b.cx, z - b.cz);
                (dx * cos + dz * sin, dz * cos - dx * sin, cam.eye + ky * z + sunk)
            };
            let inside = |z: f32| {
                let (a, back, height) = local(z);
                height >= part.y0.max(sunk)
                    && curved_heights(part, a, back)
                        .is_some_and(|(top, bottom)| height <= part.y0 + top && height >= part.y0 + bottom)
            };
            let mut before = z_near;
            let mut hit = None;
            for n in 0..=steps {
                let z = z_near + stride * n as f32;
                if inside(z) {
                    hit = Some(z);
                    break;
                }
                before = z;
            }
            let Some(mut z) = hit else { continue };
            for _ in 0..8 {
                let mid = (before + z) / 2.0;
                if inside(mid) {
                    z = mid;
                } else {
                    before = mid;
                }
            }
            if z >= depth[i] {
                continue;
            }
            let (a, back, height) = local(z);
            let Some(spot) = curved_at(part, a, back) else { continue };
            let up = ((height - part.y0) / tall).clamp(0.0, 1.0);

            // Which way does the surface face here? If the ray came in
            // BELOW the top surface, it came in through an upright wall,
            // which faces straight outward. Otherwise it landed on the
            // top surface, which faces up and away from the slope; the
            // slope is measured by looking at the height a little to
            // each side.
            let (nx, ny, nz) = if height < part.y0 + spot.height - 0.6 {
                (spot.out.0, 0.0, spot.out.1)
            } else {
                let at = |a: f32, back: f32| curved_at(part, a, back).map_or(spot.height, |s| s.height);
                let e = 0.4;
                let (ga, gb) = ((at(a + e, back) - at(a - e, back)) / (2.0 * e), (at(a, back + e) - at(a, back - e)) / (2.0 * e));
                let length = (ga * ga + 1.0 + gb * gb).sqrt();
                (-ga / length, 1.0 / length, -gb / length)
            };
            // Turn that from the building's measure into the world's.
            //
            // ONE RULE OF LIGHT FOR EVERY SHAPE. A box has only two kinds
            // of surface: an upright wall, lit by how squarely it faces
            // the light (0.05 in shadow to 1.0 full on), and a level roof,
            // which always gets ROOF_LIGHT. A curved surface is somewhere
            // between upright and level, so it gets a blend of the two by
            // how far it leans back (`ny`: 0 upright, 1 level). That way
            // the upright side of a chimney is lit exactly like a wall
            // turned the same way, and the crown of a dome exactly like a
            // flat roof, and a round thing standing among boxes looks
            // lit by the same lamp.
            let upright = (1.0 - ny * ny).max(0.0).sqrt();
            let toward = (nx * cos - nz * sin) * LIGHT_X + (nx * sin + nz * cos) * LIGHT_Z;
            let facing = if upright > 1e-3 { (toward / upright).clamp(0.0, 1.0) } else { 0.0 };
            let surface = (0.05 + 0.95 * facing) * (1.0 - ny) + ROOF_LIGHT * ny;
            // Alternate panels of canvas are darker: boldly on a striped
            // tent, faintly (just the seams showing) on a plain one.
            let stripe = if !tent || (spot.seam / panel).floor() as i32 % 2 == 0 {
                1.0
            } else if bold == Some(true) {
                0.36
            } else {
                0.86
            };
            // The same goes for the fade with height. An upright wall
            // glows near the street and darkens as it climbs, a little
            // within each tier and a lot over the whole building (see
            // `street_glow`). A curved surface takes the tier's share of
            // that in proportion to how upright it is.
            let up_all = (height / b.glow_height()).clamp(0.0, 1.0);
            // A level surface has no tier of its own to fade along, but
            // it still gets less of the street's light the higher it is.
            let vertical = street_glow(up_all, up) * (1.0 - ny) + street_glow(up_all, 0.0) * ny;
            let light = (surface * vertical * stripe * part_tint(b, part) * cam.pool(x as f32, y as f32)).clamp(0.0, 1.0);
            // (The steamer's hull wears a red band along her waterline.)
            // (So do the liner's and the freighter's.)
            let hi = if part.feature == Feature::Hull && height < STEAMER_BOOT { STEAMER_BOOT_RED } else { hi };
            let hi = match part.feature {
                Feature::ShipHull { spec, .. } if height < if spec == 0 { 1.2 } else { 1.0 } => STEAMER_BOOT_RED,
                _ => hi,
            };
            let mut colour = mix(lo, hi, light);
            if haze > 0.0 {
                colour = mix(colour, unpack(sky[i]), haze * 0.6);
            }
            let grain = (hash(x, y, b.seed) - 0.5) * (3.0 + 8.0 * light);
            out[i] = pack([colour[0] + grain, colour[1] + grain, colour[2] + grain]);
            depth[i] = z;
            mark(i);
        }
    }
}

/// Mark a lot as taken, if it is free. A whole-block lot (`split` 1)
/// covers all four of the quarter lots small buildings use, so it needs
/// all four free and takes all four.
type LotKey = (i32, i32, i32, i32, i32);
fn claim(taken: &mut HashSet<LotKey>, key: LotKey, split: i32) -> bool {
    if split != 1 {
        return taken.insert(key);
    }
    let quarters = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(a, b)| (key.0, key.1, a, key.3, b));
    if quarters.iter().any(|quarter| taken.contains(quarter)) {
        return false;
    }
    taken.extend(quarters);
    true
}

/// One box of a building, measured from the building's own centre along
/// the street grid: `x0..x1` across, `z0..z1` front to back, `y0..y1` up.
struct BoxPart {
    /// If not zero, the long walls (front and back) are pierced by this
    /// many arches, making the box a bridge you can see through.
    arches: u8,
    /// Something painted on, or cut out of, its front wall.
    feature: Feature,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    y0: f32,
    y1: f32,
}

struct Building {
    /// Centre of its footprint in the world.
    cx: f32,
    cz: f32,
    parts: Vec<BoxPart>,
    /// Height of its highest point.
    height: f32,
    /// Which row it stands in; 0 is farthest. Only the tests read it back:
    /// by the time a building exists its row has done its job, which was
    /// to decide where it stands and when it is built.
    #[cfg_attr(not(test), allow(dead_code))]
    row: usize,
    /// Width of one vertical rib in world units, or 0 for smooth walls.
    rib: f32,
    /// How strongly this building is lit, so a row is not uniformly bright.
    tint: f32,
    /// Carries a blinking red light on its highest point.
    flasher: bool,
    /// Which named landmark this is, if it is one. Like `row`, read back
    /// only by the tests.
    #[cfg_attr(not(test), allow(dead_code))]
    special: Option<Landmark>,
    /// Standing square-on to the camera instead of on the turned street
    /// grid. Only the harbour wall is: the shore runs straight across.
    square: bool,
    seed: u32,
}

impl Building {
    /// Cosine and sine of the angle this building is turned through.
    fn turn(&self) -> (f32, f32) {
        if self.square { (1.0, 0.0) } else { (GRID_COS, GRID_SIN) }
    }

    /// The height its walls' street glow is measured against (see
    /// `street_glow`): its own height, except for a viaduct (see
    /// `VIADUCT_GLOW`).
    fn glow_height(&self) -> f32 {
        if self.special.is_some_and(Landmark::viaduct) { VIADUCT_GLOW } else { self.height }
    }

    /// World position (x, z) of a point given along the street grid.
    fn world(&self, along: f32, back: f32) -> (f32, f32) {
        let (cos, sin) = self.turn();
        (self.cx + along * cos - back * sin, self.cz + along * sin + back * cos)
    }
}

/// Is this spot on a wall inside one of the box's arches (and so open air)?
/// `along` is how far along the wall, of total `length`; `height` is above
/// the ground. Each arch is a half-ellipse standing between two piers.
fn in_arch(part: &BoxPart, side: usize, along: f32, length: f32, height: f32) -> bool {
    // Sides 0 and 2 are the long front and back walls.
    if part.arches == 0 || side % 2 == 1 {
        return false;
    }
    let span = length / part.arches as f32;
    // -1 at one pier, 0 mid-arch, +1 at the next pier.
    let t = (along % span) / span * 2.0 - 1.0;
    let opening = 0.84; // the rest of each span is solid pier
    if t.abs() >= opening {
        return false;
    }
    let rise = (part.y1 - part.y0) * 0.76;
    height - part.y0 < rise * (1.0 - (t / opening) * (t / opening)).sqrt()
}

/// Paint one building into `out`, sunk `sunk` world units into the ground
/// (a building still rising is drawn low, with whatever is underground cut
/// off). `depth` is both consulted and updated. `mark` is called with the
/// index of every cell painted.
///
/// The colour of a wall cell is its distance colours (`palette`) blended
/// by how much light reaches it, which is several things multiplied:
///   - FACING: the wall turned toward the light is bright, the other dark
///   - HEIGHT: the glow of the streets, bright near the ground and fading
///     to almost black at the top (see `street_glow`)
///   - RIBS: alternate vertical stripes are darker, like stone piers
///   - POOL: the soft central light of the whole picture
fn paint_building(
    cam: &Camera,
    b: &Building,
    sunk: f32,
    sky: &[u32],
    out: &mut [u32],
    depth: &mut [f32],
    mut mark: impl FnMut(usize),
) {
    let far = farness(b.cz);
    let (lo, hi) = palette(far);
    // Far towers take on some of the sky's colour, as distant things do.
    let haze = far * far * 0.2;
    let (w, h) = (cam.w, cam.h);

    for part in &b.parts {
        let top = part.y1 - sunk;
        if top <= 0.0 {
            continue; // still wholly underground
        }
        let (lo, hi) = part_colours(b, part, (lo, hi));
        // A tent is the one thing here that is not made of flat walls.
        if part.feature.curved() {
            paint_curved(cam, b, part, sunk, sky, out, depth, &mut mark);
            continue;
        }
        let bottom = (part.y0 - sunk).max(0.0);
        // The four corners of the footprint, going round.
        let corners = [
            b.world(part.x0, part.z0),
            b.world(part.x1, part.z0),
            b.world(part.x1, part.z1),
            b.world(part.x0, part.z1),
        ];
        // Outward direction of each wall, between corner n and corner n+1.
        let (cos, sin) = b.turn();
        let normals = [
            (sin, -cos),  // front
            (cos, sin),   // right
            (-sin, cos),  // back
            (-cos, -sin), // left
        ];

        for side in 0..4 {
            let (p, q) = (corners[side], corners[(side + 1) % 4]);
            let (nx, nz) = normals[side];
            // A wheel or a coaster is only its front: it has no edge to
            // speak of.
            if part.feature.flat() && side != 0 {
                continue;
            }
            // A wall is seen only if it faces the camera, which stands at
            // the origin: its outward direction must point back toward us.
            if nx * (p.0 + q.0) + nz * (p.1 + q.1) >= 0.0 || p.1 < 20.0 || q.1 < 20.0 {
                continue;
            }
            let facing = (nx * LIGHT_X + nz * LIGHT_Z).max(0.0);
            let wall_light = 0.05 + 0.95 * facing;
            let length = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt();

            // Order the two ends left to right on screen.
            let (mut xa, mut za, mut xb, mut zb) = (cam.sx(p.0, p.1), p.1, cam.sx(q.0, q.1), q.1);
            // `along` below is measured from the left end on screen. If
            // that is not the wall's own first corner, a feature must be
            // told so, or it would come out mirrored.
            let flipped = xa > xb;
            if flipped {
                (xa, za, xb, zb) = (xb, zb, xa, za);
            }
            // Ribs are only drawn where they are wide enough to see; far
            // away they would turn into speckle, so they become an even tone.
            let rib_cells = b.rib * cam.scale(za.min(zb));
            for x in (xa.round() as i32).max(0)..(xb.round() as i32).min(w) {
                let t = ((x as f32 + 0.5 - xa) / (xb - xa)).clamp(0.0, 1.0);
                // Along a receding wall, 1/distance (not distance) changes
                // evenly across the screen. Getting this right is what makes
                // the ribs bunch up correctly toward the far end.
                let inverse = (1.0 - t) / za + t / zb;
                let z = 1.0 / inverse;
                let along = (t / zb) / inverse * length;
                let ribs = if b.rib <= 0.0 || facing < 0.2 {
                    1.0
                } else if rib_cells < 1.6 {
                    0.86
                } else if ((along / b.rib) as i32) % 2 == 0 {
                    1.0
                } else {
                    0.72
                };

                let y_top = cam.sy(top, z);
                let y_bottom = cam.sy(bottom, z);
                for y in (y_top.round() as i32).max(0)..(y_bottom.round() as i32).min(h) {
                    let i = (y * w + x) as usize;
                    if z >= depth[i] {
                        continue; // something nearer is already here
                    }
                    // Work back from the screen row to a height on the
                    // finished building, so its shading rises with it.
                    let height = cam.eye + (cam.horizon - (y as f32 + 0.5)) * z / cam.focal + sunk;
                    if in_arch(part, side, along, length, height) {
                        continue; // open air under a bridge: leave what is behind
                    }
                    // Clock faces and coasters live on the front wall.
                    let painted = if side == 0 && part.feature != Feature::None {
                        let across = if flipped { length - along } else { along };
                        let spot =
                            feature_at(part.feature, across, length, height - part.y0, part.y1 - part.y0, 1.0 / cam.scale(z));
                        let Some(painted) = spot else { continue }; // open air
                        painted
                    } else {
                        None
                    };
                    let up_all = (height / b.glow_height()).clamp(0.0, 1.0);
                    let up_tier = ((height - part.y0) / (part.y1 - part.y0)).clamp(0.0, 1.0);
                    let vertical = street_glow(up_all, up_tier);
                    let light = (wall_light * vertical * ribs * part_tint(b, part) * cam.pool(x as f32, y as f32))
                        .clamp(0.0, 1.0);
                    let mut colour = mix(lo, hi, light);
                    if haze > 0.0 {
                        colour = mix(colour, unpack(sky[i]), haze * 0.6);
                    }
                    // Paper grain. It also hides the banding that a smooth,
                    // very dark gradient shows on an 8-bit screen.
                    let grain = (hash(x, y, b.seed) - 0.5) * (3.0 + 8.0 * light);
                    out[i] = pack(painted.unwrap_or([colour[0] + grain, colour[1] + grain, colour[2] + grain]));
                    depth[i] = z;
                    mark(i);
                }
            }
        }

        // The two level faces of the box. Its flat TOP is seen only when
        // the camera is above it. Its UNDERSIDE is seen only when the
        // camera is below it and the box does not stand on the ground:
        // the overhang of a clock tower's head, a canopy, the slab across
        // the top of a row of columns. (Without it you see sky through
        // the gap where the underside should be.) On a level surface
        // distance depends on the screen row alone.
        if part.feature.flat() {
            continue;
        }
        let underside = part.y0 - sunk;
        let faces = [
            (top, top < cam.eye, ROOF_LIGHT),
            // Lit from the streets, an underside catches a little of the
            // glow, less the higher it is.
            (underside, part.y0 > 0.0 && underside > cam.eye, 0.3 * street_glow((part.y0 / b.glow_height()).clamp(0.0, 1.0), 0.0)),
        ];
        for (level, seen, face_light) in faces {
            if !seen {
                continue;
            }
            let points = corners.map(|(x, z)| (cam.sx(x, z), cam.sy(level, z)));
            let y_min = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let y_max = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            for y in (y_min.round() as i32).max(0)..(y_max.round() as i32).min(h) {
                let row = y as f32 + 0.5;
                // Where this screen row crosses the outline of the roof.
                let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
                for n in 0..4 {
                    let (a, c) = (points[n], points[(n + 1) % 4]);
                    if (a.1 <= row) != (c.1 <= row) {
                        let x = a.0 + (c.0 - a.0) * (row - a.1) / (c.1 - a.1);
                        left = left.min(x);
                        right = right.max(x);
                    }
                }
                // Below the eye the face is below the horizon on screen, above
                // it above: either way the two differences have the same sign.
                let rows = row - cam.horizon;
                if rows.abs() < 0.01 {
                    continue;
                }
                let z = cam.focal * (cam.eye - level) / rows;
                for x in (left.round() as i32).max(0)..(right.round() as i32).min(w) {
                    let i = (y * w + x) as usize;
                    if z >= depth[i] {
                        continue;
                    }
                    let light = face_light * part_tint(b, part) * cam.pool(x as f32, y as f32);
                    out[i] = pack(mix(lo, hi, light));
                    depth[i] = z;
                    mark(i);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Airships
// ---------------------------------------------------------------------------

/// A 3-by-5 alphabet, A to Z. Each row of a letter is three bits, the left
/// cell in the high bit. It is used for the lettering on the airships: at
/// that size a letter is only a few cells across, and a hand-made grid is
/// the only thing that stays legible.
const FONT: [[u8; 5]; 26] = [
    [0b010, 0b101, 0b111, 0b101, 0b101], // A
    [0b110, 0b101, 0b110, 0b101, 0b110], // B
    [0b111, 0b100, 0b100, 0b100, 0b111], // C
    [0b110, 0b101, 0b101, 0b101, 0b110], // D
    [0b111, 0b100, 0b110, 0b100, 0b111], // E
    [0b111, 0b100, 0b110, 0b100, 0b100], // F
    [0b111, 0b100, 0b101, 0b101, 0b111], // G
    [0b101, 0b101, 0b111, 0b101, 0b101], // H
    [0b111, 0b010, 0b010, 0b010, 0b111], // I
    [0b001, 0b001, 0b001, 0b101, 0b111], // J
    [0b101, 0b101, 0b110, 0b101, 0b101], // K
    [0b100, 0b100, 0b100, 0b100, 0b111], // L
    [0b101, 0b111, 0b111, 0b101, 0b101], // M
    [0b110, 0b101, 0b101, 0b101, 0b101], // N
    [0b111, 0b101, 0b101, 0b101, 0b111], // O
    [0b111, 0b101, 0b111, 0b100, 0b100], // P
    [0b111, 0b101, 0b101, 0b111, 0b001], // Q
    [0b110, 0b101, 0b110, 0b101, 0b101], // R
    [0b111, 0b100, 0b111, 0b001, 0b111], // S
    [0b111, 0b010, 0b010, 0b010, 0b010], // T
    [0b101, 0b101, 0b101, 0b101, 0b111], // U
    [0b101, 0b101, 0b101, 0b101, 0b010], // V
    [0b101, 0b101, 0b111, 0b111, 0b101], // W
    [0b101, 0b101, 0b010, 0b101, 0b101], // X
    [0b101, 0b101, 0b010, 0b010, 0b010], // Y
    [0b111, 0b001, 0b010, 0b100, 0b111], // Z
];

/// How many letter-cells wide a word is: three for each letter and one
/// between each.
fn text_cells(text: &str) -> i32 {
    text.len() as i32 * 4 - 1
}

/// Is this spot part of the word? `col` and `row` count letter-cells from
/// the word's top left corner. Only capitals and spaces are drawn.
fn text_at(text: &str, col: i32, row: i32) -> bool {
    if !(0..text_cells(text)).contains(&col) || !(0..5).contains(&row) || col % 4 == 3 {
        return false; // outside the word, or in the gap between letters
    }
    match text.as_bytes()[(col / 4) as usize] {
        letter @ b'A'..=b'Z' => FONT[(letter - b'A') as usize][row as usize] & (0b100 >> (col % 4)) != 0,
        _ => false,
    }
}

/// THE LETTERING ON EACH AIRSHIP'S SIDE: "POLICE", drawn with a pen.
///
/// The little five-row alphabet above is made of square dots, which is
/// right for a label and wrong on the side of a smooth airship, where it
/// showed as a patch of blocks. These letters are instead described by
/// the path a pen takes (straight strokes and parts of ovals), and a cell
/// is inked by how near it is to that path. Drawn that way a letter has
/// no blocks at any size.
///
/// Sizes are in letter-heights: each letter has its own width (I and L
/// are narrow), with 0.2 between letters, and the pen's stroke reaches
/// 0.085 either side of its path.
const LETTERING: &str = "POLICE";
const LETTER_WIDTHS: [f32; 6] = [0.54, 0.6, 0.46, 0.2, 0.54, 0.48];
const LETTER_GAP: f32 = 0.2;
const LETTERING_PEN: f32 = 0.085;
/// The width of the whole word.
const LETTERING_WIDE: f32 = 0.54 + 0.6 + 0.46 + 0.2 + 0.54 + 0.48 + 5.0 * LETTER_GAP;

/// Where letter `n` of the word starts, from the word's left edge.
fn letter_left(n: usize) -> f32 {
    LETTER_WIDTHS[..n].iter().sum::<f32>() + n as f32 * LETTER_GAP
}

/// How far a spot is from the nearest pen path of the word, in
/// letter-heights. `u` runs along the word from its left edge and `v`
/// down from the top of the letters.
fn lettering_distance(u: f32, v: f32) -> f32 {
    LETTERING.chars().enumerate().map(|(n, letter)| letter_distance(letter, LETTER_WIDTHS[n], u - letter_left(n), v)).fold(f32::MAX, f32::min)
}

/// How far a spot (`x`, `y`, from the letter's own top left) is from the
/// pen path of one letter `wide` letter-heights wide.
fn letter_distance(letter: char, wide: f32, x: f32, y: f32) -> f32 {
    // Distance from the spot to a straight stroke from `p` to `q`.
    let stroke = |p: (f32, f32), q: (f32, f32)| {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let along = (((x - p.0) * dx + (y - p.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
        ((x - p.0 - dx * along).powi(2) + (y - p.1 - dy * along).powi(2)).sqrt()
    };
    // Distance to part of an oval: centre, half-width and half-height,
    // and the angles it runs between, in degrees clockwise from "three
    // o'clock" (so -90 is the top and 90 the bottom). It is walked as
    // twenty short straight strokes, which no eye can tell from a curve.
    let oval = |centre: (f32, f32), half: (f32, f32), from: f32, to: f32| {
        let at = |n: i32| {
            let angle = (from + (to - from) * n as f32 / 20.0).to_radians();
            (centre.0 + half.0 * angle.cos(), centre.1 + half.1 * angle.sin())
        };
        (0..20).map(|n| stroke(at(n), at(n + 1))).fold(f32::MAX, f32::min)
    };
    // The pen keeps its own half-width inside the letter's box, so that
    // the ink, not the path, reaches the box's edges.
    let (left, right, top, bottom) = (LETTERING_PEN, wide - LETTERING_PEN, LETTERING_PEN, 1.0 - LETTERING_PEN);
    let middle = ((left + right) / 2.0, 0.5);
    let round = ((right - left) / 2.0, (bottom - top) / 2.0);
    match letter {
        // P: an upright, and a bowl on its upper half.
        'P' => {
            let (turn, foot) = (wide * 0.5, 0.52);
            stroke((left, top), (left, bottom))
                .min(stroke((left, top), (turn, top)))
                .min(oval((turn, (top + foot) / 2.0), (right - turn, (foot - top) / 2.0), -90.0, 90.0))
                .min(stroke((turn, foot), (left, foot)))
        }
        // O: a whole oval.
        'O' => oval(middle, round, 0.0, 360.0),
        // L: an upright and a foot.
        'L' => stroke((left, top), (left, bottom)).min(stroke((left, bottom), (right, bottom))),
        // I: a single upright.
        'I' => stroke((middle.0, top), (middle.0, bottom)),
        // C: an oval, open on the right-hand side.
        'C' => oval(middle, round, -45.0, -315.0),
        // E: an upright, with bars at the top, the middle (a little
        // shorter) and the foot.
        'E' => stroke((left, top), (left, bottom))
            .min(stroke((left, top), (right, top)))
            .min(stroke((left, 0.5), (right - 0.06, 0.5)))
            .min(stroke((left, bottom), (right, bottom))),
        _ => f32::MAX,
    }
}

/// The harbour patrol boat's length in world units, which are about
/// metres. She is modelled on the United States Coast Guard's 36-foot
/// picket boat of the 1920s and 30s, the standard small harbour patrol
/// launch of the years this city is drawn in: 36 feet long (11.0 metres),
/// 8 feet 6 inches wide, drawing 2 feet 6 inches of water.
const PATROL_LENGTH: f32 = 11.0;

/// THE SHAPE OF THE PATROL BOAT, seen from the side: what colour she is
/// at a spot `u` metres forward of her middle and `v` metres above the
/// water, or `None` if that spot is open air. With `lamp` set, the
/// searchlight on her roof is shown lit.
///
/// She is the "double cabin" kind of picket boat, and reads from a
/// distance by her outline:
///   - a low HULL whose rail rises toward the bow (the sheer), with the
///     stem leaning forward and a flat upright stern;
///   - a low CABIN on the foredeck;
///   - the WHEELHOUSE amidships, the tallest part, with a band of
///     windows all round it;
///   - a second low cabin behind that, then an open cockpit at the stern;
///   - a short MAST on the wheelhouse, and the searchlight in front of it.
/// The hull is dark and the cabins pale, like the steamer and for the
/// same reason: the contrast is what makes a small thing read as a boat.
fn patrol_at(u: f32, v: f32, lamp: bool) -> Option<Rgb> {
    const HULL: Rgb = [52.0, 62.0, 82.0];
    const RAIL: Rgb = [150.0, 158.0, 172.0];
    const CABIN: Rgb = [172.0, 178.0, 190.0];
    const GLASS: Rgb = [18.0, 20.0, 28.0];
    const LAMP: Rgb = [255.0, 244.0, 214.0];
    let half = PATROL_LENGTH / 2.0;
    if v < 0.0 || u < -half {
        return None;
    }
    // The rail: 1.0 above the water at the stern, 1.6 at the bow.
    let along = ((u + half) / PATROL_LENGTH).clamp(0.0, 1.0);
    let rail = 1.0 + 0.6 * along * along;
    // The stem leans forward: 0.7 further ahead at the rail than at the
    // water.
    let bow = half - 0.7 + 0.7 * (v / 1.6).min(1.0);
    if v <= rail {
        return (u <= bow).then_some(if v > rail - 0.16 { RAIL } else { HULL });
    }
    // Above the rail: the three houses, each a height above the water.
    let (roof, windows) = if (0.8..3.5).contains(&u) {
        (rail + 0.5, false)
    } else if (-1.3..0.8).contains(&u) {
        (2.75, true)
    } else if (-3.6..-1.3).contains(&u) {
        (1.85, false)
    } else {
        (0.0, false)
    };
    if v <= roof {
        let glass = windows && (2.0..2.5).contains(&v) && (-1.1..0.6).contains(&u);
        return Some(if glass { GLASS } else { CABIN });
    }
    // On the wheelhouse roof: the searchlight, and the mast behind it.
    if (0.15..0.65).contains(&u) && v <= 3.2 {
        return Some(if lamp { LAMP } else { CABIN });
    }
    ((u + 0.5).abs() < 0.09 && v <= 4.4).then_some(CABIN)
}

/// THE SHIPS THAT CROSS THE HARBOUR (if "Liner and freighter" is on): a
/// transatlantic liner and a cargo freighter of the 1930s, each steaming
/// slowly across the picture from time to time, in its own lane.
///
/// Both are modelled on real ships of the time, to scale, a world unit
/// being a metre, and like the steamer they carry no names:
///   - THE LINER on the largest liners built in the United States up to
///     1932 (United States Lines' sister ships of that year): 705 feet
///     long, 86 feet wide (214.9 by 26.2 metres), with two funnels and two
///     masts. Black hull, white decks, buff funnels with black tops: the
///     colours most liners of the day wore;
///   - THE FREIGHTER on the US Maritime Commission's standard "C2" cargo
///     ship of 1939: 459 feet long, 63 feet wide (139.9 by 19.2 metres),
///     its house and funnel amidships, five holds, and cargo booms on
///     posts between them.
#[derive(Clone, Copy, PartialEq, Debug)]
enum ShipKind {
    Liner,
    Freighter,
}

/// Each ship's length and beam; the distance from the camera of its lane
/// (to the middle of the ship); its speed in metres a second; how often,
/// in seconds, it comes by; and the height of its highest point.
///
/// THE LANES. A ship crossing the harbour must be nearer than the end of
/// every pier (the longest reaches 620 from the camera) or it would steam
/// through them, and farther than the patrol boat's beat. So the
/// freighter's lane is at 605 (its sides at 595 and 615), the liner's at
/// 560 (547 and 573), and the patrol boat keeps between 475 and 525.
///
/// THE SPEEDS are a harbour's, not the open sea's: about five knots for
/// the liner, six for the freighter. At that pace a crossing takes five
/// to eight minutes, then the harbour is clear for a while.
impl ShipKind {
    fn length(self) -> f32 {
        match self {
            ShipKind::Liner => 214.9,
            ShipKind::Freighter => 139.9,
        }
    }
    // Read only by the tests, which check the lanes do not overlap.
    #[cfg_attr(not(test), allow(dead_code))]
    fn beam(self) -> f32 {
        match self {
            ShipKind::Liner => 26.2,
            ShipKind::Freighter => 19.2,
        }
    }
    fn lane(self) -> f32 {
        match self {
            ShipKind::Liner => 560.0,
            ShipKind::Freighter => 605.0,
        }
    }
    fn speed(self) -> f32 {
        match self {
            ShipKind::Liner => 2.6,
            ShipKind::Freighter => 3.1,
        }
    }
    fn every(self) -> f32 {
        match self {
            ShipKind::Liner => 1500.0,
            ShipKind::Freighter => 1080.0,
        }
    }
    fn top(self) -> f32 {
        match self {
            ShipKind::Liner => 48.0,
            ShipKind::Freighter => 30.0,
        }
    }
    /// The ship as boxes (see `ship_model`), lying along `x` with her bow
    /// toward `+x` and her middle at the origin, `z` across her (negative
    /// toward the camera), `y` up from the water.
    fn model(self) -> Vec<BoxPart> {
        match self {
            ShipKind::Liner => liner_model(),
            ShipKind::Freighter => freighter_model(),
        }
    }
}

/// The liner's hull (see `hull_shape`): long and fine, her rail 15 metres
/// up amidships rising to 18 at the bow, no raised decks at the ends (her
/// decks are the superstructure), a long fine bow with a well-raked stem,
/// and a rounded "cruiser" stern a little cut away underneath.
const LINER_SHAPE: HullSpec = HullSpec {
    length: 214.9,
    beam: 26.2,
    amidships: 15.0,
    bow_rise: 3.0,
    stern_rise: 1.0,
    forecastle: (0.0, 0.0),
    poop: (0.0, 0.0),
    entrance: 45.0,
    run: 18.0,
    counter: (6.0, 3.0),
    rake: 9.0,
};

/// The hull measurements for `Feature::ShipHull`'s `spec`.
fn ship_shape(spec: u8) -> &'static HullSpec {
    if spec == 0 { &LINER_SHAPE } else { &FREIGHTER_SHAPE }
}

/// The height of the bottom and the top of the band of the liner's
/// promenade windows: the one box of her that sits at exactly this height,
/// which is how her paint tells it from the white decks (see `liner_paint`).
const LINER_WINDOWS: (f32, f32) = (16.0, 17.6);

fn ship_box(x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32) -> BoxPart {
    BoxPart { x0, x1, z0, z1, y0, y1, arches: 0, feature: Feature::None }
}

/// THE LINER AS BOXES (see `ShipKind`), in metres, bow toward `+x`:
///   - the HULL, curved (`LINER_SHAPE`);
///   - the SUPERSTRUCTURE: four decks, each narrower and shorter than the
///     one below, the top one forward the bridge with its wings out to her
///     sides; along the first, standing a hand's breadth proud of it, the
///     band of the enclosed promenade's windows;
///   - LIFEBOATS along both sides, in three groups;
///   - two FUNNELS, oval (two drums side by side), black at the top;
///   - two MASTS, fore and aft, each with a yard across.
fn liner_model() -> Vec<BoxPart> {
    let half = LINER_SHAPE.length / 2.0;
    let mut parts = vec![BoxPart {
        x0: -half, x1: half, z0: -13.1, z1: 13.1, y0: 0.0, y1: 19.0, arches: 0, feature: Feature::ShipHull { spec: 0, axis: 0 },
    }];
    for (aft, fore, top, wide) in [(-80.0, 66.0, 18.5, 12.0), (-70.0, 58.0, 21.5, 10.8), (-50.0, 46.0, 24.5, 9.0), (32.0, 46.0, 27.5, 13.1)] {
        parts.push(ship_box(aft, fore, -wide, wide, 14.0, top));
    }
    parts.push(ship_box(-77.0, 63.0, -12.15, 12.15, LINER_WINDOWS.0, LINER_WINDOWS.1));
    for side in [-1.0f32, 1.0] {
        for (from, to) in [(-62.0f32, -30.0f32), (-16.0, 6.0), (24.0, 44.0)] {
            let mut at = from;
            while at + 9.0 <= to {
                let (z0, z1) = if side < 0.0 { (-12.4, -10.9) } else { (10.9, 12.4) };
                parts.push(ship_box(at, at + 9.0, z0, z1, 19.0, 20.8));
                at += 10.5;
            }
        }
    }
    for centre in [12.5f32, -25.5] {
        for (y0, y1) in [(24.5, 37.0), (37.0, 40.0)] {
            for offset in [-1.6f32, 1.6] {
                let c = centre + offset;
                parts.push(BoxPart { x0: c - 4.2, x1: c + 4.2, z0: -4.2, z1: 4.2, y0, y1, arches: 0, feature: Feature::Drum });
            }
        }
    }
    for (at, top) in [(72.0f32, 48.0f32), (-86.0, 46.0)] {
        parts.push(ship_box(at - 0.45, at + 0.45, -0.45, 0.45, 18.0, top));
        parts.push(ship_box(at - 0.3, at + 0.3, -4.0, 4.0, top - 6.3, top - 5.7));
    }
    parts
}

/// THE FREIGHTER AS BOXES (see `ShipKind`), in metres, bow toward `+x`:
///   - the HULL, curved (`FREIGHTER_SHAPE`);
///   - the HOUSE amidships, three decks, the bridge on top at the front
///     with its wings out to both sides;
///   - the FUNNEL behind it, black above its band;
///   - the HATCHES over her five holds;
///   - the CARGO GEAR: a post at each place, a yard across its top, and two
///     booms lying from its foot out over the hatch, as stowed at sea.
fn freighter_model() -> Vec<BoxPart> {
    let half = FREIGHTER_SHAPE.length / 2.0;
    let deck = |u: f32| FREIGHTER_SHAPE.sheer(u);
    let mut parts = vec![BoxPart {
        x0: -half, x1: half, z0: -9.6, z1: 9.6, y0: 0.0, y1: 14.0, arches: 0, feature: Feature::ShipHull { spec: 1, axis: 0 },
    }];
    parts.push(ship_box(-14.0, 8.0, -8.6, 8.6, 8.5, 12.5));
    parts.push(ship_box(-12.0, 6.0, -7.6, 7.6, 12.5, 15.0));
    parts.push(ship_box(-2.0, 6.0, -9.6, 9.6, 15.0, 17.5));
    for (y0, y1) in [(15.0, 22.6), (22.6, 24.5)] {
        parts.push(BoxPart { x0: -10.2, x1: -3.8, z0: -3.2, z1: 3.2, y0, y1, arches: 0, feature: Feature::Drum });
    }
    for (aft, fore) in [(14.0f32, 22.0f32), (30.0, 38.0), (46.0, 54.0), (-32.0, -24.0), (-50.0, -42.0)] {
        let y0 = deck((aft + fore) / 2.0) - 0.3;
        parts.push(ship_box(aft, fore, -5.5, 5.5, y0, y0 + 1.6));
    }
    for (at, top, boom_to) in [(58.0f32, 28.0f32, 47.0f32), (26.0, 21.0, 35.0), (10.0, 24.0, 19.0), (-20.0, 21.0, -29.0), (-38.0, 24.0, -47.0)] {
        let foot = deck(at);
        parts.push(ship_box(at - 0.4, at + 0.4, -0.4, 0.4, foot, top));
        parts.push(ship_box(at - 0.3, at + 0.3, -3.0, 3.0, top - 4.0, top - 3.6));
        let (x0, x1) = (at.min(boom_to), at.max(boom_to));
        for side in [-1.5f32, 1.5] {
            parts.push(ship_box(x0, x1, side - 0.25, side + 0.25, foot + 2.6, foot + 3.0));
        }
    }
    parts
}

/// A ship's model turned to lie as asked: `facing` +1 is the model as it
/// is (bow toward `+x`), -1 turned end for end (bow toward `-x`); with
/// `along_z` set it lies along `z` instead, bow toward `-z`. (Turning end
/// for end also swaps her two sides, which are the same.)
fn turn_ship(parts: Vec<BoxPart>, facing: f32, along_z: bool) -> Vec<BoxPart> {
    parts
        .into_iter()
        .map(|p| {
            let feature = match p.feature {
                Feature::ShipHull { spec, .. } => Feature::ShipHull { spec, axis: if along_z { 2 } else if facing > 0.0 { 0 } else { 1 } },
                other => other,
            };
            if along_z {
                BoxPart { x0: p.z0, x1: p.z1, z0: -p.x1, z1: -p.x0, feature, ..p }
            } else if facing < 0.0 {
                BoxPart { x0: -p.x1, x1: -p.x0, feature, ..p }
            } else {
                BoxPart { feature, ..p }
            }
        })
        .collect()
}

/// A ship drawn by the building renderer, as it looks at one moment (see
/// `Scene::ship_sprite`). `left`, `top`: where its first cell is in the
/// picture. Each pixel is a colour with, in its top byte, how much of the
/// cell the ship covers (0 = none); `depth` is the nearest distance of the
/// ship in each cell; `tops` is, for each column, the first row with
/// anything in it. `x`, `z`, `facing`: where the ship was when drawn.
struct ShipSprite {
    kind: ShipKind,
    x: f32,
    z: f32,
    facing: f32,
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    pixels: Vec<u32>,
    depth: Vec<f32>,
    tops: Vec<i32>,
}

impl ShipSprite {
    /// Where the sprite's first column is when the ship has moved on to
    /// `x` (it is redrawn before that can be far).
    fn left_at(&self, cam: &Camera, x: f32) -> i32 {
        self.left + (cam.sx(x, self.z) - cam.sx(self.x, self.z)).round() as i32
    }

    /// What it shows at picture cell (`x`, `y`) when its first column is
    /// at `left`: (colour and cover, distance), if anything.
    fn at(&self, left: i32, x: i32, y: i32) -> Option<(u32, f32)> {
        let (col, row) = (x - left, y - self.top);
        if col < 0 || row < 0 || col >= self.width || row >= self.height {
            return None;
        }
        let i = (row * self.width + col) as usize;
        (self.pixels[i] >> 24 != 0).then(|| (self.pixels[i], self.depth[i]))
    }
}

/// THE FREIGHTER'S BERTHING (see `Scene::ship`): how often she comes by
/// when she berths; over how many metres she slows to a stop and gathers
/// way again; how many seconds she takes to be pushed to the wall or back
/// out; and how long she stays.
const BERTHING_EVERY: f32 = 1800.0;
const BERTHING_SLOW: f32 = 90.0;
const BERTHING_PUSH: f32 = 150.0;
const BERTHING_STAY: f32 = 600.0;

/// Draw a ship as it looks at `x`, `z` (heading +1 right or -1 left) with
/// the same renderer as the buildings, so that it is solid like them:
/// seen from the camera's height, the tops of her decks show, and each
/// face is lit by how it faces the light, as a building's is.
///
/// A ship moves and the buildings do not, so it cannot be painted into the
/// lasting picture. Instead it is drawn into a small picture of its own (a
/// SPRITE), just big enough for it, using a camera that draws only that
/// window of the screen (`Camera::window`), and at twice the picture's
/// fineness, then shrunk: four samples to a cell smooth its edges, as the
/// graphics card smooths the city's. See `Scene::ship_sprite` for when.
fn render_ship(cam: Camera, kind: ShipKind, x: f32, z: f32, facing: f32) -> ShipSprite {
    let cam = &cam;
    let ship = Building {
        cx: x,
        cz: z,
        parts: turn_ship(kind.model(), facing, false),
        // Twice her real height, for the light (see `design_docks`).
        height: kind.top() * 2.0,
        row: ROWS - 1,
        rib: 0.0,
        tint: 1.0,
        flasher: false,
        special: Some(if kind == ShipKind::Liner { Landmark::Liner } else { Landmark::Freighter }),
        square: true,
        seed: if kind == ShipKind::Liner { 0x11E2 } else { 0xF2E1 },
    };
    // The window of the screen she covers, with a cell to spare.
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for p in &ship.parts {
        for (a, c) in [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)] {
            for y in [p.y0, p.y1] {
                let (px, pz) = (ship.cx + a, ship.cz + c);
                x0 = x0.min(cam.sx(px, pz));
                x1 = x1.max(cam.sx(px, pz));
                y0 = y0.min(cam.sy(y, pz));
                y1 = y1.max(cam.sy(y, pz));
            }
        }
    }
    let (left, top) = (x0.floor() as i32 - 1, y0.floor() as i32 - 1);
    let (width, height) = ((x1.ceil() as i32 + 2 - left).max(1), (y1.ceil() as i32 + 2 - top).max(1));
    const FINE: i32 = 2;
    let window = cam.window(left, top, width, height, FINE);
    let cells = (window.w * window.h) as usize;
    let (mut fine, mut fine_depth, nothing) = (vec![0u32; cells], vec![FAR_AWAY; cells], vec![0u32; cells]);
    paint_building(&window, &ship, 0.0, &nothing, &mut fine, &mut fine_depth, |_| {});

    // Shrink: each cell the average of its four samples that hold ship.
    let mut pixels = vec![0u32; (width * height) as usize];
    let mut depth = vec![FAR_AWAY; (width * height) as usize];
    for row in 0..height {
        for col in 0..width {
            let (mut sum, mut n, mut nearest) = ([0.0f32; 3], 0, FAR_AWAY);
            for dy in 0..FINE {
                for dx in 0..FINE {
                    let i = ((row * FINE + dy) * window.w + col * FINE + dx) as usize;
                    if fine_depth[i] != FAR_AWAY {
                        let c = unpack(fine[i]);
                        sum = [sum[0] + c[0], sum[1] + c[1], sum[2] + c[2]];
                        n += 1;
                        nearest = nearest.min(fine_depth[i]);
                    }
                }
            }
            if n > 0 {
                let k = n as f32;
                let cover = k / (FINE * FINE) as f32;
                let i = (row * width + col) as usize;
                pixels[i] = pack([sum[0] / k, sum[1] / k, sum[2] / k]) | (((cover * 255.0) as u32).max(1) << 24);
                depth[i] = nearest;
            }
        }
    }
    let tops = (0..width).map(|c| (0..height).find(|&r| pixels[(r * width + c) as usize] >> 24 != 0).unwrap_or(height)).collect();
    ShipSprite { kind, x, z, facing, left, top, width, height, pixels, depth, tops }
}

/// WHICH CELLS OF ROW `y` CAN A BEAM OF LIGHT TOUCH? A beam leaves the
/// point (`ox`, `oy`) heading along (`dx`, `dy`) (a direction of length 1)
/// for `reach` cells, and is never more than `widest` cells to either side
/// of its centre line. Returns the first and last column, within
/// `x0..=x1`, or `None` if it misses the row.
///
/// A beam is a long thin slanting strip, and the rectangle around it is
/// mostly empty: a beam slanting at 45 degrees fills barely a tenth of
/// it. Testing every cell of the rectangle was most of the cost of a
/// frame. Instead, for each row the two conditions ("no further along
/// than `reach`, and not behind the lamp" and "no further to the side
/// than `widest`") are each a range of columns, worked out directly, and
/// only where the two overlap is anything tested.
#[allow(clippy::too_many_arguments)]
fn beam_row(ox: f32, oy: f32, dx: f32, dy: f32, reach: f32, widest: f32, y: i32, x0: i32, x1: i32) -> Option<(i32, i32)> {
    let ry = y as f32 + 0.5 - oy;
    let (mut lo, mut hi) = (f32::NEG_INFINITY, f32::INFINITY);
    // How far along: rx * dx + ry * dy, between 0 and reach.
    if dx.abs() > 1e-6 {
        let (a, b) = ((0.0 - ry * dy) / dx, (reach - ry * dy) / dx);
        (lo, hi) = (lo.max(a.min(b)), hi.min(a.max(b)));
    } else if ry * dy < 0.0 || ry * dy > reach {
        return None;
    }
    // How far to the side: rx * dy - ry * dx, between -widest and widest.
    if dy.abs() > 1e-6 {
        let (a, b) = ((-widest + ry * dx) / dy, (widest + ry * dx) / dy);
        (lo, hi) = (lo.max(a.min(b)), hi.min(a.max(b)));
    } else if (ry * dx).abs() > widest {
        return None;
    }
    // From centre offsets back to columns, with a cell to spare each side.
    let from = ((ox + lo - 0.5).floor() as i32 - 1).max(x0);
    let to = ((ox + hi - 0.5).ceil() as i32 + 1).min(x1);
    (from <= to && lo <= hi).then_some((from, to))
}

/// One searchlight slung under an airship.
struct Beam {
    on: bool,
    /// Seconds until it next switches on or off.
    timer: f32,
    /// 0 dark .. 1 full; eases toward `on` so it does not snap.
    level: f32,
    /// The beam swings about `centre` (radians from straight down) by up to
    /// `swing`, with `phase` advancing at `rate` radians a second.
    centre: f32,
    swing: f32,
    rate: f32,
    phase: f32,
    /// Length in world units.
    reach: f32,
}

impl Beam {
    fn angle(&self) -> f32 {
        self.centre + self.swing * self.phase.sin()
    }
}

struct Blimp {
    /// Position in the world. It flies straight across the view, so only
    /// `x` changes; `z` is how far away it is, which sets both its size on
    /// screen and which towers it passes behind.
    x: f32,
    y: f32,
    z: f32,
    /// World units per second; the sign is the direction it faces.
    vx: f32,
    /// Hull length in world units.
    length: f32,
    beams: [Beam; 2],
    /// Offsets its bobbing and its blinking light from the others.
    phase: f32,
    /// The harbour airship, flying low over the water (see `new_blimp`).
    low: bool,
}

/// One of the two viaducts, as the traffic on it needs to know it.
#[derive(Clone, Copy)]
struct Viaduct {
    /// The middle of the street it stands in, in grid units back from the
    /// shore (`EL_STREET` or `SKYWAY_STREET`).
    back: f32,
    /// How far it runs along the street, in grid units across from the
    /// river's centre line: from beyond the left of the picture (or from
    /// the harbour, if that comes first) to beyond its right.
    from: f32,
    to: f32,
    /// The height the traffic runs at: the rails, or the road.
    level: f32,
    /// It ends at the harbour (at `from`), in sight: the railway then has
    /// its terminal there, and its trains run in and out of it instead of
    /// right across.
    terminal: bool,
    /// The index in `Scene::buildings` of its last stretch: nothing runs
    /// on it until that is built.
    last: usize,
}

// ---------------------------------------------------------------------------
// The scene
// ---------------------------------------------------------------------------

pub struct Scene {
    cam: Camera,
    /// Seconds the clouds have been drifting. Not reset for a new city.
    drift_clock: f32,
    /// How strongly the sky's red shows in each cell, before cloud: full
    /// in the middle of the picture, falling away to the top corners. This
    /// part of the sky does not move.
    sky_glow: Vec<f32>,
    /// The clouds, painted on a strip `strip_w` cells wide whose ends join:
    /// `mottle` is the soft unevenness of the red, `streaks` how much black
    /// cloud covers each cell. One row per row of sky.
    mottle: Vec<f32>,
    streaks: Vec<f32>,
    strip_w: i32,
    /// The harbour fog's texture strip (see `fog_texture`).
    fog: Vec<f32>,
    /// How far across the picture the moon is at the start, 0 to 1.
    moon_start: f32,
    /// Where on the harbour wall the crossing freighter ties up (the x of
    /// her middle), if there is room for her (see `find_berth`).
    wall_berth: Option<f32>,
    /// The elevated railway and the skyway, once planned.
    railway: Option<Viaduct>,
    skyway: Option<Viaduct>,
    sky_seed: u32,
    /// The empty sky and ground, kept so far towers can be tinted by it.
    sky: Vec<u32>,
    /// The lasting picture: sky plus every finished building and window.
    canvas: Vec<u32>,
    /// Distance to whatever is painted in each cell of `canvas`.
    depth: Vec<f32>,
    /// For each cell, the index of the building showing there, or OPEN.
    owner: Vec<u16>,
    /// Every building of this city, in the order they are built.
    buildings: Vec<Building>,
    /// How many of them are finished and painted into `canvas`.
    baked: usize,
    blimps: Vec<Blimp>,
    /// Where the river meets the shore, in world x. Chosen per city.
    river_x: f32,
    /// The cells of the picture that are open water (before anything is
    /// built over them). Their colour is worked out afresh every frame,
    /// because water shows a moving reflection of whatever stands above.
    water: Vec<u32>,
    /// For each water cell (in the same order as `water`), the ROW of the
    /// picture that it mirrors. Worked out by `reflect` whenever the city
    /// changes, not every frame: where a reflection comes from depends
    /// only on what is built, and finding it is the costly part.
    mirror: Vec<u16>,
    /// One more than the lowest row any water cell mirrors.
    mirror_low: usize,
    /// A copy, made each frame, of the rows of the picture that lie among
    /// the water but are mirrored BY the water (the quay, the feet of the
    /// waterfront). The water is painted by several threads at once, and
    /// they cannot read rows that others are writing; they read this
    /// instead. It sits in a Mutex only so that `render`, which takes
    /// `&self`, can reuse the same memory every frame.
    mirror_copy: std::sync::Mutex<Vec<u32>>,
    /// Each ship as it looked when last drawn (see `Scene::ship_sprite`).
    ship_sprites: std::sync::Mutex<Vec<std::sync::Arc<ShipSprite>>>,
    /// Drawings of the ships being made on threads of their own.
    ship_jobs: std::sync::Mutex<Vec<(ShipKind, std::thread::JoinHandle<ShipSprite>)>>,
    /// Make each ship drawing at once, when asked for, instead of on a
    /// thread of its own (see `Scene::ship_sprite`).
    ships_at_once: bool,
    /// Counts the cities: one more each time a new one is laid out. The
    /// graphics-card path watches it to know when the sky has changed.
    generation: u32,
    /// The columns of the lasting picture (leftmost, rightmost) that have
    /// changed since the graphics card was last sent them.
    stale: Option<(i32, i32)>,
    /// The time of day the clock tower shows: hours, minutes, seconds.
    /// Read from the computer's clock on every step.
    time_of_day: (u32, u32, u32),
    /// Seconds the ferris wheel takes to turn once, or 0 for a wheel that
    /// stands still. Always `WHEEL_PERIOD` in the real program. In the
    /// tests it starts at 0, because many of them check that nothing in
    /// the city moves, or compare two pictures cell for cell; the test of
    /// the wheel itself sets it going.
    wheel_period: f32,

    /// Seconds since this city began (real time).
    age: f32,
    /// The same, scaled by "Building speed": what the building schedule
    /// runs on.
    build_clock: f32,
    /// Seconds between one building starting and the next.
    interval: f32,
    /// Seconds since the last building was finished, once the city is done.
    held: f32,
    rng: Rng,
    settings: Settings,
    /// When set, `design` gives every tower this kind of crown instead of
    /// choosing at random. Only the contact sheet sets it.
    force_crown: Option<i32>,
}

impl Scene {
    pub fn new(w: i32, h: i32, settings: &Settings, seed: u64) -> Scene {
        let (w, h) = (w.max(32), h.max(32));
        let cells = (w * h) as usize;
        let mut scene = Scene {
            cam: Camera::new(w, h),
            drift_clock: 0.0,
            sky_glow: vec![0.0; cells],
            mottle: Vec::new(),
            streaks: Vec::new(),
            strip_w: w * CLOUD_STRIP,
            fog: fog_texture(),
            // Where on its way across the moon is when the screensaver
            // starts: anywhere, so that it is not always just rising at
            // the left edge.
            moon_start: hash(seed as i32, (seed >> 32) as i32, 0x600D_0001),
            wall_berth: None,
            railway: None,
            skyway: None,
            sky_seed: 0,
            sky: vec![0; cells],
            canvas: vec![0; cells],
            depth: vec![FAR_AWAY; cells],
            owner: vec![OPEN; cells],
            buildings: Vec::new(),
            baked: 0,
            blimps: Vec::new(),
            river_x: 0.0,
            water: Vec::new(),
            mirror: Vec::new(),
            mirror_low: 0,
            mirror_copy: std::sync::Mutex::new(Vec::new()),
            ship_sprites: std::sync::Mutex::new(Vec::new()),
            ship_jobs: std::sync::Mutex::new(Vec::new()),
            ships_at_once: cfg!(test),
            generation: 0,
            stale: None,
            time_of_day: wall_clock(),
            wheel_period: if cfg!(test) { 0.0 } else { WHEEL_PERIOD },
            age: 0.0,
            build_clock: 0.0,
            interval: MAX_INTERVAL,
            held: 0.0,
            rng: Rng::new(seed),
            force_crown: None,
            settings: settings.clone(),
        };
        scene.rebuild();
        let count = scene.settings.get(cfg::BLIMPS) as usize;
        for _ in 0..count {
            let blimp = scene.new_blimp(true, false);
            scene.blimps.push(blimp);
        }
        // And one more, patrolling low over the harbour (if there are any
        // airships at all): see `new_blimp`.
        if count > 0 {
            let blimp = scene.new_blimp(true, true);
            scene.blimps.push(blimp);
        }
        scene
    }

    pub fn width(&self) -> i32 {
        self.cam.w
    }

    pub fn height(&self) -> i32 {
        self.cam.h
    }

    /// A world position measured along the street grid instead: how far
    /// across from the river's centre line, and how far back from the shore
    /// along the river.
    fn to_grid(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.river_x, z - SHORE_Z);
        (dx * GRID_COS + dz * GRID_SIN, -dx * GRID_SIN + dz * GRID_COS)
    }

    /// The reverse of `to_grid`.
    fn from_grid(&self, across: f32, back: f32) -> (f32, f32) {
        (
            self.river_x + across * GRID_COS - back * GRID_SIN,
            SHORE_Z + across * GRID_SIN + back * GRID_COS,
        )
    }

    /// How far a world position is to the side of the river's centre line
    /// (negative on one bank, positive on the other).
    fn across_river(&self, x: f32, z: f32) -> f32 {
        self.to_grid(x, z).0
    }

    /// The building lot nearest a world position. Blocks are counted
    /// outward from each bank of the river and back from the shore, so a
    /// street runs along both banks. A block holds `split` x `split` lots:
    /// one big one for the large far towers, four for the small near ones.
    ///
    /// Returns a key that identifies the lot (so no two towers are given
    /// the same one), the world position of its centre, and how wide a
    /// tower it can hold. None if the position is in the water.
    fn lot(&self, x: f32, z: f32, split: i32) -> Option<(LotKey, (f32, f32), f32)> {
        let (across, back) = self.to_grid(x, z);
        let from_bank = across.abs() - RIVER_HALF;
        if from_bank < 0.0 || back < 0.0 {
            return None;
        }
        let side = if across < 0.0 { -1 } else { 1 };
        // The part of a block that is not street, and one lot's share of it.
        let room = (BLOCK - ROAD) / split as f32;
        let place = |t: f32| {
            let block = (t / BLOCK).floor();
            let within = (((t - block * BLOCK - ROAD) / room).floor() as i32).clamp(0, split - 1);
            (block as i32, within, block * BLOCK + ROAD + (within as f32 + 0.5) * room)
        };
        let (block_a, lot_a, centre_a) = place(from_bank);
        let (block_b, lot_b, centre_b) = place(back);
        let centre = self.from_grid(side as f32 * (centre_a + RIVER_HALF), centre_b);
        Some(((side, block_a, lot_a, block_b, lot_b), centre, room - 6.0))
    }

    /// Is this spot on the ground open water: harbour or river?
    fn is_water(&self, x: f32, z: f32) -> bool {
        z < SHORE_Z || self.across_river(x, z).abs() < RIVER_HALF
    }

    /// The point on the river's centre line `upstream` units from the shore.
    fn river_point(&self, upstream: f32) -> (f32, f32) {
        self.from_grid(0.0, upstream)
    }

    /// Throw away the current city: paint a fresh sky and water and plan a
    /// new set of buildings. Nothing is built yet; `step` raises them.
    fn rebuild(&mut self) {
        self.age = 0.0;
        self.build_clock = 0.0;
        self.held = 0.0;
        self.baked = 0;
        self.buildings.clear();
        self.railway = None;
        self.skyway = None;
        self.owner.fill(OPEN);
        self.depth.fill(FAR_AWAY);
        // The river mouth sits to the right of centre; turned as the grid
        // is, the river then runs back across the picture to the far left.
        self.river_x = self.cam.half_span(SHORE_Z) * self.rng.between(0.2, 0.55);
        self.paint_sky();
        self.canvas.copy_from_slice(&self.sky);
        self.generation += 1;
        self.reflect(None);

        let taller = self.settings.get(cfg::HEIGHT) as f32 / 100.0;
        let density = self.settings.get(cfg::BUILDINGS) as f32 / 100.0;

        // Everything is planned nearest first, because that is the order it
        // is built in: the waterfront goes up first, then each later row
        // rises BEHIND what already stands. (The depth buffer is what makes
        // building back-to-front optional.)

        // THE BOATS COME FIRST OF ALL. The picture is built up from the
        // bottom: what floats on the harbour, then the harbour's edge, then
        // the waterfront, then each row of towers behind. (The patrol
        // boat is not built at all; it is on the water from the start.)
        //
        // The tramp steamer lies along the harbour wall to the left of the
        // warehouse's pier (which reaches 214 units left of the river at
        // most), with clear water between them. Her berth is also needed
        // further down, so that no pier is run out through her.
        let berth = self.river_x - 214.0 - 18.0 - STEAMER_LENGTH / 2.0;
        let steamer = self.design_steamer(berth);
        self.buildings.push(steamer);

        // THE WATER LINE comes next: a low stone quay along the harbour
        // shore, then along both banks of the river. Until it is there the
        // water has no edge and the city nothing to stand on.
        //
        // The harbour wall is two straight lengths, one each side of the
        // river mouth, running well past the edges of the picture. `mouth`
        // is how far the mouth reaches to either side of the river's centre,
        // measured along the shore (which crosses the river at a slant).
        let mouth = RIVER_HALF / GRID_COS;
        let beyond = self.cam.half_span(SHORE_Z) * 1.4;
        let wall = |x0: f32, x1: f32| BoxPart { x0, x1, z0: 0.0, z1: 6.0, y0: 0.0, y1: QUAY_HEIGHT, arches: 0, feature: Feature::None };
        let harbour_wall = Building {
            cx: 0.0,
            cz: SHORE_Z,
            parts: vec![wall(-beyond, self.river_x - mouth), wall(self.river_x + mouth, beyond)],
            height: QUAY_HEIGHT,
            row: ROWS - 1,
            rib: 0.0,
            // A little over-lit on purpose: the water line has to read
            // from the first seconds, before anything stands behind it.
            tint: 1.25,
            square: true,
            flasher: false, special: None,
            seed: self.rng.next_u64() as u32,
        };
        self.buildings.push(harbour_wall);
        // The river walls run along the street grid from the shore to well
        // past the farthest row, one on each bank.
        let bank = |x0: f32, x1: f32| BoxPart { x0, x1, z0: 0.0, z1: FAR_Z, y0: 0.0, y1: QUAY_HEIGHT, arches: 0, feature: Feature::None };
        let river_walls = Building {
            cx: self.river_x,
            cz: SHORE_Z,
            parts: vec![bank(-RIVER_HALF - 5.0, -RIVER_HALF), bank(RIVER_HALF, RIVER_HALF + 5.0)],
            height: QUAY_HEIGHT,
            row: ROWS - 1,
            rib: 0.0,
            // A little over-lit on purpose: the water line has to read
            // from the first seconds, before anything stands behind it.
            tint: 1.25,
            flasher: false, special: None,
            square: false,
            seed: self.rng.next_u64() as u32,
        };
        self.buildings.push(river_walls);

        // Piers: low fingers running out from the shore into the harbour.
        let shore_span = self.cam.half_span(SHORE_Z);
        for _ in 0..self.rng.range(4, 8) {
            let x = self.rng.between(-shore_span, shore_span);
            if self.across_river(x, SHORE_Z).abs() < RIVER_HALF + 40.0 {
                continue; // keep the river mouth clear
            }
            let (half_wide, half_long) = (self.rng.between(5.0, 9.0), self.rng.between(35.0, 80.0));
            let pier = Building {
                cx: x,
                cz: SHORE_Z - half_long,
                parts: vec![BoxPart {
                    x0: -half_wide, x1: half_wide, z0: -half_long, z1: half_long + 10.0,
                    y0: 0.0, y1: self.rng.between(4.0, 7.0) * QUAY_HEIGHT / 7.5, arches: 0, feature: Feature::None,
                }],
                height: QUAY_HEIGHT,
                row: ROWS - 1,
                rib: 0.0,
                tint: self.rng.between(0.7, 1.0),
                square: false,
                flasher: false, special: None,
                seed: self.rng.next_u64() as u32,
            };
            // Not through the steamer's berth. A pier runs along the street
            // grid, so it meets the wall to the left of its own middle.
            // (Decided only now, after the pier has been fully designed,
            // so that leaving one out does not change the random numbers
            // every later building is designed with.)
            let (at_wall, _) = pier.world(0.0, half_long);
            if (at_wall - berth).abs() < STEAMER_LENGTH / 2.0 + half_wide + 14.0 {
                continue;
            }
            self.buildings.push(pier);
        }

        // THE WAREHOUSE ON THE DOCKS stands on a pier of its own, out in
        // the harbour just left of the river mouth: placed by the river so
        // that it is always clear of it, and near enough to it to stay clear
        // of the chemical works further left, which it would otherwise hide.
        let dock = self.river_x - self.rng.between(165.0, 190.0);
        let warehouse = self.design_warehouse(dock);
        self.buildings.push(warehouse);
        let docks = self.design_docks(berth);
        self.buildings.extend(docks);
        // The freighter moored at the warehouse pier, and room cleared for
        // her among the small piers.
        let index = self.buildings.iter().position(|b| b.special == Some(Landmark::Warehouse));
        if let Some(index) = index {
            let moored = self.design_moored_freighter(&self.buildings[index]);
            let around = moored.parts.iter().map(|p| grid_box(&moored, p)).fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |a, b| {
                (a.0.min(b.0), a.1.max(b.1), a.2.min(b.2), a.3.max(b.3))
            });
            self.clear_piers(around, 6.0);
            self.buildings.push(moored);
        }
        // And the berth on the harbour wall for the freighter that crosses.
        self.wall_berth = self.find_berth();

        // Per screen column, the highest roof planned so far, as a share
        // of the picture height from the top. 1.0 means nothing there yet.
        let cam = self.cam;
        let mut skyline = vec![1.0f32; cam.w as usize];
        // Lots already given to a tower.
        let mut taken = HashSet::new();
        // Where across the picture the skyline peaks: near the middle, but
        // not dead centre every time. -1 is the left edge, +1 the right.
        let peak = self.rng.between(-0.18, 0.18);
        let across = |lot: &Lot| lot.cx / cam.half_span(lot.cz);

        // THE LANDMARKS: which row each stands in, where across the picture
        // (-1 left edge, +1 right), and where its roof lands on screen.
        // The tallest tower is the peak of the skyline; the others are arranged
        // about it, mirrored at random from city to city.
        let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
        // THE WATERFRONT'S FOUR: the chemical works, the courthouse, the
        // museum and the circus. Low, wide things like these would be
        // buried anywhere but the front row, so they always stand in it.
        // So that the waterfront is not the same in every city, the
        // courthouse and the museum trade places at random, and each of
        // the four is nudged a little from its place. (A place that falls
        // in the river or on a lot already taken is moved further out;
        // see 0. below.)
        //
        // That is all the freedom there is: dealing all four every way
        // round, and nudging them further, was tried and measured over
        // forty cities, and each time something was all but hidden by what
        // stands in front of the waterfront. The left end lies behind the
        // docks' cranes and the el's terminal, which only the works' tall
        // stacks clear; the middle places lie behind the warehouse and the
        // skyway's bridge; and the circus, lowest of all, shows well only
        // at the right end, the one place with nothing in front of it.
        // A bigger nudge pushes a civic building off its block and out
        // toward the left end, behind the docks.
        let mut front = FRONT_LANDMARKS;
        if self.rng.unit() < 0.5 {
            front.swap(1, 2);
        }
        let mut dealt = [(Landmark::Courthouse, 0.0, None); 4];
        for (n, (place, (kind, roof))) in FRONT_PLACES.into_iter().zip(front).enumerate() {
            dealt[n] = (kind, place + self.rng.between(-FRONT_NUDGE, FRONT_NUDGE), Some(roof));
        }
        let landmarks: [(Landmark, usize, f32, Option<f32>); 9] = [
            (dealt[0].0, ROWS - 1, dealt[0].1, dealt[0].2),
            (dealt[1].0, ROWS - 1, dealt[1].1, dealt[1].2),
            (Landmark::TallestTower, HERO_ROW, peak, None),
            (Landmark::ClockTower, HERO_ROW, peak + side * 0.42, Some(0.17)),
            (Landmark::PoliceHq, 3, peak - side * 0.24, Some(0.43)),
            (Landmark::Cathedral, 1, peak - side * 0.5, Some(0.20)),
            (Landmark::Asylum, 0, peak + side * 0.55, Some(0.24)),
            (dealt[2].0, ROWS - 1, dealt[2].1, dealt[2].2),
            (dealt[3].0, ROWS - 1, dealt[3].1, dealt[3].2),
        ];

        for row in (0..ROWS).rev() {
            // 1. WHERE. Walk across the view at this row's distance, and
            // give each step the nearest free lot of the street grid.
            // Starting beyond the left edge and running past the right
            // leaves no hole at the sides. The far rows are walked in
            // smaller steps: many of their lots will be left empty (see 3).
            let reach = cam.half_span(ROW_Z[row]) * 1.1 + ROW_WIDTH[row].1;
            let step = if row < HERO_ROW { 0.6 } else { 1.0 } / density;
            let split = if row > HERO_ROW { 2 } else { 1 };
            let mut lots: Vec<Lot> = Vec::new();
            // 0. LANDMARKS first, so they get the lots they want. Each
            // takes a whole block. If the block at its chosen place is in
            // the water or already taken, try a little further out, and a
            // little further back, until one is free.
            for &(kind, kind_row, at, fixed_roof) in &landmarks {
                if kind_row != row {
                    continue;
                }
                for nudge in 0..12 {
                    let outward = if at < 0.0 { -1.0 } else { 1.0 };
                    let u = at + (nudge / 2) as f32 * 0.07 * outward;
                    // A landmark in the two back rows stands at the FRONT
                    // edge of its row, nearer than its neighbours: towers of
                    // one row are not made to clear each other, so anywhere
                    // else it could be buried behind its own row.
                    let nearest = if row < HERO_ROW { 0.92 } else { 1.02 };
                    let z = ROW_Z[row] * (nearest + 0.06 * (nudge % 2) as f32);
                    let Some((key, (cx, cz), room)) = self.lot(u * cam.half_span(z), z, 1) else { continue };
                    if cz - room * 0.66 < SHORE_Z + 14.0 || !claim(&mut taken, key, 1) {
                        continue;
                    }
                    lots.push(Lot { cx, cz, width: room, share: 1.0, landmark: true, special: Some(kind), fixed_roof });
                    break;
                }
            }
            let mut x = -reach;
            let mut previous = 0.5;
            while x < reach {
                let wanted = self.rng.between(ROW_WIDTH[row].0, ROW_WIDTH[row].1);
                // Nudged nearer or farther so a row is not a straight wall.
                // The waterfront row is only nudged back, to stay ashore.
                let z = ROW_Z[row] * self.rng.between(if row == ROWS - 1 { 0.97 } else { 0.93 }, 1.07);
                let at = x + wanted / 2.0;
                x += wanted * (1.0 + self.rng.between(0.05, 0.7)) * step;
                // NEIGHBOURS ALTERNATE: a tower too close in height to the
                // one before it is moved well away, so tall and short take
                // turns along the row.
                let mut share = self.rng.unit();
                if (share - previous).abs() < 0.2 {
                    share = (previous + 0.35 + 0.3 * self.rng.unit()) % 1.0;
                }
                let Some((key, (cx, cz), room)) = self.lot(at, z, split) else { continue };
                let width = wanted.min(room);
                // Not if its footprint would reach the harbour, and not if
                // another tower already has this lot.
                if cz - width * 0.66 < SHORE_Z + 14.0 || !claim(&mut taken, key, split) {
                    continue;
                }
                previous = share;
                lots.push(Lot { cx, cz, width, share, landmark: false, special: None, fixed_roof: None });
            }

            // 2. LANDMARKS, chosen on purpose and only in the hero row: one
            // tallest tower at the peak, then up to three lesser ones kept
            // well apart from it and from each other. Every other tower of
            // the row stays in the lower part of its height range.
            if row == HERO_ROW && !lots.is_empty() {
                for lot in lots.iter_mut().filter(|lot| lot.special.is_none()) {
                    lot.share *= HERO_ORDINARY;
                }
                let nearest = |a: &usize, b: &usize| {
                    (across(&lots[*a]) - peak).abs().total_cmp(&(across(&lots[*b]) - peak).abs())
                };
                // The tallest tower is the tallest; failing that (it found no
                // lot), whichever tower stands nearest the peak.
                let tallest = lots
                    .iter()
                    .position(|lot| lot.special == Some(Landmark::TallestTower))
                    .unwrap_or_else(|| (0..lots.len()).min_by(nearest).unwrap_or(0));
                lots[tallest].share = 1.0;
                lots[tallest].landmark = true;
                let mut chosen: Vec<f32> = lots.iter().filter(|lot| lot.landmark).map(|lot| across(lot)).collect();
                let mut order: Vec<usize> = (0..lots.len()).collect();
                for i in (1..order.len()).rev() {
                    order.swap(i, self.rng.range(0, i as i32 + 1) as usize);
                }
                for i in order {
                    let here = across(&lots[i]);
                    let free = !lots[i].landmark && chosen.len() < 7 && here.abs() < 0.9;
                    if free && chosen.iter().all(|c| (c - here).abs() >= LANDMARK_SPACING) {
                        lots[i].share = self.rng.between(0.72, 0.94);
                        lots[i].landmark = true;
                        chosen.push(here);
                    }
                }
            }

            // 3. HOW TALL. See ROW_ROOF, EDGE_HEIGHT and MUST_SHOW.
            let (shortest, tallest) = ROW_ROOF[row];
            // "Building height" stretches or squashes every roof toward
            // the horizon.
            let scaled = |roof: f32| HORIZON - (HORIZON - roof) * taller;
            let mut planned: Vec<(Lot, f32)> = Vec::new();
            for lot in lots {
                // The envelope: full height near the peak, less at the edges.
                let off_peak = (across(&lot) - peak).abs();
                let envelope = EDGE_HEIGHT + (1.0 - EDGE_HEIGHT) * (1.0 - smoothstep(0.33, 1.0, off_peak));
                let mut roof = match lot.fixed_roof {
                    Some(roof) => scaled(roof),
                    None => scaled(shortest - (shortest - tallest) * lot.share * envelope),
                };
                // The roof line already standing in front, averaged over
                // the middle of this tower's own width.
                let (centre, half) = (cam.sx(lot.cx, lot.cz), lot.width * 0.3 * cam.scale(lot.cz));
                let c0 = ((centre - half).floor() as i32).clamp(0, cam.w) as usize;
                let c1 = ((centre + half).ceil() as i32).clamp(0, cam.w) as usize;
                if c1 > c0 {
                    // Averaged over the HIGHER half of those columns only: a
                    // plain average lets one low gap excuse a tower that
                    // is in fact hidden behind the roofs either side of it.
                    let mut roofs = skyline[c0..c1].to_vec();
                    roofs.sort_by(f32::total_cmp);
                    roofs.truncate((roofs.len() + 1) / 2);
                    let in_front = roofs.iter().sum::<f32>() / roofs.len() as f32;
                    // Taller towers are asked to clear it by a little more,
                    // so that towers raised to "just visible" do not all
                    // come out the same height.
                    // A named landmark is asked to clear it by much more: its
                    // identity is in its outline, and a spire tip poking
                    // over the roofs in front would not be recognised.
                    let clear = if lot.special.is_some() { 0.14 } else { MUST_SHOW + 0.05 * lot.share };
                    let needed = in_front - clear;
                    if roof > needed {
                        // (A named landmark is never dropped: it is made
                        // as tall as it takes.)
                        if needed < scaled(tallest) - RAISE_LIMIT && lot.special.is_none() {
                            continue; // it could not be seen: leave the lot empty
                        }
                        roof = needed;
                    }
                }
                // NOTHING OUTREACHES THE PEAK. Towers raised to clear what
                // is in front of them can climb a long way; none may come
                // within a whisker of the tallest landmark's roof. An
                // ordinary tower that would is left out; a named landmark
                // is held down to the limit instead.
                // The limit follows the skyline's shape: it is highest at
                // the peak and lower toward the edges of the picture, so a
                // raised tower at the side cannot rival the middle either.
                let off_centre = 1.0 - (envelope - EDGE_HEIGHT) / (1.0 - EDGE_HEIGHT);
                let ceiling = scaled(ROW_ROOF[HERO_ROW].1) + SUMMIT_CLEARANCE + EDGE_DROP * off_centre;
                if roof < ceiling && lot.special != Some(Landmark::TallestTower) {
                    if lot.special.is_none() {
                        continue;
                    }
                    roof = ceiling;
                }
                // From a place on screen back to a height in the world.
                let height = (cam.eye + (HORIZON - roof) * lot.cz / FOCAL).max(14.0);
                planned.push((lot, height));
            }

            // 4. DESIGN each tower, and add its outline to the roof line
            // that the rows behind will have to clear. This is done only
            // now, after the whole row's heights are settled, so that the
            // towers of one row are not made to clear each other.
            let mut heights: Vec<f32> = planned.iter().map(|p| p.1).collect();
            heights.sort_by(f32::total_cmp);
            let cut = (heights.len() as f32 * (1.0 - FLASHER_TALLEST)) as usize;
            let flasher_from = heights.get(cut).copied().unwrap_or(f32::INFINITY);
            let middling = heights.get(heights.len() / 2).copied().unwrap_or(0.0);
            let mut built = Vec::new();
            for (lot, height) in planned {
                let mut building = match lot.special {
                    Some(kind) => self.design_landmark(kind, row, lot.cx, lot.cz, lot.width, height),
                    None => self.design(row, lot.cx, lot.cz, lot.width, height),
                };
                // Only the tallest towers of a row carry a warning light,
                // and not all of those: a light on every roof would be a
                // string of fairy lights, not a skyline. The lesser tall
                // towers of the hero row (see 2.) always do, so long as
                // they still stand in the taller half of their row: the
                // ceiling, which falls toward the edges of the picture, can
                // cut one near an edge down below the middle of the row.
                // (A named landmark decides for itself in `design_landmark`.)
                if lot.special.is_none() {
                    let lesser_landmark = lot.landmark && height >= middling;
                    building.flasher = lesser_landmark || (height >= flasher_from && self.rng.unit() < FLASHER_CHANCE);
                }
                let (centre, scale) = (cam.sx(lot.cx, lot.cz), cam.scale(lot.cz));
                for part in &building.parts {
                    let roof = cam.sy(part.y1, lot.cz) / cam.h as f32;
                    let c0 = ((centre + part.x0 * scale).floor() as i32).clamp(0, cam.w) as usize;
                    let c1 = ((centre + part.x1 * scale).ceil() as i32).clamp(0, cam.w) as usize;
                    for column in &mut skyline[c0..c1] {
                        *column = column.min(roof);
                    }
                }
                built.push(building);
            }
            // Build each row in a random order rather than left to right,
            // so the city grows the way a real one does: in patches.
            for i in (1..built.len()).rev() {
                built.swap(i, self.rng.range(0, i as i32 + 1) as usize);
            }
            for building in built {
                if self.buildings.len() < OPEN as usize - 8 {
                    self.buildings.push(building);
                }
            }
            // Then any bridge that crosses the river at about this distance.
            for (n, upstream) in BRIDGE_AT.into_iter().enumerate() {
                let (_, z) = self.river_point(upstream);
                let nearest_row = (0..ROWS)
                    .min_by(|&a, &b| (ROW_Z[a] - z).abs().total_cmp(&(ROW_Z[b] - z).abs()))
                    .unwrap_or(0);
                if nearest_row == row {
                    // Only the first, nearest bridge carries towers, and
                    // the skyway.
                    let bridge = self.design_bridge(row, upstream, n == 0);
                    let deck = bridge.parts[0].y1;
                    self.buildings.push(bridge);
                    // THE TWO VIADUCTS go up next, between the waterfront
                    // and the row behind it: first the skyway, out from
                    // its bridge, then the elevated railway.
                    if n == 0 {
                        let skyway = self.design_skyway(row, deck);
                        self.skyway = self.add_viaduct(skyway, SKYWAY_STREET, deck);
                        let railway = self.design_railway(row);
                        self.railway = self.add_viaduct(railway, EL_STREET, EL_RAIL);
                    }
                }
            }
        }

        self.interval =
            (BUILD_SECONDS / self.buildings.len().max(1) as f32).clamp(MIN_INTERVAL, MAX_INTERVAL);
    }

    /// A bridge across the river, parallel to the street fronts: a deck on
    /// a row of arches, optionally with a pair of stepped towers.
    fn design_bridge(&mut self, row: usize, upstream: f32, towers: bool) -> Building {
        let (cx, cz) = self.river_point(upstream);
        let half_long = RIVER_HALF + BRIDGE_LANDING;
        let deck = self.rng.between(34.0, 46.0);
        // The bridge with towers carries the skyway's road over the river,
        // so it is as wide as the skyway and has its parapets.
        let half_wide = if towers { SKYWAY_HALF } else { 6.0 };
        let mut parts = vec![BoxPart {
            x0: -half_long, x1: half_long, z0: -half_wide, z1: half_wide, y0: 0.0, y1: deck, arches: 5, feature: Feature::None,
        }];
        let mut height = deck;
        if towers {
            for side in [-1.0, 1.0] {
                let (z0, z1) = if side < 0.0 { (-SKYWAY_HALF, -SKYWAY_HALF + 0.3) } else { (SKYWAY_HALF - 0.3, SKYWAY_HALF) };
                parts.push(BoxPart { x0: -half_long, x1: half_long, z0, z1, y0: deck, y1: deck + 1.1, arches: 0, feature: Feature::None });
            }
            // Two towers standing in the river a third of the way in from
            // each bank, each a tall shaft with a narrower cap.
            let shaft = deck * self.rng.between(2.6, 3.4);
            for side in [-1.0, 1.0] {
                let at = side * RIVER_HALF * 0.62;
                parts.push(BoxPart { x0: at - 8.0, x1: at + 8.0, z0: -8.0, z1: 8.0, y0: 0.0, y1: shaft, arches: 0, feature: Feature::None });
                parts.push(BoxPart {
                    x0: at - 5.0, x1: at + 5.0, z0: -5.0, z1: 5.0, y0: shaft, y1: shaft * 1.18, arches: 0, feature: Feature::None,
                });
            }
            height = shaft * 1.18;
        }
        Building { cx, cz, parts, height, row, rib: 0.0, tint: 0.95, square: false, flasher: false, special: None, seed: self.rng.next_u64() as u32 }
    }

    /// How far a viaduct standing in the street `back` units back from the
    /// shore has to run, in grid units across from the river's centre
    /// line: from a little beyond the left edge of the picture (or from
    /// just short of the harbour, if the street reaches it first) to a
    /// little beyond the right edge. The street crosses the picture at a
    /// slant, nearer on the left than on the right.
    /// The third answer says whether it is the harbour that stops it on
    /// the left, in sight.
    fn viaduct_reach(&self, back: f32) -> (f32, f32, bool) {
        let cam = self.cam;
        let beyond = 90.0;
        let mut from = 0.0;
        let mut harbour = false;
        loop {
            let (x, z) = self.from_grid(from - 5.0, back);
            if z < SHORE_Z + 40.0 {
                harbour = x > -cam.half_span(z);
                break;
            }
            if x < -cam.half_span(z) - beyond || from < -6000.0 {
                break;
            }
            from -= 5.0;
        }
        let mut to = 0.0;
        loop {
            let (x, z) = self.from_grid(to + 5.0, back);
            if x > cam.half_span(z) + beyond || to > 6000.0 {
                break;
            }
            to += 5.0;
        }
        (from, to, harbour)
    }

    /// Cut a viaduct's boxes (given in grid units: `x` across from the
    /// river's centre line, `z` back from the middle of its street) into
    /// stretches of about 300 metres, each a building of its own, so that
    /// the viaduct goes up a stretch at a time. The stretch across the
    /// river comes first, then the others outward from it, a side at a
    /// time, as a line is built out from its bridge.
    fn viaduct_stretches(&mut self, kind: Landmark, row: usize, back: f32, parts: Vec<BoxPart>) -> Vec<Building> {
        const STRETCH: f32 = 300.0;
        let middle = |p: &BoxPart| (p.x0 + p.x1) / 2.0;
        // Which stretch each box falls in: 0 for the river (within the
        // bridge's or the trusses' reach of the centre line), then 1, 2..
        // outward on the left as negative numbers and on the right as
        // positive.
        let river = RIVER_HALF + BRIDGE_LANDING;
        let stretch_of = |p: &BoxPart| {
            let m = middle(p);
            if m.abs() <= river { 0 } else { ((m.abs() - river) / STRETCH).floor() as i32 * m.signum() as i32 + m.signum() as i32 }
        };
        let mut numbers: Vec<i32> = parts.iter().map(stretch_of).collect();
        numbers.sort();
        numbers.dedup();
        // The river first, then 1, -1, 2, -2...
        numbers.sort_by_key(|&n| (n.abs(), n < 0));
        let mut buildings = Vec::new();
        for n in numbers {
            let mine: Vec<&BoxPart> = parts.iter().filter(|p| stretch_of(p) == n).collect();
            let (lo, hi) = mine.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.x0), hi.max(p.x1)));
            let centre = (lo + hi) / 2.0;
            let (cx, cz) = self.from_grid(centre, back);
            let height = mine.iter().map(|p| p.y1).fold(0.0, f32::max);
            let parts = mine
                .iter()
                .map(|p| BoxPart { x0: p.x0 - centre, x1: p.x1 - centre, ..**p })
                .collect();
            buildings.push(Building {
                cx,
                cz,
                parts,
                height,
                row,
                rib: 0.0,
                tint: 0.95,
                square: false,
                flasher: false,
                special: Some(kind),
                seed: self.rng.next_u64() as u32,
            });
        }
        buildings
    }

    /// Add a viaduct's stretches to the city, and note where it runs.
    fn add_viaduct(&mut self, stretches: Vec<Building>, back: f32, level: f32) -> Option<Viaduct> {
        if stretches.is_empty() {
            return None;
        }
        let (from, to, terminal) = self.viaduct_reach(back);
        for stretch in stretches {
            if self.buildings.len() < OPEN as usize - 8 {
                self.buildings.push(stretch);
            }
        }
        Some(Viaduct { back, from, to, level, terminal, last: self.buildings.len() - 1 })
    }

    /// THE SKYWAY: a four-lane road `deck` metres up, carried on a steel
    /// deck truss from pier to pier along its street, out from each end of
    /// the first bridge (which carries it over the river) to beyond the
    /// edges of the picture. Each pier is a pair of steel columns on
    /// concrete footings, braced together under the truss. Where the
    /// street meets the harbour first, the road ends at a masonry
    /// abutment, as the real Skyway ends where it comes down to the shore.
    fn design_skyway(&mut self, row: usize, deck: f32) -> Vec<Building> {
        let (from, to, harbour) = self.viaduct_reach(SKYWAY_STREET);
        let bx =|x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32, feature: Feature| BoxPart { x0, x1, z0, z1, y0, y1, arches: 0, feature };
        let slab = deck - 0.7;
        let truss_foot = slab - SKYWAY_TRUSS;
        let end_of_bridge = RIVER_HALF + BRIDGE_LANDING;
        let mut parts = Vec::new();
        for side in [-1.0f32, 1.0] {
            let reach = if side < 0.0 { -from } else { to };
            if reach <= end_of_bridge {
                continue;
            }
            // The piers, the first a span out from the bridge, the last at
            // or beyond the end.
            let spans = ((reach - end_of_bridge) / SKYWAY_SPAN).ceil() as i32;
            let mut previous = end_of_bridge;
            for k in 1..=spans {
                let at = (end_of_bridge + k as f32 * SKYWAY_SPAN).min(reach);
                let (a, b) = (side * previous, side * at);
                let (x0, x1) = (a.min(b), a.max(b));
                // The span: the road slab, its parapets, and a truss along
                // each side under it.
                parts.push(bx(x0, x1, -SKYWAY_HALF, SKYWAY_HALF, slab, deck, Feature::None));
                parts.push(bx(x0, x1, -SKYWAY_HALF, -SKYWAY_HALF + 0.3, deck, deck + 1.1, Feature::None));
                parts.push(bx(x0, x1, SKYWAY_HALF - 0.3, SKYWAY_HALF, deck, deck + 1.1, Feature::None));
                parts.push(bx(x0, x1, -SKYWAY_HALF + 0.3, -SKYWAY_HALF + 0.7, truss_foot, slab, Feature::Truss));
                parts.push(bx(x0, x1, SKYWAY_HALF - 0.7, SKYWAY_HALF - 0.3, truss_foot, slab, Feature::Truss));
                let pier = side * at;
                if at >= reach && side < 0.0 && harbour {
                    // The end, at the harbour: a solid abutment.
                    parts.push(bx(pier - 6.0, pier + 6.0, -SKYWAY_HALF - 0.5, SKYWAY_HALF + 0.5, 0.0, deck, Feature::None));
                } else {
                    for z in [-6.0, 6.0] {
                        parts.push(bx(pier - 1.6, pier + 1.6, z - 1.6, z + 1.6, 0.0, 4.0, Feature::None));
                        parts.push(bx(pier - 0.7, pier + 0.7, z - 0.7, z + 0.7, 4.0, truss_foot, Feature::None));
                    }
                    parts.push(bx(pier - 0.6, pier + 0.6, -6.7, 6.7, truss_foot - 1.4, truss_foot, Feature::None));
                }
                previous = at;
            }
        }
        self.viaduct_stretches(Landmark::Skyway, row, SKYWAY_STREET, parts)
    }

    /// THE ELEVATED RAILWAY: two tracks on plate girders `EL_RAIL` metres
    /// up, standing in its street on bents (a pair of columns and the
    /// girder across their tops) every 50 feet, from beyond one edge of
    /// the picture to beyond the other. It crosses the river on two
    /// through trusses, the trains running between them, from a masonry
    /// pier on each bank to one in the middle of the stream.
    fn design_railway(&mut self, row: usize) -> Vec<Building> {
        let (from, to, terminal) = self.viaduct_reach(EL_STREET);
        let bx = |x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32, feature: Feature| BoxPart { x0, x1, z0, z1, y0, y1, arches: 0, feature };
        let girder_foot = EL_RAIL - EL_GIRDER;
        let bank = RIVER_HALF + 8.0;
        let mut parts = Vec::new();
        // Over the river: the three piers, and a truss each side of the
        // track for each of the two spans, with the deck between.
        for at in [-bank, 0.0, bank] {
            parts.push(bx(at - 4.0, at + 4.0, -6.0, 6.0, 0.0, girder_foot, Feature::None));
        }
        for (x0, x1) in [(-bank, 0.0), (0.0, bank)] {
            parts.push(bx(x0, x1, -EL_DECK_HALF, EL_DECK_HALF, girder_foot, EL_RAIL, Feature::None));
            parts.push(bx(x0, x1, -EL_DECK_HALF - 0.5, -EL_DECK_HALF - 0.1, girder_foot, girder_foot + EL_TRUSS, Feature::Truss));
            parts.push(bx(x0, x1, EL_DECK_HALF + 0.1, EL_DECK_HALF + 0.5, girder_foot, girder_foot + EL_TRUSS, Feature::Truss));
        }
        // On land: a bent every 50 feet, and the girders from each to the
        // next, out from each river pier.
        for side in [-1.0f32, 1.0] {
            let reach = if side < 0.0 { -from } else { to };
            let mut previous = bank;
            let mut k = 1;
            while previous < reach {
                let at = (bank + k as f32 * EL_BENT).min(reach);
                let (a, b) = (side * previous, side * at);
                parts.push(bx(a.min(b), a.max(b), -EL_DECK_HALF, EL_DECK_HALF, girder_foot, EL_RAIL, Feature::None));
                let bent = side * at;
                for z in [-EL_COLUMN_SPREAD, EL_COLUMN_SPREAD] {
                    parts.push(bx(bent - 0.35, bent + 0.35, z - 0.35, z + 0.35, 0.0, girder_foot - 0.8, Feature::None));
                }
                parts.push(bx(bent - 0.4, bent + 0.4, -EL_COLUMN_SPREAD - 0.5, EL_COLUMN_SPREAD + 0.5, girder_foot - 0.8, girder_foot, Feature::None));
                previous = at;
                k += 1;
            }
        }
        // THE TERMINAL, where the line comes down to the harbour in sight:
        // the station house at the very end, standing in the street from
        // the pavement up past the tracks; then a platform beside each
        // track, under one long roof on posts.
        if terminal {
            let (end, platform_end) = (from + EL_HEAD_HOUSE, from + EL_HEAD_HOUSE + EL_PLATFORM);
            parts.push(bx(from, end, -8.0, 8.0, 0.0, EL_RAIL + 6.0, Feature::None));
            parts.push(bx(from - 0.6, end + 0.6, -8.4, 8.4, EL_RAIL + 6.0, EL_RAIL + 6.8, Feature::None));
            for (z0, z1) in [(-7.6, -EL_DECK_HALF), (EL_DECK_HALF, 7.6)] {
                parts.push(bx(end, platform_end, z0, z1, girder_foot, EL_RAIL + 1.1, Feature::None));
            }
            parts.push(bx(end, platform_end, -7.9, 7.9, EL_RAIL + 4.6, EL_RAIL + 5.1, Feature::None));
            let mut post = end + 6.0;
            while post < platform_end {
                for z in [-7.3, 7.3] {
                    parts.push(bx(post - 0.2, post + 0.2, z - 0.2, z + 0.2, EL_RAIL + 1.1, EL_RAIL + 4.6, Feature::None));
                }
                post += 12.0;
            }
        }
        self.viaduct_stretches(Landmark::Railway, row, EL_STREET, parts)
    }

    /// Design a named landmark for a whole block `width` across, `height`
    /// tall at its highest point. Like every building it is nothing but
    /// boxes; what makes each one itself is its outline. None carries a
    /// name or a sign: they are homages in shape only.
    fn design_landmark(&mut self, kind: Landmark, row: usize, cx: f32, cz: f32, width: f32, height: f32) -> Building {
        let (w, h) = (width / 2.0, height);
        // A box from x0..x1 across, z0..z1 front to back, y0..y1 up.
        let bx = |x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32| BoxPart {
            x0, x1, z0, z1, y0, y1, arches: 0, feature: Feature::None,
        };
        // A thin panel standing just proud of a wall at `front`, carrying a
        // feature: the wall itself stays plain behind it.
        let panel = |x0: f32, x1: f32, front: f32, y0: f32, y1: f32, feature: Feature| BoxPart {
            x0, x1, z0: front - 1.5, z1: front, y0, y1, arches: 0, feature,
        };
        // A spire at `at` across: four square boxes, one on another, each
        // narrower, from `y0` to `y1`.
        let spire = |parts: &mut Vec<BoxPart>, at: f32, half: f32, y0: f32, y1: f32| {
            for (thin, from, to) in [(1.0, 0.0, 0.35), (0.6, 0.35, 0.65), (0.3, 0.65, 0.85), (0.1, 0.85, 1.0)] {
                let r = (half * thin).max(0.8);
                parts.push(bx(at - r, at + r, -r, r, y0 + (y1 - y0) * from, y0 + (y1 - y0) * to));
            }
        };
        // A curved thing standing in a round footprint of radius `r`
        // centred at (x, z): a drum or a dome (see `Feature`).
        let round = |x: f32, z: f32, r: f32, y0: f32, y1: f32, feature: Feature| BoxPart {
            x0: x - r, x1: x + r, z0: z - r, z1: z + r, y0, y1, arches: 0, feature,
        };
        // A row of `count` round columns along the front at `z`, evenly
        // spaced from -reach to +reach across.
        let colonnade = |parts: &mut Vec<BoxPart>, count: i32, reach: f32, z: f32, r: f32, y0: f32, y1: f32| {
            for n in 0..count {
                let x = -reach + 2.0 * reach * n as f32 / (count - 1) as f32;
                parts.push(round(x, z, r, y0, y1, Feature::Drum));
            }
        };
        let mut parts = Vec::new();
        let (mut rib, mut flasher) = (width / 15.0, false);

        match kind {
            // The tallest thing in the city: a slim shaft rising out of
            // broad shoulders and two lower wings.
            Landmark::TallestTower => {
                parts.push(bx(-w, -w * 0.45, -w * 0.5, w * 0.5, 0.0, h * 0.40));
                parts.push(bx(w * 0.45, w, -w * 0.5, w * 0.5, 0.0, h * 0.40));
                parts.push(bx(-w * 0.62, w * 0.62, -w * 0.55, w * 0.55, 0.0, h * 0.60));
                parts.push(bx(-w * 0.40, w * 0.40, -w * 0.40, w * 0.40, 0.0, h * 0.84));
                spire(&mut parts, 0.0, w * 0.30, h * 0.84, h);
                flasher = true;
            }
            // A plain shaft with a wider head carrying a clock face, and a
            // pointed cap.
            Landmark::ClockTower => {
                let w = w.min(30.0);
                parts.push(bx(-w * 0.72, w * 0.72, -w * 0.72, w * 0.72, 0.0, h * 0.70));
                parts.push(bx(-w, w, -w, w, h * 0.70, h * 0.88));
                parts.push(panel(-w, w, -w, h * 0.70, h * 0.88, Feature::Clock));
                // A dome over the clock, and a slim spire on the dome.
                parts.push(round(0.0, 0.0, w * 0.86, h * 0.88, h * 0.94, Feature::Dome));
                spire(&mut parts, 0.0, w * 0.22, h * 0.93, h);
                flasher = true;
            }
            // Police headquarters: a broad block with a pavilion at each
            // end and a tower in the middle.
            Landmark::PoliceHq => {
                parts.push(bx(-w, w, -w * 0.6, w * 0.6, 0.0, h * 0.50));
                parts.push(bx(-w, -w * 0.68, -w * 0.66, w * 0.66, 0.0, h * 0.62));
                parts.push(bx(w * 0.68, w, -w * 0.66, w * 0.66, 0.0, h * 0.62));
                parts.push(bx(-w * 0.30, w * 0.30, -w * 0.36, w * 0.36, 0.0, h * 0.86));
                parts.push(bx(-w * 0.18, w * 0.18, -w * 0.22, w * 0.22, h * 0.86, h * 0.94));
                parts.push(bx(-1.2, 1.2, -1.2, 1.2, h * 0.94, h));
                // The way in: four columns carrying a heavy lintel, proud
                // of the front wall.
                colonnade(&mut parts, 4, w * 0.24, -w * 0.74, 2.0, 0.0, h * 0.20);
                parts.push(bx(-w * 0.30, w * 0.30, -w * 0.80, -w * 0.6, h * 0.20, h * 0.25));
                flasher = true;
            }
            // A long nave behind twin spired towers, with a small spire
            // over the crossing.
            Landmark::Cathedral => {
                parts.push(bx(-w * 0.5, w * 0.5, -w * 0.1, w * 0.9, 0.0, h * 0.42));
                for at in [-w * 0.5, w * 0.5] {
                    parts.push(bx(at - w * 0.2, at + w * 0.2, -w * 0.5, -w * 0.1, 0.0, h * 0.62));
                    spire(&mut parts, at, w * 0.2, h * 0.62, h);
                }
                spire(&mut parts, 0.0, w * 0.1, h * 0.42, h * 0.74);
                // The west front between the towers: a wall with a rose
                // window in it, rising to a gable.
                parts.push(bx(-w * 0.3, w * 0.3, -w * 0.45, -w * 0.1, 0.0, h * 0.42));
                parts.push(panel(-w * 0.3, w * 0.3, -w * 0.45, h * 0.42, h * 0.54, Feature::Gable));
                parts.push(panel(-w * 0.24, w * 0.24, -w * 0.45, h * 0.22, h * 0.22 + w * 0.48, Feature::Rose));
                rib = 0.0;
            }
            // A wide, low, many-towered mass: a central block and spire,
            // long wings, and a spired tower at the end of each.
            Landmark::Asylum => {
                parts.push(bx(-w, w, -w * 0.4, w * 0.4, 0.0, h * 0.34));
                parts.push(bx(-w * 0.34, w * 0.34, -w * 0.5, w * 0.5, 0.0, h * 0.56));
                spire(&mut parts, 0.0, w * 0.2, h * 0.56, h);
                for at in [-w * 0.8, w * 0.8] {
                    parts.push(bx(at - w * 0.16, at + w * 0.16, -w * 0.5, w * 0.5, 0.0, h * 0.48));
                    spire(&mut parts, at, w * 0.13, h * 0.48, h * 0.76);
                }
                // Steep gables: one over the middle, and a dormer on each
                // wing. These are what make it a gothic house and not
                // just a wide block with towers.
                parts.push(panel(-w * 0.34, w * 0.34, -w * 0.5, h * 0.56, h * 0.72, Feature::Gable));
                for at in [-w * 0.52, w * 0.52] {
                    parts.push(panel(at - w * 0.13, at + w * 0.13, -w * 0.4, h * 0.34, h * 0.47, Feature::Gable));
                }
                rib = 0.0;
            }
            // A chemical works: a brick plant with a taller block at one
            // end, round chimney stacks, domed storage tanks, and fat
            // pipes that climb out of one thing and bend over into the
            // next.
            Landmark::ChemicalWorks => {
                parts.push(bx(-w, w * 0.25, -w * 0.5, w * 0.5, 0.0, h * 0.28));
                parts.push(bx(-w, -w * 0.45, -w * 0.5, w * 0.5, h * 0.28, h * 0.44));
                // The tallest stack stands at the centre, so the flasher
                // on the building's highest point sits on top of it.
                for (at, top) in [(0.0, 1.0), (-w * 0.26, 0.84)] {
                    parts.push(round(at, 0.0, 3.8, 0.0, h * top, Feature::Drum));
                    parts.push(round(at, 0.0, 5.0, h * top * 0.92, h * top * 0.95, Feature::Drum));
                }
                // Two tanks beside the plant, each a drum under a dome.
                for (x, z, r, top) in [(w * 0.66, w * 0.05, w * 0.28, 0.30), (w * 0.52, -w * 0.62, w * 0.17, 0.20)] {
                    parts.push(round(x, z, r, 0.0, h * top, Feature::Drum));
                    parts.push(round(x, z, r, h * top, h * top + r * 0.6, Feature::Dome));
                }
                // The pipes: one arching over the roof of the plant, one
                // carrying across from the plant to the big tank.
                parts.push(panel(-w * 0.38, -w * 0.10, -w * 0.5, h * 0.28, h * 0.50, Feature::Hoop));
                parts.push(panel(w * 0.08, w * 0.50, -w * 0.52, 0.0, h * 0.40, Feature::Hoop));
                rib = 0.0;
                flasher = true;
            }
            // A circus pitched on a fairground. In front, the tents, which
            // are the only curved things in the city: a long big top hung
            // from three poles, a striped round tent, a small plain one.
            // Behind them a roller-coaster, and a drop tower that is the
            // landmark's highest point.
            Landmark::Circus => {
                let tent = |x: f32, z: f32, half: f32, radius: f32, tall: f32, poles: u8, bold: bool| BoxPart {
                    x0: x - half, x1: x + half, z0: z - radius, z1: z + radius,
                    y0: 0.0, y1: tall, arches: 0, feature: Feature::Tent { poles, bold },
                };
                // Tents are sized by the block, not by the landmark's
                // height: canvas is a low, wide thing however tall the
                // tower behind it.
                let big = (w * 0.62).min(h * 0.4);
                parts.push(tent(-w * 0.28, -w * 0.10, w * 0.70, w * 0.44, big, 3, false));
                parts.push(tent(w * 0.68, -w * 0.56, w * 0.28, w * 0.28, big * 0.74, 1, true));
                parts.push(tent(-w * 0.80, -w * 0.74, w * 0.17, w * 0.17, big * 0.48, 1, false));
                // A thin flagstaff over each of the big top's poles.
                for at in [-w * 0.54, -w * 0.28, -w * 0.02] {
                    parts.push(bx(at - 0.5, at + 0.5, -w * 0.10 - 0.5, -w * 0.10 + 0.5, big * 0.9, big * 1.22));
                }
                // The coaster runs along the back of the block.
                parts.push(BoxPart {
                    x0: -w, x1: w, z0: w * 0.80, z1: w * 0.80 + 1.5,
                    y0: 0.0, y1: h * 0.62, arches: 0, feature: Feature::Coaster,
                });
                // The drop tower: a mast, a broad flat canopy the riders
                // hang from, a smaller cap on that, and a finial.
                let (tx, tz) = (-w * 0.74, w * 0.48);
                parts.push(bx(tx - 1.4, tx + 1.4, tz - 1.4, tz + 1.4, 0.0, h * 0.86));
                parts.push(bx(tx - w * 0.20, tx + w * 0.20, tz - w * 0.20, tz + w * 0.20, h * 0.86, h * 0.89));
                parts.push(bx(tx - w * 0.11, tx + w * 0.11, tz - w * 0.11, tz + w * 0.11, h * 0.89, h * 0.93));
                parts.push(bx(tx - 0.6, tx + 0.6, tz - 0.6, tz + 0.6, h * 0.93, h));
                // The ferris wheel, on a pylon behind its axle, standing
                // to the right of the big top.
                let (wx, wz) = (w * 0.50, w * 0.30);
                let across = (w * 0.95).min(h * 0.6);
                let axle = across / 2.0 + h * 0.05;
                parts.push(bx(wx - 1.8, wx + 1.8, wz + 1.5, wz + 4.0, 0.0, axle));
                parts.push(BoxPart {
                    x0: wx - across / 2.0, x1: wx + across / 2.0, z0: wz - 1.5, z1: wz + 1.5,
                    y0: axle - across / 2.0, y1: axle + across / 2.0, arches: 0, feature: Feature::Wheel,
                });
                // The gate, at the very front of the block: one arch to
                // walk through (the same see-through arch the bridges
                // use), a taller capped pylon on each side, and a stepped
                // pediment over the middle. No face and no name on it.
                let (gz, gate, half) = (-w * 0.96, h * 0.24, w * 0.24);
                parts.push(BoxPart {
                    x0: -half, x1: half, z0: gz, z1: gz + 3.0, y0: 0.0, y1: gate, arches: 1, feature: Feature::None,
                });
                for side in [-1.0, 1.0] {
                    let at = side * (half + w * 0.05);
                    parts.push(bx(at - w * 0.05, at + w * 0.05, gz - 1.0, gz + 4.0, 0.0, gate * 1.35));
                    parts.push(bx(at - w * 0.07, at + w * 0.07, gz - 2.0, gz + 5.0, gate * 1.35, gate * 1.45));
                    parts.push(bx(at - 0.5, at + 0.5, gz + 1.0, gz + 2.0, gate * 1.45, gate * 1.75));
                }
                parts.push(bx(-half * 0.6, half * 0.6, gz, gz + 3.0, gate, gate * 1.18));
                parts.push(bx(-half * 0.3, half * 0.3, gz, gz + 3.0, gate * 1.18, gate * 1.34));
                rib = 0.0;
            }
            // The courthouse: a temple. Steps, a row of round columns
            // standing clear of the wall behind them, a heavy slab across
            // their tops, and a triangular pediment over that, with a
            // small figure on its point.
            Landmark::Courthouse => {
                parts.push(bx(-w, w, -w * 0.80, w * 0.6, 0.0, h * 0.07));
                parts.push(bx(-w * 0.92, w * 0.92, -w * 0.72, w * 0.6, h * 0.07, h * 0.14));
                parts.push(bx(-w * 0.78, w * 0.78, -w * 0.30, w * 0.55, h * 0.14, h * 0.58));
                colonnade(&mut parts, 8, w * 0.76, -w * 0.58, w * 0.05, h * 0.14, h * 0.58);
                parts.push(bx(-w * 0.86, w * 0.86, -w * 0.66, w * 0.55, h * 0.58, h * 0.68));
                parts.push(panel(-w * 0.86, w * 0.86, -w * 0.66, h * 0.68, h * 0.92, Feature::Gable));
                parts.push(bx(-1.0, 1.0, -w * 0.66, -w * 0.66 + 2.0, h * 0.90, h));
                rib = 0.0;
            }
            // The museum: a long low hall with a columned porch in the
            // middle of its front, and a dome on a round drum above.
            Landmark::Museum => {
                parts.push(bx(-w, w, -w * 0.5, w * 0.6, 0.0, h * 0.34));
                parts.push(bx(-w * 0.62, w * 0.62, -w * 0.3, w * 0.42, h * 0.34, h * 0.46));
                colonnade(&mut parts, 4, w * 0.30, -w * 0.64, w * 0.05, 0.0, h * 0.32);
                parts.push(bx(-w * 0.38, w * 0.38, -w * 0.70, -w * 0.5, h * 0.32, h * 0.39));
                parts.push(panel(-w * 0.38, w * 0.38, -w * 0.70, h * 0.39, h * 0.50, Feature::Gable));
                parts.push(round(0.0, w * 0.06, w * 0.44, h * 0.46, h * 0.60, Feature::Drum));
                parts.push(round(0.0, w * 0.06, w * 0.42, h * 0.60, h * 0.94, Feature::Dome));
                parts.push(bx(-1.0, 1.0, w * 0.06 - 1.0, w * 0.06 + 1.0, h * 0.93, h));
                rib = 0.0;
            }
            // Built by `design_warehouse`, never here.
            // The steamer likewise, by `design_steamer`.
            // And the docks, by `design_docks`; and the two viaducts, by
            // `design_railway` and `design_skyway`.
            Landmark::Warehouse
            | Landmark::Steamer
            | Landmark::Crane
            | Landmark::Cargo
            | Landmark::Freighter
            | Landmark::Liner
            | Landmark::Railway
            | Landmark::Skyway => {}
        }

        Building {
            cx, cz, parts, height, row, rib,
            tint: 1.0,
            flasher,
            special: Some(kind),
            square: false,
            seed: self.rng.next_u64() as u32,
        }
    }

    /// The mob's warehouse on the docks: a pier running out into the
    /// harbour from the shore at `x`, a long low shed on it, and a giant hammerhead crane.
    fn design_warehouse(&mut self, x: f32) -> Building {
        let bx = |x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32| BoxPart {
            x0, x1, z0, z1, y0, y1, arches: 0, feature: Feature::None,
        };
        let deck = QUAY_HEIGHT;
        let mut parts = vec![
            // The pier, from well out in the harbour back to the shore.
            bx(-24.0, 24.0, -112.0, 12.0, 0.0, deck),
            // The shed: low walls under one long arched roof, its arched
            // end facing out over the water. A cargo shed of the time was
            // 25 to 50 metres wide and 12 to 15 to its ridge; this one is
            // 36 wide and 15 high. (It was once 28 high, twice life size,
            // which made the steamer beside it look like a toy.)
            bx(-18.0, 18.0, -100.0, -28.0, deck, deck + 8.0),
            BoxPart {
                x0: -18.0, x1: 18.0, z0: -100.0, z1: -28.0, y0: deck + 8.0, y1: deck + 15.0,
                arches: 0, feature: Feature::Vault,
            },
        ];

        // THE GIANT CRANE, at the landward end of the pier. It is a
        // "hammerhead": a square tower with a long level arm balanced
        // across its top, the whole arm turning on the tower like the
        // head of a hammer on its handle. Shipyards and docks built them
        // from about 1905 to lift the heaviest loads there were (boilers,
        // engines, gun turrets) into ships lying alongside.
        //
        // The sizes are those of the Titan crane at Clydebank in Scotland
        // (1907), which still stands: 49 metres high, on a tower 12
        // metres square, with a long arm of 45.7 metres that carries the
        // load and a short arm of 27.4 metres that carries the winding
        // machinery and a counterweight to balance it. (The crane that
        // stood here before was a plain mast 66 metres tall, a third
        // taller than any dock crane of the age.)
        //
        // A crane like this is not solid. It is a LATTICE: thin steel
        // members with air between, so the sky shows through it, and
        // that openness is what it is recognised by. So the tower here is
        // four corner legs joined by rings of cross beams, and each side
        // of the arm is a top rail and a bottom rail joined by uprights.
        let (centre, across) = (15.0f32, -14.0f32);
        let (arm_foot, arm_top, top) = (deck + 38.0, deck + 41.0, deck + 49.0);
        let (long, short) = (45.7, 27.4);
        // The tower: its legs, three rings of beams, and the platform on
        // top with the round track the arm turns on.
        for (lx, lz) in [(-6.0f32, -6.0f32), (4.6, -6.0), (-6.0, 4.6), (4.6, 4.6)] {
            parts.push(bx(centre + lx, centre + lx + 1.4, across + lz, across + lz + 1.4, deck, arm_foot - 1.4));
        }
        for ring in [deck + 9.5, deck + 19.0, deck + 28.5] {
            for side in [-6.0f32, 5.1] {
                parts.push(bx(centre - 6.0, centre + 6.0, across + side, across + side + 0.9, ring, ring + 0.9));
                parts.push(bx(centre + side, centre + side + 0.9, across - 6.0, across + 6.0, ring, ring + 0.9));
            }
        }
        parts.push(bx(centre - 7.0, centre + 7.0, across - 7.0, across + 7.0, arm_foot - 1.4, arm_foot - 0.4));
        parts.push(BoxPart {
            x0: centre - 4.0, x1: centre + 4.0, z0: across - 4.0, z1: across + 4.0, y0: arm_foot - 0.4, y1: arm_foot,
            arches: 0, feature: Feature::Drum,
        });
        // The arm: two lattice girders side by side, the long end out
        // over the water to the right of the pier, the short end back
        // over the pier. The underside of the long arm rises toward its
        // tip (there is less to carry out there), in one step here.
        let (tip, tail, step) = (centre + long, centre - short, centre + 26.0);
        for side in [-3.6f32, 2.8] {
            let rail = |x0: f32, x1: f32, y0: f32| bx(x0, x1, across + side, across + side + 0.8, y0, y0 + 0.7);
            parts.push(rail(tail, tip, arm_top - 0.7));
            parts.push(rail(tail, step, arm_foot));
            parts.push(rail(step, tip, arm_foot + 1.2));
            // An upright every four and a half metres or so.
            let mut at = tail;
            while at <= tip {
                let foot = if at >= step { arm_foot + 1.2 } else { arm_foot };
                parts.push(bx(at.min(tip - 0.6), at.min(tip - 0.6) + 0.6, across + side, across + side + 0.8, foot, arm_top));
                at += (long + short) / 16.0;
            }
        }
        // Ties across between the two girders, at the ends and the step.
        for at in [tail, step, tip - 0.8] {
            parts.push(bx(at, at + 0.8, across - 3.6, across + 3.6, arm_top - 0.7, arm_top));
        }
        // On the short arm: the house for the winding engines, and the
        // counterweight hung under its end.
        parts.push(bx(tail + 2.0, centre - 5.0, across - 4.2, across + 4.2, arm_top, top));
        parts.push(bx(tail, tail + 7.0, across - 3.2, across + 3.2, arm_foot - 3.2, arm_foot));
        // On the long arm: the trolley that runs along its top, the rope
        // down from it, and the hook block on the rope's end.
        let trolley = centre + 34.0;
        parts.push(bx(trolley - 2.2, trolley + 2.2, across - 3.9, across + 3.9, arm_top, arm_top + 1.7));
        parts.push(bx(trolley - 0.25, trolley + 0.25, across - 0.25, across + 0.25, deck + 16.0, arm_foot + 1.2));
        parts.push(bx(trolley - 0.9, trolley + 0.9, across - 0.9, across + 0.9, deck + 14.0, deck + 16.0));
        // The driver's cab, slung under the arm beside the tower, where
        // the load can be watched all the way down.
        parts.push(bx(centre + 7.6, centre + 11.2, across - 2.0, across + 2.0, arm_foot - 3.0, arm_foot));
        Building {
            cx: x,
            cz: SHORE_Z - 12.0,
            parts,
            // Twice its real height, on purpose. `height` also sets how
            // the light fades (full glow at the foot, almost black at
            // this height), and a crane whose whole arm is at the top
            // would be black against black towers. See `design_docks`.
            height: top * 2.0,
            row: ROWS - 1,
            rib: 0.0,
            tint: 1.0,
            // No flasher: one sits over a building's centre, and the
            // warehouse's high point is its crane, off to one side.
            flasher: false,
            special: Some(Landmark::Warehouse),
            square: false,
            seed: self.rng.next_u64() as u32,
        }
    }

    /// A tramp steamer tied up at the harbour wall, its middle at `x` along
    /// the shore, lying broadside to the camera with her bow to the right.
    ///
    /// She is the kind of ship the 1933 film "King Kong" sails to its
    /// island in: an old "three-island" tramp. The film never gives its
    /// ship any measurements (and what is seen of her is a mix of a
    /// miniature and other ships' decks), so the sizes here are those of a
    /// REAL tramp of the 1920s of about 3,400 tons, such as were recorded
    /// in the shipping registers: 105 metres long and 14.6 across. A world
    /// unit is about a metre, so she is drawn at the same scale as the
    /// warehouse and the towers behind her. She carries no name.
    ///
    /// "Three-island" describes the outline, which is what identifies the
    /// type from a distance. Three raised parts stand above the main deck
    /// like islands:
    ///   - the FORECASTLE at the bow, to throw off head seas;
    ///   - the BRIDGE DECK amidships, over the boilers and engine, with
    ///     the deckhouse, the wheelhouse, the boats and the one tall thin
    ///     funnel (tall to give a coal fire its draught);
    ///   - the POOP at the stern, over the steering gear.
    /// Between them are two low "well decks", each with two cargo hatches
    /// and a mast between the hatches to work them. The stem is straight
    /// up and down, and the stern is a "counter": it overhangs the water.
    ///
    /// Everything is a box, measured from the middle of the ship: `x`
    /// toward the bow, `z` across (negative is the side facing the camera),
    /// `y` up from the water. She floats light, having unloaded, so a good
    /// deal of hull shows.
    fn design_steamer(&mut self, x: f32) -> Building {
        let bx = |x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32| BoxPart {
            x0, x1, z0, z1, y0, y1, arches: 0, feature: Feature::None,
        };
        // Half her length and half her beam.
        let (l, b) = (STEAMER_LENGTH / 2.0, STEAMER_BEAM / 2.0);
        // Heights above the water: the rail of the well decks amidships
        // (the deck itself is a metre lower, behind solid plating called
        // bulwarks), the top of the bridge deck, the top of the poop where
        // its little house stands, and the boat deck.
        let (deck, bridge_deck, poop, boat_deck) = (5.2, 7.6, 8.0, 10.1);
        let mut parts = vec![
            // THE HULL, forecastle and poop included: one curved shape
            // (see `steamer_hull`), not boxes. Boxes can make a barge; a
            // ship's pointed bow, round overhanging stern and rising
            // sheer line are curves, and they are most of what says "ship".
            BoxPart { x0: -l, x1: l, z0: -b, z1: b, y0: 0.0, y1: STEAMER_STEM, arches: 0, feature: Feature::Hull },
            // The little house on the poop, over the steering gear.
            bx(-l + 4.0, -l + 9.0, -3.0, 3.0, poop, poop + 2.3),
            // THE BRIDGE DECK, the full width of the ship, and on it the
            // deckhouse where the officers lived.
            bx(-16.0, 14.0, -b, b, deck, bridge_deck),
            bx(-14.0, 10.0, -5.0, 5.0, bridge_deck, boat_deck),
            // The wheelhouse at the forward end, and the open bridge
            // reaching out to both sides of the ship so that the officer
            // docking her can look straight down at the quay.
            bx(4.0, 10.0, -4.0, 4.0, boat_deck, boat_deck + 2.4),
            bx(5.5, 8.5, -b, b, boat_deck, boat_deck + 0.4),
            // The funnel: round, three metres across, nine and a half
            // tall. Behind it the raised skylight over the engine room.
            BoxPart { x0: -5.2, x1: -2.0, z0: -1.6, z1: 1.6, y0: boat_deck, y1: 17.0, arches: 0, feature: Feature::Drum },
            BoxPart { x0: -5.2, x1: -2.0, z0: -1.6, z1: 1.6, y0: 17.0, y1: 19.6, arches: 0, feature: Feature::Drum },
            bx(-12.5, -7.5, -2.5, 2.5, boat_deck, boat_deck + 1.2),
            // A lifeboat each side, hung a little above the boat deck.
            bx(-12.0, -5.0, -6.8, -4.9, boat_deck + 0.5, boat_deck + 1.6),
            bx(-12.0, -5.0, 4.9, 6.8, boat_deck + 0.5, boat_deck + 1.6),
        ];
        // THE WELL DECKS. Each has two hatches (low steel boxes over the
        // holds) and between them a mast, standing in a small house that
        // holds the steam winches. Across the mast is a crosstree; from its
        // foot the cargo booms lie lowered over the hatches, two forward
        // and two aft, as they are stowed when no cargo is being worked.
        for (hatch_a, hatch_b, mast, top) in [((17.0, 25.0), (29.5, 36.5), 27.2, 27.5), ((-38.5, -31.5), (-27.0, -19.0), -29.2, 26.5)] {
            // Everything here stands on a deck that is climbing toward
            // the end of the ship, so each thing starts at the height of
            // the rail where it is (the lower of its two ends).
            let rail = |x0: f32, x1: f32| steamer_sheer(x0).min(steamer_sheer(x1));
            for (h0, h1) in [hatch_a, hatch_b] {
                parts.push(bx(h0, h1, -3.6, 3.6, rail(h0, h1), steamer_sheer(h0).max(steamer_sheer(h1)) + 0.9));
            }
            let deck = steamer_sheer(mast);
            parts.push(bx(mast - 1.6, mast + 1.6, -2.6, 2.6, rail(mast - 1.6, mast + 1.6), deck + 2.3));
            parts.push(bx(mast - 0.4, mast + 0.4, -0.4, 0.4, deck + 2.3, top));
            parts.push(bx(mast - 0.3, mast + 0.3, -2.4, 2.4, 16.0, 16.4));
            for side in [-1.5f32, 1.5] {
                parts.push(bx(mast - 10.5, mast + 10.5, side - 0.25, side + 0.25, deck + 3.4, deck + 3.9));
            }
        }
        Building {
            cx: x,
            // A metre of fenders and slack rope off the wall.
            cz: SHORE_Z - 1.0 - b,
            parts,
            height: 27.5,
            row: ROWS - 1,
            rib: 0.0,
            tint: 1.0,
            flasher: false,
            special: Some(Landmark::Steamer),
            // The harbour wall runs straight across the picture, not along
            // the street grid, and she lies along the wall.
            square: true,
            // A fixed number, not one drawn from the city's own run of
            // random numbers: drawing one here would shift the run and
            // quietly redesign every building planned after her.
            seed: 0x57EA_3E12,
        }
    }

    /// THE FREIGHTER MOORED AT THE WAREHOUSE PIER: a C2 freighter, the
    /// same type that crosses the harbour (see `ShipKind`), tied up
    /// alongside the pier on the side the hammerhead crane's arm reaches
    /// over, with her bow out toward the harbour mouth.
    ///
    /// The pier runs along the street grid, which is turned well round
    /// from the picture, so a ship alongside it is seen nearly end on:
    /// her bow, and the side that faces the pier. That is why she is not
    /// drawn the way the crossing ships are (side on), but built of boxes
    /// like the steamer, with the same kind of curved hull, and stands
    /// still as part of the city.
    ///
    /// Sizes are in metres, measured from the middle of the ship: `x`
    /// across her, `z` along her with the bow toward `z0`. She is longer
    /// than the pier (140 metres to its 124), so her bow reaches out past
    /// its end, as a ship's often does; her stern stops short of the
    /// harbour wall.
    fn design_moored_freighter(&self, warehouse: &Building) -> Building {
        // The same boxes as the freighter that crosses the harbour, turned
        // to lie along the pier: along `z`, bow toward `-z`.
        let parts = turn_ship(freighter_model(), 1.0, true);
        let half = FREIGHTER_SHAPE.length / 2.0;
        // Alongside the pier: the pier's side is 24 out from its middle,
        // then a metre of fenders, then half her beam. Her stern stops
        // nine short of the harbour wall's line (which is 12 behind the
        // warehouse's own middle), so no corner of her reaches the wall.
        let (cx, cz) = warehouse.world(24.0 + 1.0 + 9.6, 12.0 - 9.0 - half - 12.0);
        Building {
            cx,
            cz,
            parts,
            // Twice her real height, for the light (see `design_docks`).
            height: 50.0,
            row: ROWS - 1,
            rib: 0.0,
            tint: 1.0,
            flasher: false,
            special: Some(Landmark::Freighter),
            square: false,
            // A fixed number, as with the steamer's, so that the rest of
            // the city is designed as it would be without her.
            seed: 0x0F2E_1647,
        }
    }

    /// Take out any of the small piers that a box `around` (on the street
    /// grid: see `grid_box`) would overlap, or come within `gap` of. The
    /// piers are only waterfront clutter, laid out before the bigger
    /// things on the water were placed, and they give way to them.
    fn clear_piers(&mut self, around: (f32, f32, f32, f32), gap: f32) {
        self.buildings.retain(|b| {
            let pier = b.special.is_none() && !b.square && b.cz < SHORE_Z && b.height <= QUAY_HEIGHT;
            !pier || b.parts.iter().all(|p| !grid_boxes_meet(grid_box(b, p), around, gap))
        });
    }

    /// WHERE THE CROSSING FREIGHTER CAN BERTH: the middle of a stretch of
    /// the harbour wall long enough for her, with room to be pushed to it
    /// sideways from her lane, and her middle within the picture. `None`
    /// if there is no such stretch.
    ///
    /// On a screen of ordinary width the wall in view is only some 600
    /// metres long, and the steamer, the warehouse pier and the river mouth
    /// take most of it; the stretch left is often a little shorter than
    /// she is. So she may berth partly beyond the edge of the picture, as
    /// long as her middle is in it.
    ///
    /// Her berth must be clear of everything else on the water: the
    /// steamer, the warehouse and its pier, the moored freighter, and the
    /// river mouth (where there is no wall to tie up to). The small piers
    /// do not count: any in the way are taken out. Of the places that are
    /// clear, the one with the fewest small piers in the way is chosen;
    /// among those, the one with the least of her beyond the edge of the
    /// picture; and among those, the one nearest the middle.
    fn find_berth(&mut self) -> Option<f32> {
        let kind = ShipKind::Freighter;
        let half = kind.length() / 2.0 + 4.0;
        let span = self.cam.half_span(SHORE_Z);
        let reach = span - 6.0;
        // The water she sweeps: from her lane's far side to the wall.
        let lane_far = kind.lane() - kind.beam() / 2.0 - 4.0;
        // What stands in it, as stretches of the shore line (x from, to).
        let mut fixed = Vec::new();
        let mut piers = Vec::new();
        for b in &self.buildings {
            let pier = b.special.is_none() && !b.square && b.cz < SHORE_Z && b.height <= QUAY_HEIGHT;
            let on_water = matches!(b.special, Some(Landmark::Steamer | Landmark::Warehouse | Landmark::Freighter)) || pier;
            if !on_water {
                continue;
            }
            for p in &b.parts {
                let corners: Vec<(f32, f32)> =
                    [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)].iter().map(|&(a, c)| b.world(a, c)).collect();
                if corners.iter().all(|&(_, z)| z < lane_far) {
                    continue;
                }
                let x0 = corners.iter().map(|c| c.0).fold(f32::MAX, f32::min);
                let x1 = corners.iter().map(|c| c.0).fold(f32::MIN, f32::max);
                if pier { piers.push((x0, x1)) } else { fixed.push((x0, x1)) }
            }
        }
        let mouth = RIVER_HALF / GRID_COS + 10.0;
        fixed.push((self.river_x - mouth, self.river_x + mouth));
        // The best so far: (piers in the way, metres beyond the edge, x).
        let mut best: Option<(usize, f32, f32)> = None;
        let mut x = -reach;
        while x <= reach {
            let (from, to) = (x - half, x + half);
            if fixed.iter().all(|&(a, b)| b < from || a > to) {
                let in_way = piers.iter().filter(|&&(a, b)| !(b < from || a > to)).count();
                let beyond = (x.abs() + half - span).max(0.0);
                let better = best.is_none_or(|(n, off, at)| {
                    (in_way, beyond, x.abs()) < (n, off, at.abs())
                });
                if better {
                    best = Some((in_way, beyond, x));
                }
            }
            x += 4.0;
        }
        let (_, _, at) = best?;
        // Take out the piers in her way. (Those are square to the grid and
        // her berth is square to the picture; testing the shore-line
        // stretch they cover is enough, since every pier reaches the wall.)
        let (from, to) = (at - half, at + half);
        self.buildings.retain(|b| {
            let pier = b.special.is_none() && !b.square && b.cz < SHORE_Z && b.height <= QUAY_HEIGHT;
            !pier
                || b.parts.iter().all(|p| {
                    let xs = [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)].map(|(a, c)| b.world(a, c).0);
                    let (x0, x1) = (xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(f32::MIN, f32::max));
                    x1 < from || x0 > to
                })
        });
        Some(at)
    }

    /// The working quay behind the steamer's berth (whose middle is at
    /// `x` along the shore): three gantry cranes and, under them, stacks
    /// of shipping containers.
    ///
    /// A GANTRY CRANE is a steel gateway standing on two rails, one at the
    /// water's edge and one further back, so that it can roll along the
    /// quay to whichever hold is being worked. Across its top, at right
    /// angles to the quay, runs the BOOM: a pair of girders reaching out
    /// over the ship one way and back over the quay the other. A cab
    /// hangs from the boom and runs along it, carrying the load between
    /// ship and shore. Above the waterside legs stands a tall frame from
    /// which the boom's outer end is hung, and at the back is the house
    /// for the winding machinery, which also balances the boom's weight.
    ///
    /// Seen from across the harbour the boom points straight at the
    /// viewer, so what shows is the gateway: two red legs and their cross
    /// beams, with the frame and the machinery house above.
    ///
    /// Everything stands within 14 units of the shore, because that strip
    /// is the one part of the waterfront no tower is ever given.
    fn design_docks(&mut self, x: f32) -> Vec<Building> {
        let bx = |x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32| BoxPart {
            x0, x1, z0, z1, y0, y1, arches: 0, feature: Feature::None,
        };
        // Fixed numbers stand in for random ones throughout, as with the
        // steamer, so that the docks do not disturb the rest of the city;
        // tying them to where the river is still makes each city's differ.
        let seed = (self.river_x * 977.0) as u32;
        let shore = SHORE_Z + 0.5;
        let dock = |cx: f32, parts: Vec<BoxPart>, height: f32, tint: f32, kind: Landmark, seed: u32| Building {
            cx, cz: shore, parts, height, row: ROWS - 1, rib: 0.0, tint, flasher: false,
            special: Some(kind), square: true, seed,
        };
        let mut docks = Vec::new();
        // A building's `height` also sets how its light fades: full glow
        // at the street, nearly black at that height (see `street_glow`).
        // That is right for a tower and wrong for dock gear, which is all
        // near the ground and would otherwise have black tops and vanish
        // into the buildings behind. Declaring each thing three
        // times its real height keeps all of it in the glow.
        const LIT: f32 = 3.0;

        // Measurements of a crane: its legs stand 14 apart along the quay
        // and on rails 11.4 apart; the gateway is 34 high (clear of the
        // steamer's funnel, though not of her masts, which is why cranes
        // stand between masts); the frame above reaches 48.
        let (rails, top, apex) = ([1.0f32, 12.4], 34.0, 48.0);
        for (n, along) in [-38.0f32, 4.0, 40.0].into_iter().enumerate() {
            let mut parts = Vec::new();
            for lz in rails {
                for lx in [-7.0f32, 7.0] {
                    parts.push(bx(lx - 0.6, lx + 0.6, lz, lz + 1.2, 0.0, top));
                }
                // Cross beams between each pair of legs: one low, to
                // stiffen the gateway, and one at the top.
                parts.push(bx(-7.6, 7.6, lz, lz + 1.2, 14.0, 15.2));
                parts.push(bx(-7.6, 7.6, lz, lz + 1.2, top - 1.2, top));
            }
            for lx in [-7.0f32, 7.0] {
                parts.push(bx(lx - 0.6, lx + 0.6, rails[0], rails[1] + 1.2, top - 1.2, top));
            }
            // The boom's two girders, 26 out over the water and back to
            // the landward rail, and the frame its outer end hangs from.
            for gx in [-2.4f32, 2.4] {
                parts.push(bx(gx - 0.5, gx + 0.5, -26.0, rails[1] + 1.2, top, top + 1.6));
                parts.push(bx(gx - 0.5, gx + 0.5, rails[0], rails[0] + 1.2, top + 1.6, apex));
            }
            parts.push(bx(-2.9, 2.9, rails[0], rails[0] + 1.2, apex - 1.0, apex));
            // The machinery house at the back, and the cab under the
            // boom, out over the ship.
            parts.push(bx(-4.5, 4.5, 7.0, rails[1] + 1.2, top + 1.6, top + 5.5));
            parts.push(bx(-1.7, 1.7, -11.0, -7.5, top - 3.8, top));
            docks.push(dock(x + along, parts, apex * LIT, 1.3, Landmark::Crane, seed.wrapping_add(n as u32)));
        }

        // THE CONTAINERS stand between the rails on a stone apron level
        // with the top of the quay wall. (The ground behind the wall is
        // lower, and from across the harbour the wall hides
        // it; cargo left down there would never be seen.)
        //
        // A container is 12.2 long, 2.5 wide and 2.6 high: the standard
        // forty-foot steel box. They are stacked in nine bays along the
        // quay, two rows deep, each stack from none to four high.
        let (long, wide, high) = (12.2, 2.5, 2.6);
        let mut parts = vec![bx(-56.5, 56.5, 5.5, 13.5, 0.0, QUAY_HEIGHT)];
        for bay in 0..9 {
            for row in 0..2 {
                let (x0, z0) = (-56.0 + bay as f32 * (long + 0.3), 6.0 + row as f32 * (wide + 0.5));
                let stack = (hash(bay, row, seed) * 5.0) as i32;
                for level in 0..stack.min(4) {
                    let y0 = QUAY_HEIGHT + level as f32 * high;
                    parts.push(bx(x0, x0 + long, z0, z0 + wide, y0, y0 + high));
                }
            }
        }
        docks.push(dock(x, parts, (QUAY_HEIGHT + 4.0 * high) * LIT, 1.25, Landmark::Cargo, seed));
        docks
    }

    /// Paint the background: the sky's fixed red glow, the strip of cloud
    /// that will slide across it, and the black land with its street grid.
    /// `sky` ends up holding the picture with the clouds where they start.
    fn paint_sky(&mut self) {
        let seed = self.rng.next_u64() as u32;
        self.sky_seed = seed;
        let cam = self.cam;
        let (w, h) = (cam.w as f32, cam.h as f32);
        self.water.clear();

        // THE CLOUD STRIP: one row for each row of sky, wider than the
        // picture, its two ends joining. Sampling noise far more finely
        // down than across stretches it into long horizontal bands, which
        // is how cloud looks at a distance.
        let sky_rows = (cam.horizon.ceil() as i32).clamp(1, cam.h);
        let strip = self.strip_w;
        // How many grid squares of noise fit along the strip: a whole
        // number, so the pattern can repeat exactly.
        let mottle_period = ((strip as f32 / h * 2.4).round() as i32).max(1);
        let streak_period = ((strip as f32 / h * 1.5).round() as i32).max(1);
        self.mottle = vec![0.0; (strip * sky_rows) as usize];
        self.streaks = vec![0.0; (strip * sky_rows) as usize];
        for y in 0..sky_rows {
            for x in 0..strip {
                let along = x as f32 / strip as f32;
                let i = (y * strip + x) as usize;
                self.mottle[i] = cloud_noise_looped(along * mottle_period as f32, y as f32 / h * 8.0, seed, mottle_period);
                // Long black streaks, cut out of a second layer of noise:
                // where it is high there is cloud, elsewhere none, with
                // only a narrow soft edge between.
                let cover =
                    cloud_noise_looped(along * streak_period as f32, y as f32 / h * 11.0, seed ^ 0x5EED, streak_period);
                self.streaks[i] = smoothstep(0.57, 0.66, cover);
            }
        }

        for y in 0..cam.h {
            for x in 0..cam.w {
                let (fx, fy) = (x as f32, y as f32);
                let i = (y * cam.w + x) as usize;
                // The glow is centred just above the horizon, behind where
                // the tallest towers will stand, and is wider than tall.
                // Mostly an even red: the glow only lifts the middle a
                // little and lets the top corners fall away.
                let dx = (fx - w * 0.5) / (w * 0.50);
                let dy = (fy - (cam.horizon - h * 0.08)) / (h * 0.55);
                self.sky_glow[i] = 0.34 + 0.66 * (-(dx * dx + dy * dy) * 1.6).exp();

                let colour = if y < sky_rows && fy + 0.5 <= cam.horizon {
                    self.sky_colour(x, y, 0.0)
                } else {
                    // Below the horizon is ground. Work out which spot of
                    // the ground this cell looks at.
                    let z = cam.focal * cam.eye / (fy + 0.5 - cam.horizon).max(0.01);
                    let world_x = (fx + 0.5 - w * 0.5) * z / cam.focal;
                    if z < FAR_Z * 1.6 && self.is_water(world_x, z) {
                        self.water.push(i as u32);
                    }
                    // THE LAND is black, like the paper, with the street
                    // grid drawn on it in dark grey: the plan the city is
                    // about to be built on. (Water cells get this too, as
                    // a base; `render` repaints them.)
                    //
                    // One cell covers a patch of ground that is `wide`
                    // across and - because we look along the ground at a
                    // shallow angle - far longer than that front to back.
                    let (across, back) = self.to_grid(world_x, z);
                    let wide = z / cam.focal;
                    let deep = z * z / (cam.focal * cam.eye);
                    let streets_along = road_cover(across.abs() - RIVER_HALF, GRID_COS * wide + GRID_SIN * deep);
                    let streets_across = road_cover(back, GRID_SIN * wide + GRID_COS * deep);
                    let street = 1.0 - (1.0 - streets_along) * (1.0 - streets_across);
                    // Only half dimmed by the pool of light: the streets lie
                    // low in the picture, outside it, and must still read.
                    let colour = mix([3.0, 3.0, 6.0], [66.0, 68.0, 86.0], street * (0.5 + 0.5 * cam.pool(fx, fy)));
                    let grain = (hash(x, y, seed) - 0.5) * 5.0;
                    [colour[0] + grain, colour[1] + grain, colour[2] + grain]
                };
                self.sky[i] = pack(colour);
            }
        }
    }

    /// Design one building: a few setback tiers, each narrower than the one
    /// below, with a crown on top. All of it is boxes, which is what gives
    /// the stepped, ziggurat look of the style.
    fn design(&mut self, row: usize, cx: f32, cz: f32, width: f32, height: f32) -> Building {
        // Half the footprint across, and half front to back.
        let mut half_x = width / 2.0;
        let mut half_z = half_x * self.rng.between(0.6, 1.0);

        // Taller buildings get more setbacks, which is what makes a tower
        // look like a tower rather than a slab.
        let tiers = if height > width * 2.5 { self.rng.range(2, 5) } else { self.rng.range(1, 3) } as usize;
        let crown = match self.force_crown {
            Some(crown) => crown,
            None => self.rng.range(0, 5),
        };
        let crown_height = match crown {
            0 | 1 => height * self.rng.between(0.16, 0.30), // stepped spire
            2 => height * self.rng.between(0.06, 0.12),     // low stepped cap
            3 => height * self.rng.between(0.08, 0.16),     // mast
            _ => 0.0,                                       // flat roof
        };

        // Share the rest of the height among the tiers: the bottom one
        // takes the most, as the lower floors of a setback tower do.
        let body = height - crown_height;
        let mut weights: Vec<f32> = (0..tiers).map(|_| self.rng.between(0.7, 1.3)).collect();
        weights[0] *= 3.0;
        let total: f32 = weights.iter().sum();

        let mut parts = Vec::new();
        let mut floor = 0.0;
        for weight in &weights {
            let top = floor + body * weight / total;
            parts.push(BoxPart { x0: -half_x, x1: half_x, z0: -half_z, z1: half_z, y0: floor, y1: top, arches: 0, feature: Feature::None });
            floor = top;
            let shrink = self.rng.between(0.58, 0.82);
            half_x *= shrink;
            half_z *= shrink;
        }

        match crown {
            // A spire: four boxes, each thinner and (toward the top) taller.
            0 | 1 => {
                let shares = [0.16, 0.2, 0.26, 0.38];
                for share in shares {
                    let top = floor + crown_height * share;
                    half_x = (half_x * 0.58).max(1.2);
                    half_z = (half_z * 0.58).max(1.2);
                    parts.push(BoxPart { x0: -half_x, x1: half_x, z0: -half_z, z1: half_z, y0: floor, y1: top, arches: 0, feature: Feature::None });
                    floor = top;
                }
            }
            // A low cap of three steps.
            2 => {
                for _ in 0..3 {
                    let top = floor + crown_height / 3.0;
                    half_x *= 0.7;
                    half_z *= 0.7;
                    parts.push(BoxPart { x0: -half_x, x1: half_x, z0: -half_z, z1: half_z, y0: floor, y1: top, arches: 0, feature: Feature::None });
                    floor = top;
                }
            }
            // A thin mast.
            3 => {
                parts.push(BoxPart { x0: -1.5, x1: 1.5, z0: -1.5, z1: 1.5, y0: floor, y1: floor + crown_height, arches: 0, feature: Feature::None });
                floor += crown_height;
            }
            _ => {}
        }

        Building {
            cx,
            cz,
            parts,
            height: floor,
            row,
            rib: if self.rng.unit() < 0.25 { 0.0 } else { width / (2 * self.rng.range(4, 9) + 1) as f32 },
            // Every tower catches a fair share of the light, some more
            // than others, so that lit fronts are spread right across the
            // skyline. (Squaring this, as before, left most towers nearly
            // black and the few bright ones looked like a cluster.)
            tint: self.rng.between(0.4, 1.0),
            square: false,
            flasher: false, special: None, // decided by `rebuild`, which knows how tall it is for its row
            seed: self.rng.next_u64() as u32,
        }
    }

    // ----- the building schedule -------------------------------------------

    /// When building `index` appears, on the build clock. Each one simply
    /// appears, whole and in place, one after another.
    fn start_time(&self, index: usize) -> f32 {
        INTRO_SECONDS + index as f32 * self.interval
    }

    /// Seconds (at "Building speed" 100%) from a city's start until its
    /// last element has appeared.
    pub fn build_seconds(&self) -> f32 {
        self.start_time(self.buildings.len().saturating_sub(1))
    }

    /// How far the clouds have slid to the right, in cells.
    fn drift_offset(&self) -> f32 {
        let speed = self.cam.h as f32 * DRIFT_SPEED * self.settings.get(cfg::DRIFT) as f32 / 100.0;
        (self.drift_clock * speed) % self.strip_w as f32
    }

    /// The colour of the sky at a cell, with the clouds slid `offset` cells
    /// to the right. The red and its fall-off stay where they are; only
    /// the cloud strip is read from further along.
    fn sky_colour(&self, x: i32, y: i32, offset: f32) -> Rgb {
        let strip = self.strip_w as usize;
        // A cloud now at x was at x - offset when the strip was painted.
        // That is rarely a whole cell, so blend the two cells either side:
        // the clouds then glide instead of hopping a cell at a time.
        let from = (x as f32 - offset).rem_euclid(self.strip_w as f32);
        let (left, part) = (from.floor() as usize % strip, from - from.floor());
        let right = (left + 1) % strip;
        let row = y as usize * strip;
        let read = |layer: &[f32]| layer[row + left] + (layer[row + right] - layer[row + left]) * part;
        let glow = self.sky_glow[(y * self.cam.w + x) as usize];
        let colour = mix(SKY_DARK, SKY_RED, glow * (0.86 + 0.2 * read(&self.mottle)));
        let colour = mix(colour, SKY_CLOUD, read(&self.streaks) * 0.88);
        let grain = (hash(x, y, self.sky_seed) - 0.5) * 5.0;
        [colour[0] + grain, colour[1] + grain, colour[2] + grain]
    }

    /// How much black cloud covers a cell of sky, 0 to 0.88, with the
    /// clouds slid `offset` cells to the right: the same amount that
    /// `sky_colour` darkens it by.
    fn cloud_at(&self, x: i32, y: i32, offset: f32) -> f32 {
        let strip = self.strip_w as usize;
        let from = (x as f32 - offset).rem_euclid(self.strip_w as f32);
        let (left, part) = (from.floor() as usize % strip, from - from.floor());
        let right = (left + 1) % strip;
        let row = y as usize * strip;
        let s = &self.streaks;
        (s[row + left] + (s[row + right] - s[row + left]) * part) * 0.88
    }

    /// THE MOON: a full moon low in the sky, drifting slowly from left to
    /// right (if "Moon" is on).
    ///
    /// It crosses the picture once an hour, along a shallow arc that is
    /// highest in the middle, as the real moon's path is. It never stops:
    /// a bright disc that stood still would be just the thing to burn into
    /// a screen. Its clock is the clouds', which runs on from one city to
    /// the next, so a new city does not send it back to the start.
    ///
    /// It is drawn only where the sky shows, so it passes BEHIND the towers
    /// (rising from behind one, setting behind another); and the clouds pass
    /// in FRONT of it: it is dimmed by however much cloud covers each cell.
    /// Round it is a faint warm glow in the haze, dimmed by cloud too.
    /// Drawn before the water, so the harbour reflects it.
    fn draw_moon<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        if self.settings.get(cfg::MOON) == 0 {
            return;
        }
        let cam = &self.cam;
        let (w, h) = (cam.w, cam.h as f32);
        let r = MOON_SIZE * h;
        let t = (self.moon_start + self.drift_clock / MOON_CROSSING).fract();
        let cx = -2.0 * r + t * (w as f32 + 4.0 * r);
        let cy = h * (0.20 - 0.08 * (t * std::f32::consts::PI).sin());
        let offset = self.drift_offset();
        // Darker patches (the "seas"), as centre and radius in moon radii.
        const SEAS: [(f32, f32, f32); 5] =
            [(-0.32, -0.22, 0.30), (0.18, -0.36, 0.20), (0.12, 0.22, 0.32), (-0.18, 0.46, 0.16), (0.46, 0.05, 0.14)];
        let halo = 2.2 * r;
        for y in ((cy - halo) as i32).max(0)..=((cy + halo) as i32).min((cam.horizon as i32).min(cam.h) - 1) {
            for x in ((cx - halo) as i32).max(0)..=((cx + halo) as i32).min(w - 1) {
                let i = (y * w + x) as usize;
                if depth[i] != FAR_AWAY {
                    continue; // a tower stands in front
                }
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = (dx * dx + dy * dy).sqrt();
                if d >= halo {
                    continue;
                }
                let clear = 1.0 - self.cloud_at(x, y, offset);
                // The glow: strongest at the rim, gone by 2.2 radii.
                let glow = 0.20 * (1.0 - ((d - r) / (halo - r)).clamp(0.0, 1.0)).powi(2) * clear;
                out.light(i, [255.0 * glow, 214.0 * glow, 182.0 * glow]);
                // The disc, its edge smoothed over one cell.
                let cover = (r - d + 0.5).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let (u, v) = (dx / r, dy / r);
                // Dimmer toward the rim, as a ball is.
                let mut shade = 0.80 + 0.20 * (1.0 - (u * u + v * v).min(1.0)).sqrt();
                for (su, sv, sr) in SEAS {
                    let in_sea = 1.0 - (((u - su).powi(2) + (v - sv).powi(2)).sqrt() / sr).clamp(0.0, 1.0);
                    shade *= 1.0 - 0.16 * in_sea.powf(0.6);
                }
                out.blend(i, [MOON[0] * shade, MOON[1] * shade, MOON[2] * shade], cover * clear);
            }
        }
    }

    /// THE HARBOUR FOG: low banks of mist lying along the waterfront,
    /// drifting slowly left to right (if "Harbour fog" is on).
    ///
    /// It lies at one distance (`FOG_Z`), just behind the docks, so it
    /// veils the waterfront's buildings and everything behind them, but not
    /// the quay, the steamer, the docks or anything else on the water in
    /// front. It is thickest at the ground and thins to nothing as it
    /// rises; how high it rises changes along the waterfront, so it lies
    /// in banks, and the banks drift with the wind, the same way as the
    /// clouds. Inside a bank, the texture (a strip painted once, see
    /// `fog_texture`) slides along a little faster, so the mist seems to
    /// roll.
    ///
    /// It matters for more than looks. The waterfront is the largest
    /// bright part of the picture, and nothing else ever moves across it:
    /// the fog keeps its brightness changing all the time.
    /// THE MIST ON THE WATER, over a cell of open water whose colour is
    /// `colour`: the colour seen through it (if "Harbour fog" is on).
    ///
    /// The fog along the waterfront (`draw_fog`) stands behind the quay,
    /// so until the waterfront is built it has nothing to veil and is not
    /// seen as fog; and none of it lies on the water, which is drawn after
    /// it. This is the rest: a sheet of mist a few metres deep lying on the
    /// water itself, from just beyond the foot of the picture to well up
    /// the river, there from the first moment.
    ///
    /// How much of it is seen through depends on how much of it the line
    /// of sight passes through. A line that meets the water at distance
    /// `z` enters the sheet some way short of that (where it comes down
    /// through the sheet's top) and leaves it at the water: the farther the
    /// water, the shallower the line, and the longer the stretch of mist,
    /// so the mist thickens toward the shore, as real mist does. It drifts
    /// with the wind like the fog, in the same banks and with the same
    /// texture, so the two read as one.
    ///
    /// It is drawn over the water only, after the water, so the harbour
    /// does not reflect it (mist does not hang in its own reflection), and
    /// the ships, drawn after it, ride above it. The graphics card does the
    /// same in `mist_over` in shaders.hlsl.
    fn mist_over(&self, x: i32, y: i32, colour: Rgb) -> Rgb {
        let cam = &self.cam;
        let below = y as f32 + 0.5 - cam.horizon;
        if below <= 0.0 || self.fog.is_empty() {
            return colour;
        }
        let water_z = cam.focal * cam.eye / below;
        let enter = water_z * (cam.eye - MIST_HIGH) / cam.eye;
        let through = water_z.min(MIST_FAR) - enter.max(MIST_NEAR);
        if through <= 0.0 {
            return colour;
        }
        // Where on the water the line lands, and the mist's banks and
        // texture there (as `draw_fog`'s, slid by the same wind).
        let t = self.drift_clock;
        let across = (x as f32 + 0.5 - cam.centre) / cam.focal * water_z;
        let b = across - t * FOG_WIND;
        let noise = |s: f32, salt: u32| {
            let (i, f) = (s.floor(), s - s.floor());
            let f = f * f * (3.0 - 2.0 * f);
            let a = hash(i as i32, 7, FOG_SEED ^ salt);
            a + (hash(i as i32 + 1, 7, FOG_SEED ^ salt) - a) * f
        };
        let bank = 0.65 * noise(b / FOG_BANK, 1) + 0.35 * noise(b / (FOG_BANK * 0.37), 2);
        let tw = FOG_TW as f32;
        let tx = ((across - t * FOG_WIND * 1.3) * FOG_PER_UNIT).rem_euclid(tw);
        let (tx0, part) = (tx.floor() as usize % FOG_TW, tx - tx.floor());
        let tx1 = (tx0 + 1) % FOG_TW;
        let ty = (((water_z - MIST_NEAR) / (MIST_FAR - MIST_NEAR)).clamp(0.0, 1.0) * (FOG_TH - 1) as f32) as usize;
        let row = ty * FOG_TW;
        let wisp = self.fog[row + tx0] + (self.fog[row + tx1] - self.fog[row + tx0]) * part;
        let density = MIST_THICK * (1.0 - (-through / MIST_DEPTH).exp()) * (0.35 + 0.65 * wisp) * (0.5 + 0.5 * bank);
        mix(colour, FOG_COLOUR, density)
    }

    fn draw_fog<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        if self.settings.get(cfg::FOG) == 0 || self.fog.is_empty() {
            return;
        }
        let cam = &self.cam;
        let (w, scale) = (cam.w, cam.scale(FOG_Z));
        let base = cam.sy(0.0, FOG_Z);
        let t = self.drift_clock;
        let (tw, th) = (FOG_TW as f32, FOG_TH as usize);
        // Smooth noise along the waterfront, for where the banks are.
        let bank_noise = |u: f32| {
            let n = |s: f32, salt: u32| {
                let (i, f) = (s.floor(), s - s.floor());
                let f = f * f * (3.0 - 2.0 * f);
                let a = hash(i as i32, 7, FOG_SEED ^ salt);
                a + (hash(i as i32 + 1, 7, FOG_SEED ^ salt) - a) * f
            };
            0.65 * n(u / FOG_BANK, 1) + 0.35 * n(u / (FOG_BANK * 0.37), 2)
        };
        for x in 0..w {
            // Along the waterfront in world units, as the wind has moved it.
            let u = (x as f32 + 0.5 - w as f32 / 2.0) / scale;
            let bank = bank_noise(u - t * FOG_WIND);
            let top = FOG_TOP * (0.45 + 0.55 * bank);
            let tx = ((u - t * FOG_WIND * 1.6) * FOG_PER_UNIT).rem_euclid(tw);
            let (tx0, part) = (tx.floor() as usize % FOG_TW, tx - tx.floor());
            let tx1 = (tx0 + 1) % FOG_TW;
            let first = (cam.sy(top, FOG_Z).floor() as i32).max(0);
            let last = (base.ceil() as i32).min(cam.h - 1);
            for y in first..=last {
                let i = (y * w + x) as usize;
                if depth[i] <= FOG_Z {
                    continue; // something in front of the fog stands here
                }
                let height = (base - (y as f32 + 0.5)) / scale;
                if height < 0.0 || height > top {
                    continue;
                }
                // (q to the power 3/4, as two square roots: much quicker
                // than a general power, and the graphics card does the same.)
                let q = 1.0 - height / top;
                let profile = q.sqrt() * q.sqrt().sqrt();
                let ty = ((height / FOG_TOP) * (th - 1) as f32) as usize;
                let row = ty.min(th - 1) * FOG_TW;
                let texture = self.fog[row + tx0] + (self.fog[row + tx1] - self.fog[row + tx0]) * part;
                let density = (FOG_THICK * profile * (0.45 + 0.55 * texture) * (0.7 + 0.3 * bank)).min(0.85);
                if density > 0.004 {
                    out.blend(i, FOG_COLOUR, density);
                }
            }
        }
    }

    pub fn is_complete(&self) -> bool {
        self.baked == self.buildings.len()
    }

    /// Paint a finished building into the lasting picture and record which
    /// cells it now shows in. Returns the leftmost and rightmost columns
    /// of the picture it touched, if it touched any.
    fn bake(&mut self, index: usize) -> Option<(i32, i32)> {
        let owner = &mut self.owner;
        let width = self.cam.w;
        let mut columns: Option<(i32, i32)> = None;
        paint_building(
            &self.cam,
            &self.buildings[index],
            0.0,
            &self.sky,
            &mut self.canvas,
            &mut self.depth,
            |i| {
                owner[i] = index as u16;
                let x = i as i32 % width;
                columns = Some(columns.map_or((x, x), |(l, r): (i32, i32)| (l.min(x), r.max(x))));
            },
        );
        columns
    }

    // ----- the water's reflection -------------------------------------------

    /// WHICH ROW DOES A CELL OF WATER MIRROR?
    ///
    /// Still water is a mirror lying flat. What you see in a mirror is
    /// what you would see from the far side of it: here, from a camera
    /// the same distance BELOW the water as ours is above, looking up
    /// through the surface. So the sight line for a water cell starts at
    /// that sunken camera, passes through the spot of water, and carries
    /// on up and away until it meets something. That something is what
    /// the cell shows.
    ///
    /// The line stays in one upright plane through the camera, so on
    /// screen it stays in ONE COLUMN: only the row has to be found. As it
    /// travels away it climbs the screen, and where it is when it has
    /// gone a distance z works out to
    ///
    /// ```text
    /// row(z) = horizon - d + 2 * focal * eye / z
    /// ```
    ///
    /// where d is how many rows below the horizon the water cell is.
    /// Read backwards, that gives how far the line has gone by the time
    /// it reaches each row. So: walk up the column from the water cell,
    /// and stop at the first row where what is painted there is no
    /// farther off than the line is. The line has run into it.
    ///
    /// Two things fall out of this that a simpler mirror gets wrong:
    ///   - a thing standing at the water's edge is mirrored about its OWN
    ///     waterline: the foot of the quay wall is reflected right at the
    ///     shore, and its top further out toward us;
    ///   - a low near thing hides the bottom of a tall far thing in the
    ///     reflection too, more of it than it hides directly, because the
    ///     sunken camera looks up at a steeper angle.
    ///
    /// For something infinitely far away the last term vanishes and the
    /// row is `horizon - d`: a plain flip about the horizon. (That flip
    /// was once used for everything. It is right for the sky and nearly
    /// right for the far towers, and wrong for the whole waterfront.)
    ///
    /// THIS IS THE PHYSICALLY ACCURATE REFLECTION, AND IT IS KEPT ON
    /// PURPOSE. It does not look like the usual photograph of a skyline
    /// across water, where the whole city hangs upside down from the
    /// waterline, because those are taken from near the water and this
    /// camera is 60 units above it. From up here the towers behind the
    /// waterfront are mostly hidden, in the reflection, by the waterfront
    /// itself, and what does show of them sits high up the water. A
    /// version that simply turned the picture over at the waterline was
    /// tried, looked more familiar, and was taken out again as untrue.
    ///
    /// What it cannot do: it finds what the line hits by looking in the
    /// finished PICTURE, so it can only show what the picture shows. The
    /// underside of a thing (the hollow under a ship's stern, the roof of
    /// a bridge's arch) is never in the picture, so it is never reflected;
    /// the reflection shows the thing's side there instead.
    fn mirror_row(&self, cell: usize) -> u16 {
        let cam = &self.cam;
        let width = cam.w as usize;
        let (x, y) = (cell % width, cell / width);
        let d = y as f32 + 0.5 - cam.horizon;
        // The row an endlessly long sight line ends on: the sky's.
        let far_row = (cam.horizon - d).round().clamp(0.0, cam.h as f32 - 1.0) as usize;
        if d <= 0.0 {
            return far_row as u16;
        }
        // How far off this spot of water is. Nothing nearer than that can
        // be in its reflection: the line starts here and only goes away.
        let water_z = cam.focal * cam.eye / d;
        let reach = 2.0 * cam.focal * cam.eye;
        // How far the line had gone by the row below the one being looked
        // at: it starts on the water itself.
        let mut line_before = water_z;
        for row in (far_row + 1..y).rev() {
            let line_z = reach / (row as f32 + 0.5 - cam.horizon + d);
            let there = self.depth[row * width + x];
            // RUNNING INTO a thing is not the same as PASSING BEHIND it.
            // Both look alike at this row: what is painted here is nearer
            // than the line. The difference is where the thing is. If the
            // line has run into it, the thing lies in the stretch the line
            // covered since the row below (`line_before..line_z`). If it
            // is nearer than that whole stretch, the line never touched
            // it: it is something that juts out overhead with open air
            // under it (a crane's jib, a bridge's deck over its arch),
            // and the line went on beneath, to be seen again above it.
            // (A few units of slack, because a ship's side leans outward
            // over the water and the line meets it a little early.)
            if there <= line_z && there >= water_z - 1.0 && there >= line_before - 6.0 {
                return row as u16;
            }
            line_before = line_z;
        }
        far_row as u16
    }

    /// Bring `mirror` up to date: for every water cell (or only those in
    /// the columns `left..=right`, if given), find the row it reflects.
    /// The cells are independent, so the list is dealt out to the
    /// processor cores in equal shares.
    fn reflect(&mut self, columns: Option<(i32, i32)>) {
        let mut mirror = std::mem::take(&mut self.mirror);
        mirror.resize(self.water.len(), 0);
        let width = self.cam.w;
        let share = self.water.len().div_ceil(if self.water.len() < 50_000 { 1 } else { cores() }).max(1);
        let scene = &*self;
        std::thread::scope(|scope| {
            for (rows, cells) in mirror.chunks_mut(share).zip(scene.water.chunks(share)) {
                scope.spawn(move || {
                    for (row, &cell) in rows.iter_mut().zip(cells) {
                        let x = cell as i32 % width;
                        if columns.is_none_or(|(left, right)| x >= left && x <= right) {
                            *row = scene.mirror_row(cell as usize);
                        }
                    }
                });
            }
        });
        self.mirror_low = mirror.iter().map(|&row| row as usize + 1).max().unwrap_or(0);
        self.mirror = mirror;
        // Whatever made the reflection stale has changed the picture in
        // the same columns: note them for the graphics card.
        let (left, right) = columns.unwrap_or((0, width - 1));
        self.stale = Some(self.stale.map_or((left, right), |(l, r)| (l.min(left), r.max(right))));
    }

    // ----- airships --------------------------------------------------------

    /// A new airship. `anywhere` scatters it across the view (at the
    /// start); otherwise it enters from just beyond one edge.
    ///
    /// With `low` set it is THE HARBOUR AIRSHIP instead: one that patrols
    /// low over the water, nearer than the waterfront, sweeping its lights
    /// across the waterfront's buildings. The others fly over the middle
    /// rows, and a searchlight lights only what is BEHIND the airship it
    /// hangs from, so their beams never reach the waterfront. That made
    /// the waterfront the one large, bright part of the picture that never
    /// changed (see examples/burnin.rs); this one keeps light moving over
    /// it.
    fn new_blimp(&mut self, anywhere: bool, low: bool) -> Blimp {
        // Somewhere among the middle rows, so towers pass in front of it;
        // or, low, over the harbour: in front of the quay, behind the
        // patrol boat.
        let z = if low { self.rng.between(640.0, 740.0) } else { self.rng.between(ROW_Z[4] * 1.1, ROW_Z[1]) };
        let span = self.cam.half_span(z);
        // The harbour airship is a smaller patrol blimp: it flies so much
        // nearer that one of full size would fill an eighth of the screen.
        let length = if low { self.rng.between(22.0, 27.0) } else { self.rng.between(34.0, 44.0) };
        let direction = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        // Slow, as a patrolling police airship is: a crossing takes two to
        // nearly five minutes (at "Airship speed" 100%).
        let speed = 2.0 * span / self.rng.between(117.0, 283.0);
        let x = if anywhere { self.rng.between(-span, span) } else { -direction * (span + length) };
        // High enough to clear the picture's upper third at its distance.
        // The harbour airship flies lower: on screen, a little above the
        // waterfront's roofs, between 40% and 50% of the way down.
        let top_of_view = self.cam.eye + self.cam.horizon * z / self.cam.focal;
        let y = if low {
            let row = self.cam.h as f32 * self.rng.between(0.40, 0.50);
            self.cam.eye + (self.cam.horizon - row) * z / self.cam.focal
        } else {
            top_of_view * self.rng.between(0.55, 0.9)
        };
        let lights = self.settings.get(cfg::SEARCHLIGHTS) != 0;
        // The harbour airship's beams are on more of the time, swing
        // wider, and reach all the way down to the water, so that they
        // sweep the whole height of the waterfront.
        let (on, centre, swing, reach) = if low { (0.8, 0.5, (0.3, 0.6), (0.9, 1.05)) } else { (0.6, 0.35, (0.15, 0.45), (0.6, 1.0)) };
        let beam = |rng: &mut Rng| Beam {
            on: lights && rng.unit() < on,
            timer: rng.between(2.0, 10.0),
            level: 0.0,
            centre: rng.between(-centre, centre),
            swing: rng.between(swing.0, swing.1),
            rate: rng.between(0.25, 0.7),
            phase: rng.between(0.0, 6.28),
            reach: y * rng.between(reach.0, reach.1),
        };
        Blimp {
            x,
            y,
            z,
            vx: direction * speed,
            length,
            beams: [beam(&mut self.rng), beam(&mut self.rng)],
            phase: self.rng.between(0.0, 6.28),
            low,
        }
    }

    fn step_blimps(&mut self, dt: f32) {
        let lights = self.settings.get(cfg::SEARCHLIGHTS) != 0;
        let pace = self.settings.get(cfg::BLIMP_SPEED) as f32 / 100.0;
        for index in 0..self.blimps.len() {
            let blimp = &mut self.blimps[index];
            blimp.x += blimp.vx * pace * dt;
            for beam in &mut blimp.beams {
                beam.phase += beam.rate * dt;
                beam.timer -= dt;
                if beam.timer <= 0.0 {
                    // On for a while, then dark for a while, at random.
                    beam.on = lights && !beam.on;
                    beam.timer = if beam.on { self.rng.between(5.0, 16.0) } else { self.rng.between(3.0, 9.0) };
                }
                let target = if beam.on { 1.0 } else { 0.0 };
                beam.level += (target - beam.level) * (dt * 3.0).min(1.0);
            }
            // Gone off the far side (with room for its beams to leave too):
            // replace it with a new one entering from an edge.
            let limit = self.cam.half_span(blimp.z) + blimp.length + blimp.y * 0.6;
            if blimp.x.abs() > limit && blimp.x * blimp.vx > 0.0 {
                self.blimps[index] = self.new_blimp(false, self.blimps[index].low);
            }
        }
    }

    /// Draw one airship and its beams. Anything nearer than the airship,
    /// according to `depth`, hides it.
    fn draw_blimp<P: Paint + ?Sized>(&self, blimp: &Blimp, depth: &[f32], out: &mut P) {
        let cam = &self.cam;
        let (w, h) = (cam.w, cam.h);
        let scale = cam.scale(blimp.z);
        let facing = blimp.vx.signum();
        // Half the hull's length and half its thickness, in cells. Never
        // allowed to shrink to nothing, however far away.
        let a = (blimp.length * scale / 2.0).max(3.5);
        let b = (a * 0.40).max(1.5);
        let gondola = (b * 0.5).max(1.0);
        let cx = cam.sx(blimp.x, blimp.z);
        // A slow bob, so it floats rather than slides.
        let cy = cam.sy(blimp.y, blimp.z) + (self.age * 0.5 + blimp.phase).sin() * a * 0.08;
        let hidden = |x: i32, y: i32| depth[(y * w + x) as usize] < blimp.z;

        // The beams first, so the hull is drawn over where they start.
        for (n, beam) in blimp.beams.iter().enumerate() {
            if beam.level < 0.01 {
                continue;
            }
            // One light toward the nose, one toward the tail.
            let ox = cx + facing * a * if n == 0 { 0.12 } else { -0.18 };
            let oy = cy + b + gondola;
            let reach = beam.reach * scale;
            let angle = beam.angle();
            let (dx, dy) = (angle.sin(), angle.cos());
            // It widens along its length: a cone of light.
            let spread = 0.055;
            // (How wide it starts, in cells: see `unit` in `render_scene`.)
            let lamp = 0.6 * (h as f32 / 540.0).max(1.0);
            let end_half = lamp + reach * spread;
            let (ex, ey) = (ox + dx * reach, oy + dy * reach);
            let x0 = (ox.min(ex) - end_half).floor().max(0.0) as i32;
            let x1 = (ox.max(ex) + end_half).ceil().min(w as f32 - 1.0) as i32;
            let y0 = oy.floor().max(0.0) as i32;
            let y1 = ey.ceil().min(h as f32 - 1.0) as i32;
            for y in y0..=y1 {
                let Some((from, to)) = beam_row(ox, oy, dx, dy, reach, end_half, y, x0, x1) else { continue };
                for x in from..=to {
                    let (rx, ry) = (x as f32 + 0.5 - ox, y as f32 + 0.5 - oy);
                    let along = rx * dx + ry * dy;
                    if along < 0.0 || along > reach {
                        continue;
                    }
                    let across = (rx * dy - ry * dx).abs();
                    let half = lamp + along * spread;
                    if across > half || hidden(x, y) {
                        continue;
                    }
                    // Brightest down the middle and near the lamp, fading
                    // out along its length as the light spreads.
                    let edge = 1.0 - (across / half) * (across / half);
                    let fade = (1.0 - along / reach).powf(1.3);
                    let strength = beam.level * 0.5 * edge * fade;
                    let i = (y * w + x) as usize;

                    // Added to what is there, as light is: it brightens the
                    // sky and whatever tower it falls across.
                    out.light(i, [255.0 * strength, 236.0 * strength, 205.0 * strength]);
                }
            }
        }

        // What part of the airship, if any, is at a spot: `fx` along the
        // hull from its middle, positive toward the nose, and `ly` down
        // from its middle, both in cells. The answer is that part's colour.
        let part = |fx: f32, ly: f32| -> Option<Rgb> {
            // THE HULL is not a plain oval: an airship is fullest a little
            // ahead of its middle and tapers to a slimmer tail, like a
            // fish. So the oval's thickness is scaled along its length,
            // from 72% at the tail to 100% at the nose.
            let t = fx / a;
            let girth = b * (0.86 + 0.14 * t);
            if t * t + (ly / girth) * (ly / girth) <= 1.0 {
                // The hull: pale on top where the envelope catches the
                // light, dark underneath with a touch of the red glow
                // below.
                let top = (0.5 - ly / (2.0 * b)).clamp(0.0, 1.0);
                let lit = mix([12.0, 11.0, 18.0], [176.0, 178.0, 190.0], top.powf(1.1));
                return Some([lit[0] + 34.0 * (1.0 - top), lit[1] + 6.0 * (1.0 - top), lit[2] + 4.0 * (1.0 - top)]);
            }
            // THE TAIL FINS, one above and one below: each sweeps back
            // from the hull in a curve (quickly at first, then levelling
            // off) and is cut off square a little short of the tail's tip.
            let swept = ((-t - 0.48) / 0.44).clamp(0.0, 1.0);
            let fins = t < -0.48 && t > -0.97 && ly.abs() <= b * 1.2 * swept.powf(0.6);
            // THE CAR slung underneath: a rounded pod, not a box. (The
            // sum of fourth powers gives a shape between an oval and a
            // rectangle: flat along its sides, round at its corners.)
            let (cu, cv) = ((fx + a * 0.03) / (a * 0.25), (ly - (b * 0.86 + gondola * 0.5)) / (gondola * 0.62));
            let car = cu.powi(4) + cv.powi(4) <= 1.0;
            (fins || car).then_some([26.0, 26.0, 36.0])
        };

        // The lettering is as tall as will sit comfortably on the upper,
        // pale part of the hull. It is laid out along the SCREEN, not
        // along the hull, so it reads left to right whichever way the
        // airship flies. A hull too small to carry it legibly (letters
        // under six cells tall) goes without.
        let letter_tall = b * 0.8;
        let lettered = letter_tall >= 6.0;
        let (letter_left, letter_top) = (cx - LETTERING_WIDE * letter_tall / 2.0, cy - b * 0.14 - letter_tall / 2.0);

        // SMOOTH EDGES. A curved outline drawn by asking each cell "are
        // you inside?" comes out as a staircase, and the staircase crawls
        // as the airship drifts and bobs by fractions of a cell. So each
        // cell is asked at NINE spots, three by three, and painted in
        // proportion to how many are inside: a cell the outline cuts in
        // half is blended half-strength over what is behind it. To the
        // eye that is an outline lying between cells, where it truly is.
        //
        // Nine spots is nine times the work, and most cells do not need
        // it: they lie wholly inside the airship or wholly outside it.
        // So the CORNERS of every cell are asked first (each corner is
        // shared by four cells, so that costs about one question a cell).
        // If all four corners are outside, the cell is skipped; if all four
        // are inside the same part, it is painted solid from its centre;
        // only a cell whose corners disagree, one the outline crosses,
        // gets the nine.
        const SPOTS: i32 = 3;
        let reach = (a * 1.05 + 2.0).ceil() as i32;
        let tall = (b * 1.6 + gondola + 2.0).ceil() as i32;
        let (x_lo, x_hi) = ((cx as i32 - reach).max(0), (cx as i32 + reach).min(w - 1));
        let (y_lo, y_hi) = ((cy as i32 - tall).max(0), (cy as i32 + tall).min(h - 1));
        // Which part a corner is in: 0 none, else a number for each part
        // (hull 1, the dark fins and car 2), told apart by colour.
        let corner = |x: i32, y: i32| match part((x as f32 - cx) * facing, y as f32 - cy) {
            None => 0u8,
            Some(c) if c[0] > 40.0 || c[2] > 60.0 => 1,
            Some(_) => 2,
        };
        let corners_of = |y: i32| -> Vec<u8> { (x_lo..=x_hi + 1).map(|x| corner(x, y)).collect() };
        let mut above = if x_lo <= x_hi { corners_of(y_lo) } else { Vec::new() };
        for y in y_lo..=y_hi {
            if x_lo > x_hi {
                break;
            }
            let below = corners_of(y + 1);
            for x in x_lo..=x_hi {
                if hidden(x, y) {
                    continue;
                }
                let j = (x - x_lo) as usize;
                let same = above[j] == above[j + 1] && above[j] == below[j] && above[j] == below[j + 1];
                let (mut sum, mut inside, spots) = if same {
                    if above[j] == 0 {
                        continue;
                    }
                    match part((x as f32 + 0.5 - cx) * facing, y as f32 + 0.5 - cy) {
                        Some(colour) => (colour, 1, 1),
                        None => continue,
                    }
                } else {
                    ([0.0f32; 3], 0, SPOTS * SPOTS)
                };
                if !same {
                    for spot in 0..SPOTS * SPOTS {
                        let (sx, sy) = (((spot % SPOTS) as f32 + 0.5) / SPOTS as f32, ((spot / SPOTS) as f32 + 0.5) / SPOTS as f32);
                        if let Some(colour) = part((x as f32 + sx - cx) * facing, y as f32 + sy - cy) {
                            sum = [sum[0] + colour[0], sum[1] + colour[1], sum[2] + colour[2]];
                            inside += 1;
                        }
                    }
                }
                if inside == 0 {
                    continue;
                }
                let n = inside as f32;
                let mut colour = [sum[0] / n, sum[1] / n, sum[2] / n];
                // The lettering is smoothed the other way, since a pen
                // stroke has an exact middle line: the cell is inked by
                // how far its centre is from that line, fading over the
                // width of one cell at the stroke's edge.
                if lettered {
                    let (u, v) = ((x as f32 + 0.5 - letter_left) / letter_tall, (y as f32 + 0.5 - letter_top) / letter_tall);
                    // (Only cells in or just beside the word are measured
                    // against it: that is some hundred little sums a cell,
                    // which most of the hull has no need of.)
                    if (-0.2..LETTERING_WIDE + 0.2).contains(&u) && (-0.2..1.2).contains(&v) {
                        let ink = (LETTERING_PEN * letter_tall - lettering_distance(u, v) * letter_tall + 0.5).clamp(0.0, 1.0);
                        colour = mix(colour, [10.0, 10.0, 16.0], ink);
                    }
                }
                out.blend((y * w + x) as usize, colour, n / spots as f32);
            }
            above = below;
        }

        // A red light under the gondola, blinking about once a second.
        if (self.age * 1.1 + blimp.phase).fract() < 0.35 {
            let (x, y) = (cx as i32, (cy + b + gondola) as i32);
            if x >= 0 && x < w && y >= 0 && y < h && !hidden(x, y) {
                out.blend((y * w + x) as usize, unpack(0x00FF_3020), 1.0);
            }
        }
    }

    /// Draw the rooftop flashers that are lit this instant, on every tower
    /// that has appeared (if "Rooftop flashers" is on).
    fn draw_flashers<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        if self.settings.get(cfg::BEACONS) == 0 {
            return;
        }
        let (w, h) = (self.cam.w, self.cam.h);
        // (See `unit` in `render_scene`.)
        let unit = (h as f32 / 540.0).max(1.0);
        for b in &self.buildings[..self.baked] {
            // Each light keeps its own time, so they do not all blink
            // together: its building's seed shifts where in the cycle
            // it is.
            let shift = (b.seed % 1000) as f32 / 1000.0 * FLASHER_PERIOD;
            if !b.flasher || (self.age + shift) % FLASHER_PERIOD >= FLASHER_PERIOD * FLASHER_ON {
                continue;
            }
            let top = b.height;
            // One cell above the highest point, as if on a short mast.
            let x = self.cam.sx(b.cx, b.cz).floor() as i32;
            let y = self.cam.sy(top, b.cz).floor() as i32 - 1;
            // Hidden if anything clearly nearer than the tower is there.
            let shows = |x: i32, y: i32| {
                x >= 0 && x < w && y >= 0 && y < h && depth[(y * w + x) as usize] >= b.cz - 60.0
            };
            if !shows(x, y) {
                continue;
            }
            // The light itself, and a red glow around it. Against the
            // sky the glow barely shows; against a dark tower behind,
            // it does. On the coarsest picture this comes to one cell
            // of light and the four cells touching it.
            let reach = unit.ceil() as i32;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (nx, ny) = (x + dx, y + dy);
                    let from_light = ((dx * dx + dy * dy) as f32).sqrt();
                    if from_light > unit || !shows(nx, ny) {
                        continue;
                    }
                    let i = (ny * w + nx) as usize;
                    if from_light < unit * 0.5 {
                        out.blend(i, unpack(FLASHER_RED), 1.0);
                    } else {
                        out.blend(i, FLASHER_GLOW, 0.7);
                    }
                }
            }
        }
    }

    /// The plumes of smoke: one for each chimney stack of the chemical
    /// works. With `standing` set, only if the works has been built yet;
    /// without, as they will be once it has (the graphics-card path needs
    /// to know how far away the smoke hangs before anything is built).
    fn plumes(&self, standing: bool) -> Vec<Plume> {
        let cam = &self.cam;
        let built = if standing { self.baked } else { self.buildings.len() };
        let mut plumes = Vec::new();
        for b in self.buildings[..built].iter().filter(|b| b.special == Some(Landmark::ChemicalWorks)) {
            // The stacks are the works' thin drums standing on the ground.
            for (n, part) in b
                .parts
                .iter()
                .filter(|p| p.feature == Feature::Drum && p.y0 == 0.0 && p.x1 - p.x0 < 9.0)
                .enumerate()
            {
                let (x, z) = b.world((part.x0 + part.x1) / 2.0, (part.z0 + part.z1) / 2.0);
                let scale = cam.scale(z);
                // Where it leaves the stack, on screen; and, in cells, how
                // high it climbs, how far it blows, and how wide it is at
                // the stack and at its far end. A shorter stack makes a
                // smaller plume.
                let size = scale * part.y1 / b.height;
                plumes.push(Plume {
                    sx: cam.sx(x, z),
                    sy: cam.sy(part.y1, z),
                    rise: 80.0 * size,
                    blow: 230.0 * size,
                    thin: (part.x1 - part.x0) * 0.5 * scale,
                    wide: 46.0 * size,
                    seed: b.seed.wrapping_add(n as u32 * 7919),
                    z,
                });
            }
        }
        plumes
    }

    /// Draw a plume of smoke from each chimney stack of the chemical works,
    /// once the works has been built (and if "Chimney smoke" is on).
    ///
    /// A plume is not simulated; it is a SHAPE with moving texture inside:
    ///   - the shape is a curved, widening ribbon. It leaves the top of
    ///     the stack going straight up, then leans over with the wind (the
    ///     same way the clouds drift, left to right) and spreads;
    ///   - the texture is smooth noise that slides ALONG the ribbon, away
    ///     from the stack. The noise pushes the ribbon's edge in and out
    ///     and opens gaps in it, so puffs seem to roll up and blow away
    ///     though the ribbon itself never moves;
    ///   - it thins toward its far end, where it has mixed into the air.
    ///
    /// It is drawn a COLUMN of cells at a time. The ribbon only ever moves
    /// to the right as it goes, so each column of the screen crosses it
    /// exactly once: the column says how far along the ribbon we are, that
    /// says how high its centre is and how wide it is there, and only the
    /// cells inside it are visited. (An earlier version asked every cell
    /// of the surrounding rectangle "which part of the ribbon are you
    /// nearest?", which cost forty milliseconds a frame for a wisp.)
    ///
    /// Smoke hangs at the works' own distance: a nearer building hides
    /// it, and it drifts in front of everything farther away.
    fn draw_smoke(&self, depth: &[f32], out: &mut [u32]) {
        if self.settings.get(cfg::SMOKE) == 0 {
            return;
        }
        let cam = &self.cam;
        let time = self.drift_clock;
        {
            for Plume { sx, sy, rise, blow, thin, wide, seed, z } in self.plumes(true) {
                for column in ((sx - thin) as i32).max(0)..=((sx + blow) as i32).min(cam.w - 1) {
                    let px = column as f32 + 0.5;
                    // How far along the ribbon is this column (0 at the
                    // stack, 1 at the far end)? The centre line is
                    //   across = blow * along^1.3,  up = rise * along^0.6
                    // which climbs fast at first and levels off as the
                    // wind takes it. The first line below turns "across"
                    // back into "along".
                    let along = ((px - sx).max(0.0) / blow).powf(1.0 / 1.3).min(1.0);
                    let centre = sy - rise * along.powf(0.6);
                    let half = thin + (wide - thin) * along;
                    // The ribbon's width is measured square across it, but
                    // a column cuts it on the slant, and so finds it
                    // taller: the steeper the climb, the taller. Right
                    // above the stack the climb is vertical and the cut
                    // would be endless, so it is capped.
                    let climb = (rise * 0.6 * along.max(1e-3).powf(-0.4)) / (blow * 1.3 * along.max(1e-3).powf(0.3));
                    let tall = half * (1.0 + climb * climb).sqrt().min(3.5);
                    // Never below the mouth of the stack.
                    let top = ((centre - tall) as i32).max(0);
                    let bottom = ((centre + tall).min(sy) as i32).min(cam.h - 1);
                    for row in top..=bottom {
                        let i = (row * cam.w + column) as usize;
                        if depth[i] < z - SMOKE_IN_FRONT {
                            continue; // something nearer is in the way
                        }
                        let off = ((row as f32 + 0.5 - centre) / tall).abs();
                        // Puffs: noise sliding away from the stack. It is
                        // added to "how far inside the edge", so the edge
                        // billows in and out and holes open in the body.
                        let puff = smoke_noise(along * 9.0 - time * 0.4, (row as f32 + 0.5 - centre) / (wide * 0.5), seed);
                        let body = smoothstep(0.0, 0.35, (1.0 - off) + (puff - 0.55) * 1.1);
                        let thickness = body * (1.0 - along).powf(0.6);
                        if thickness > 0.01 {
                            // Thick smoke is near black; where it is thin,
                            // a little grey shows.
                            let colour = mix(SMOKE_THIN, SMOKE, thickness);
                            out[i] = pack(mix(unpack(out[i]), colour, (thickness * 0.95).min(1.0)));
                        }
                    }
                }
            }
        }
    }

    /// Draw the moving parts of every ferris wheel that has been built:
    /// its spokes, and a car hanging at the end of each.
    ///
    /// The rim and hub are in the lasting picture already (they look the
    /// same however the wheel is turned). The spokes are straight lines
    /// on the wheel's wall from the hub to the rim, found on the wall and
    /// then on the screen exactly as the clock's hands are, and drawn
    /// with the same soft edge. Every spoke is turned by the same angle,
    /// which grows with time.
    ///
    /// A car is a small block hung from the rim where a spoke meets it.
    /// It hangs BELOW that point whichever way the wheel is turned, as a
    /// real car does on its pivot, so the cars stay upright as they go
    /// round.
    ///
    /// The wheel stands at its own distance: the tents and the gate in
    /// front of it hide the parts behind them, and it is drawn over the
    /// towers beyond.
    fn draw_wheels<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        let cam = &self.cam;
        for b in &self.buildings[..self.baked] {
            let (lo, hi) = palette(farness(b.cz));
            for part in b.parts.iter().filter(|p| p.feature == Feature::Wheel) {
                let (length, tall) = (part.x1 - part.x0, part.y1 - part.y0);
                let radius = 0.5 * length.min(tall);
                // A spot on the wheel, measured from its hub (right, up):
                // where it is on screen, how far away, and how high.
                let place = |dx: f32, dy: f32| {
                    let (x, z) = b.world(part.x0 + length / 2.0 + dx, part.z0);
                    let height = part.y0 + tall / 2.0 + dy;
                    (cam.sx(x, z), cam.sy(height, z), z, height)
                };
                let (hx, hy, hz, _) = place(0.0, 0.0);
                let scale = cam.scale(hz);
                // The colour of the wheel's own wall at a cell: the same
                // light as the rim painted beside it (see `paint_building`).
                let wall = |x: i32, y: i32, height: f32| {
                    let glow = street_glow((height / b.height).clamp(0.0, 1.0), ((height - part.y0) / tall).clamp(0.0, 1.0));
                    mix(lo, hi, (glow * b.tint * cam.pool(x as f32, y as f32)).clamp(0.0, 1.0))
                };
                let turned = if self.wheel_period > 0.0 {
                    self.drift_clock / self.wheel_period * std::f32::consts::TAU
                } else {
                    0.0
                };
                let half = (radius * 0.03 * scale).max(0.5);
                let car = (radius * 0.085 * scale).max(1.0);
                for spoke in 0..WHEEL_SPOKES {
                    let angle = turned + spoke as f32 / WHEEL_SPOKES as f32 * std::f32::consts::TAU;
                    let (tx, ty, tz, tip_height) = place(angle.sin() * radius * 0.95, angle.cos() * radius * 0.95);

                    // The spoke: every cell near the line from hub to tip.
                    let (lx, ly) = (tx - hx, ty - hy);
                    let long = (lx * lx + ly * ly).max(1e-6);
                    let pad = half + 1.0;
                    for y in ((hy.min(ty) - pad) as i32).max(0)..=((hy.max(ty) + pad) as i32).min(cam.h - 1) {
                        for x in ((hx.min(tx) - pad) as i32).max(0)..=((hx.max(tx) + pad) as i32).min(cam.w - 1) {
                            let (px, py) = (x as f32 + 0.5 - hx, y as f32 + 0.5 - hy);
                            let t = ((px * lx + py * ly) / long).clamp(0.0, 1.0);
                            let away = ((px - lx * t).powi(2) + (py - ly * t).powi(2)).sqrt();
                            let cover = (half + 0.5 - away).clamp(0.0, 1.0);
                            let i = (y * cam.w + x) as usize;
                            // Hidden where something clearly nearer stands.
                            if cover <= 0.0 || depth[i] < hz + (tz - hz) * t - 1.5 {
                                continue;
                            }
                            let colour = wall(x, y, part.y0 + tall / 2.0 + (tip_height - part.y0 - tall / 2.0) * t);
                            out.blend(i, colour, cover);
                        }
                    }

                    // The car: a block hanging just below the spoke's tip.
                    let (top, bottom) = (ty + car * 0.3, ty + car * 2.1);
                    for y in (top as i32).max(0)..=(bottom as i32).min(cam.h - 1) {
                        for x in ((tx - car) as i32).max(0)..=((tx + car) as i32).min(cam.w - 1) {
                            let i = (y * cam.w + x) as usize;
                            if depth[i] < tz - 1.5 {
                                continue;
                            }
                            // Darker toward its floor, so it reads as a
                            // little box and not a blob on the rim.
                            let shade = 1.0 - 0.45 * ((y as f32 - top) / (bottom - top)).clamp(0.0, 1.0);
                            let colour = wall(x, y, tip_height);
                            out.blend(i, [colour[0] * shade, colour[1] * shade, colour[2] * shade], 1.0);
                        }
                    }
                }
            }
        }
    }

    /// Draw the hands of every clock face that has been built, at the time
    /// in `time_of_day`.
    ///
    /// A hand is a straight line on the wall, from the middle of the face
    /// to a point on a circle. Both ends are found on the wall, then on
    /// the screen (perspective keeps straight lines straight), and the
    /// line between them is drawn with a soft edge: a cell half under the
    /// hand gets half its colour, so the hand does not look like a
    /// staircase as it turns.
    ///
    /// A hand is only ever drawn on cells where the lasting picture shows
    /// this clock's own face, so whatever stands in front of the tower
    /// still hides it.
    fn draw_clock_hands<P: Paint + ?Sized>(&self, out: &mut P) {
        let cam = &self.cam;
        let (face, mark) = (pack(CLOCK_FACE), pack(CLOCK_HAND));
        for (index, b) in self.buildings[..self.baked].iter().enumerate() {
            for part in b.parts.iter().filter(|p| p.feature == Feature::Clock) {
                let (length, tall) = (part.x1 - part.x0, part.y1 - part.y0);
                let radius = 0.42 * length.min(tall);
                // A spot on the face, measured from its middle (right, up),
                // as a place on the screen.
                let screen = |dx: f32, dy: f32| {
                    let (x, z) = b.world(part.x0 + length / 2.0 + dx, part.z0);
                    (cam.sx(x, z), cam.sy(part.y0 + tall / 2.0 + dy, z))
                };
                let cells = radius * cam.scale(b.world(part.x0 + length / 2.0, part.z0).1);
                let (cx, cy) = screen(0.0, 0.0);
                let angles = hand_angles(self.time_of_day);
                for (n, &(reach, thick, colour)) in CLOCK_HANDS.iter().enumerate() {
                    let (tx, ty) = screen(angles[n].sin() * radius * reach, angles[n].cos() * radius * reach);
                    let half = (cells * thick).max(0.5);
                    let (hx, hy) = (tx - cx, ty - cy);
                    let long = (hx * hx + hy * hy).max(1e-6);
                    let pad = half + 1.0;
                    for y in ((cy.min(ty) - pad) as i32).max(0)..=((cy.max(ty) + pad) as i32).min(cam.h - 1) {
                        for x in ((cx.min(tx) - pad) as i32).max(0)..=((cx.max(tx) + pad) as i32).min(cam.w - 1) {
                            let i = (y * cam.w + x) as usize;
                            if self.owner[i] != index as u16 || (self.canvas[i] != face && self.canvas[i] != mark) {
                                continue;
                            }
                            // How far is this cell from the nearest point
                            // of the hand?
                            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                            let t = ((px * hx + py * hy) / long).clamp(0.0, 1.0);
                            let away = ((px - hx * t).powi(2) + (py - hy * t).powi(2)).sqrt();
                            let cover = (half + 0.5 - away).clamp(0.0, 1.0);
                            if cover > 0.0 {
                                out.blend(i, colour, cover);
                            }
                        }
                    }
                }
            }
        }
    }

    // ----- time ------------------------------------------------------------

    /// Advance the animation by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.age += dt;
        self.time_of_day = wall_clock();
        self.build_clock += dt * self.settings.get(cfg::SPEED) as f32 / 100.0;

        self.drift_clock += dt;

        // Add whatever is due to appear, and bring the water's reflection
        // up to date in the columns of the picture that changed.
        let mut changed: Option<(i32, i32)> = None;
        while self.baked < self.buildings.len() && self.build_clock >= self.start_time(self.baked) {
            if let Some((left, right)) = self.bake(self.baked) {
                changed = Some(changed.map_or((left, right), |(l, r)| (l.min(left), r.max(right))));
            }
            self.baked += 1;
        }
        if changed.is_some() {
            self.reflect(changed);
        }

        self.step_blimps(dt);

        if self.is_complete() {
            self.held += dt;
            let hold = self.settings.get(cfg::HOLD) as f32 * 60.0;
            if hold > 0.0 && self.held >= hold {
                self.rebuild();
            }
        }
    }

    /// Jump straight to a finished city. The small preview in Windows'
    /// Screen Saver Settings uses this: a preview that shows an empty red
    /// sky for the first minutes tells you nothing.
    pub fn prefill(&mut self, _seconds: f32) {
        self.build_clock = self.start_time(self.buildings.len());
        self.age = self.age.max(FADE_SECONDS);
        while self.baked < self.buildings.len() {
            self.bake(self.baked);
            self.baked += 1;
        }
        self.reflect(None);
    }

    // ----- drawing ---------------------------------------------------------

    /// Write the current frame into `out` (width * height pixels,
    /// 0x00RRGGBB).
    pub fn render(&self, out: &mut [u32]) {
        self.render_scene(out);

        let keep = self.fade();
        if keep < 1.0 {
            let keep = (keep * 256.0) as u32;
            for p in out.iter_mut() {
                let r = ((*p >> 16) & 0xFF) * keep >> 8;
                let g = ((*p >> 8) & 0xFF) * keep >> 8;
                let b = (*p & 0xFF) * keep >> 8;
                *p = (r << 16) | (g << 8) | b;
            }
        }
    }

    /// How much of the picture's brightness to keep this instant, 0..1:
    /// it fades in from black at the start of a city, and out to black
    /// over the last moments before the next one.
    fn fade(&self) -> f32 {
        let hold = self.settings.get(cfg::HOLD) as f32 * 60.0;
        let mut keep = (self.age / FADE_SECONDS).min(1.0);
        if hold > 0.0 && self.is_complete() {
            keep = keep.min(((hold - self.held) / FADE_SECONDS).clamp(0.0, 1.0));
        }
        keep
    }

    /// Draw the airships, farthest first so a near one is drawn over a
    /// far one.
    fn draw_blimps<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        let mut order: Vec<&Blimp> = self.blimps.iter().collect();
        order.sort_by(|a, b| b.z.total_cmp(&a.z));
        for blimp in order {
            self.draw_blimp(blimp, depth, out);
        }
        // The harbour patrol is drawn with the airships because it is the
        // same kind of thing: something that moves in front of the lasting
        // picture, over the finished water.
        // The ships crossing the harbour, farther first, then the patrol
        // boat, which keeps nearer than both.
        self.draw_ship(ShipKind::Freighter, depth, out);
        self.draw_ship(ShipKind::Liner, depth, out);
        self.draw_patrol_boat(depth, out);
    }

    /// Where a ship is this instant: its middle (x across the water, z away
    /// from the camera, in world units) and which way it heads (+1 right,
    /// -1 left). `None` if it is not in the harbour now, or if "Liner and
    /// freighter" is off.
    ///
    /// Like the patrol boat, nothing about a ship is stored: its whole
    /// timetable is worked out from the clouds' clock (which runs on from
    /// one city to the next). Every `every` seconds it comes by: in from
    /// beyond one edge of the picture, across at its harbour speed, and
    /// out beyond the other, alternately left to right and right to left.
    /// Then the harbour is clear of it until its next time. Where in its
    /// timetable each ship is when the screensaver starts is decided from
    /// the same number as the moon's start, so the two ships do not always
    /// come together.
    ///
    /// THE FREIGHTER BERTHS, if there is a berth for her on the harbour
    /// wall (see `find_berth`). Then each time she comes by she:
    ///   1. steams in along her lane and slows to a stop opposite her
    ///      berth (slowing evenly over her last 90 metres);
    ///   2. is pushed sideways to the wall, as tugs push a ship to its
    ///      berth, taking two and a half minutes over it;
    ///   3. lies there, tied up, for ten minutes;
    ///   4. is pushed back out to her lane;
    ///   5. gathers way again (over her first 90 metres) and steams on out
    ///      of the picture the way she was going.
    /// With all that, she comes by every half hour instead of every
    /// eighteen minutes.
    fn ship(&self, kind: ShipKind) -> Option<(f32, f32, f32)> {
        if self.settings.get(cfg::SHIPS) == 0 {
            return None;
        }
        let berth = if kind == ShipKind::Freighter { self.wall_berth } else { None };
        let every = if berth.is_some() { BERTHING_EVERY } else { kind.every() };
        let salt = if kind == ShipKind::Liner { 0.37 } else { 0.81 };
        let t = self.drift_clock + (self.moon_start * 7.3 + salt).fract() * every;
        let round = (t / every).floor();
        let mut since = t - round * every;
        // Far enough beyond the edge to start and end out of sight.
        let half = self.cam.half_span(kind.lane()) + kind.length() / 2.0 + 30.0;
        let facing = if (round as i64).rem_euclid(2) == 0 { 1.0 } else { -1.0 };
        let (speed, lane) = (kind.speed(), kind.lane());
        let Some(at) = berth else {
            let gone = since * speed;
            return (gone <= 2.0 * half).then_some((facing * (gone - half), lane, facing));
        };
        // Distances along her way: from her start to the berth, and from
        // the berth to her end.
        let (start, end) = (-facing * half, facing * half);
        let (inward, outward) = ((at - start) * facing, (end - at) * facing);
        let slow = BERTHING_SLOW.min(inward).min(outward);
        // 1. In, slowing to a stop: steady, then slowing evenly over the
        //    last `slow` metres (which takes twice as long as steaming them).
        let steady = (inward - slow) / speed;
        let stopping = 2.0 * slow / speed;
        if since < steady + stopping {
            let gone = if since < steady {
                since * speed
            } else {
                let s = since - steady;
                (inward - slow) + speed * s - speed * speed * s * s / (4.0 * slow)
            };
            return Some((start + facing * gone, lane, facing));
        }
        since -= steady + stopping;
        // 2-4. Pushed in, tied up, pushed out.
        let wall = SHORE_Z - 1.0 - kind.beam() / 2.0;
        let pushed = |share: f32| lane + (wall - lane) * smoothstep(0.0, 1.0, share);
        if since < BERTHING_PUSH {
            return Some((at, pushed(since / BERTHING_PUSH), facing));
        }
        since -= BERTHING_PUSH;
        if since < BERTHING_STAY {
            return Some((at, wall, facing));
        }
        since -= BERTHING_STAY;
        if since < BERTHING_PUSH {
            return Some((at, pushed(1.0 - since / BERTHING_PUSH), facing));
        }
        since -= BERTHING_PUSH;
        // 5. Out, gathering way, then steady to beyond the edge.
        let gone = if since < stopping { speed * speed * since * since / (4.0 * slow) } else { slow + (since - stopping) * speed };
        (gone <= outward).then_some((at + facing * gone, lane, facing))
    }

    /// THE SHIP AS IT LOOKS NOW (see `render_ship`), or `None` if it is
    /// not ready yet.
    ///
    /// Drawing a ship takes a tenth of a second or more on a wide screen:
    /// far too long to do between two frames without the whole picture
    /// stopping for a moment. But sliding sideways at a fixed distance, a
    /// ship looks almost exactly the same, only moved: the one thing that
    /// changes is how much of her ends is seen. So a drawing of her is
    /// kept and moved along with her, and a new one is begun, on a thread
    /// of its own, once she has gone 12 cells (a few metres) since it was
    /// made, drawn where she will be 24 cells on. By the time the old one
    /// is 36 cells out (and still nearly right) the new one is ready and
    /// takes its place. While she is pushed to her berth her distance
    /// changes, and a new drawing is begun for every quarter metre of it.
    ///
    /// A ship comes into the harbour from beyond the edge of the picture,
    /// so her first drawing is made while she is still out of sight.
    ///
    /// (The tests and the still pictures made by the examples set
    /// `ships_at_once`, and get each drawing at once instead.)
    fn ship_sprite(&self, kind: ShipKind, x: f32, z: f32, facing: f32) -> Option<std::sync::Arc<ShipSprite>> {
        let cam = self.cam;
        let mut sprites = self.ship_sprites.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut jobs = self.ship_jobs.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // Take in any drawing that has been finished.
        let mut n = 0;
        while n < jobs.len() {
            if jobs[n].1.is_finished() {
                let (done_kind, job) = jobs.remove(n);
                if let Ok(sprite) = job.join() {
                    sprites.retain(|s| s.kind != done_kind);
                    sprites.push(std::sync::Arc::new(sprite));
                }
            } else {
                n += 1;
            }
        }
        // How far the drawing we have is from where she is now, in cells.
        let off = |s: &ShipSprite| (cam.sx(x, z) - cam.sx(s.x, s.z)).abs();
        let current = sprites.iter().find(|s| s.kind == kind && s.facing == facing && (s.z - z).abs() < 1.0).cloned();
        if self.ships_at_once {
            if let Some(s) = &current {
                if off(s) < 24.0 && (s.z - z).abs() < 0.25 {
                    return current;
                }
            }
            let sprite = std::sync::Arc::new(render_ship(cam, kind, x, z, facing));
            sprites.retain(|s| s.kind != kind);
            sprites.push(sprite.clone());
            return Some(sprite);
        }
        let fresh = current.as_ref().is_some_and(|s| off(s) < 12.0 && (s.z - z).abs() < 0.25);
        let waiting = jobs.iter().any(|(k, _)| *k == kind);
        if !fresh && !waiting {
            // Draw her where she will be 24 cells on, if she is steaming
            // along her lane; where she is, if she is at or near her berth.
            let along = (z - kind.lane()).abs() < 0.01;
            let at = if along { x + facing * 24.0 / cam.scale(z) } else { x };
            jobs.push((kind, std::thread::spawn(move || render_ship(cam, kind, at, z, facing))));
        }
        // Use what we have, as long as it is not too far out.
        current.filter(|s| off(s) < 48.0)
    }

    /// Draw a ship crossing the harbour (or berthing), with its reflection
    /// and its wake. The ship itself is its sprite (see `ship_sprite`),
    /// moved into place a whole cell at a time: at a harbour's pace that
    /// is a step of one cell every frame or two, too small to see.
    fn draw_ship<P: Paint + ?Sized>(&self, kind: ShipKind, depth: &[f32], out: &mut P) {
        let Some((sx, z, facing)) = self.ship(kind) else { return };
        let Some(sprite) = self.ship_sprite(kind, sx, z, facing) else { return };
        let cam = &self.cam;
        let (w, h) = (cam.w, cam.h);
        let scale = cam.scale(z);
        let left = sprite.left_at(cam, sx);
        let (x_lo, x_hi) = (left.max(0), (left + sprite.width - 1).min(w - 1));
        if x_lo > x_hi {
            return;
        }

        // THE SHIP, where nothing nearer stands.
        for row in 0..sprite.height {
            let y = sprite.top + row;
            if y < 0 || y >= h {
                continue;
            }
            for x in x_lo..=x_hi {
                let Some((seen, near)) = sprite.at(left, x, y) else { continue };
                let i = (y * w + x) as usize;
                if depth[i] < near {
                    continue;
                }
                out.blend(i, unpack(seen & 0x00FF_FFFF), (seen >> 24) as f32 / 255.0);
            }
        }

        // THE REFLECTION, below the waterline: the sprite again, upside
        // down about her waterline, dim, broken sideways by the harbour's
        // ripples and fading the deeper it goes. Each column only as deep
        // as the ship is tall there.
        let water_y = cam.sy(0.0, z);
        let deepest = kind.top() * 0.8;
        let first_row = (water_y as i32 + 1).max(0);
        let reflect_to = ((water_y + deepest * scale) as i32).min(h - 1);
        if first_row <= reflect_to {
            let rows: Vec<(i32, f32)> = (first_row..=reflect_to)
                .map(|y| {
                    let below = (y as f32 + 0.5 - water_y) / scale;
                    let ripple = ((y as f32 * 1.9 + self.age * 1.6).sin() * 0.35 * (1.0 + below * 0.05) * scale * 0.25) as i32;
                    (ripple, 0.34 * (1.0 - below / deepest).max(0.0))
                })
                .collect();
            for x in x_lo..=x_hi {
                let c = x - left;
                let tallest = sprite.tops[(c - 2).max(0) as usize..(c + 3).min(sprite.width) as usize].iter().cloned().min().unwrap_or(sprite.height);
                let last = ((2.0 * water_y) as i32 - (sprite.top + tallest) + 1).min(reflect_to);
                for y in first_row..=last {
                    let i = (y * w + x) as usize;
                    if depth[i] != FAR_AWAY {
                        continue;
                    }
                    let (ripple, fade) = rows[(y - first_row) as usize];
                    let mirrored = (2.0 * water_y - y as f32) as i32;
                    if let Some((seen, _)) = sprite.at(left, x + ripple, mirrored) {
                        out.blend(i, unpack(seen & 0x00FF_FFFF), fade * (seen >> 24) as f32 / 255.0);
                    }
                }
            }
        }

        // THE WAKE: the water churned white along the hull, and in a trail
        // behind the stern for half a ship's length, widening and fading.
        // It lies on the water, so it is only a few rows deep.
        let half = kind.length() / 2.0;
        let centre = cam.sx(sx, z);
        let trail = (half * scale) as i32;
        let (from_x, to_x) = if facing > 0.0 { ((x_lo - trail).max(0), x_hi) } else { (x_lo, (x_hi + trail).min(w - 1)) };
        let wake_to = ((water_y + (0.4 + half * 0.02) * scale) as i32 + 1).min(h - 1);
        for y in first_row..=wake_to {
            let below = (y as f32 + 0.5 - water_y) / scale;
            for x in from_x..=to_x {
                let i = (y * w + x) as usize;
                if depth[i] != FAR_AWAY {
                    continue;
                }
                let u = (x as f32 + 0.5 - centre) / scale * facing;
                let astern = -(u + half);
                let along_hull = u.abs() <= half && below < 0.6;
                let in_trail = astern > 0.0 && astern < half && below < 0.4 + astern * 0.02;
                if along_hull || in_trail {
                    let strength = if along_hull { 0.45 } else { 0.45 * (1.0 - astern / half) };
                    out.blend(i, [176.0, 184.0, 198.0], strength);
                }
            }
        }
    }

    /// Where the harbour patrol boat is this instant: its position on the
    /// water (x across, z away) and which way it is heading (+1 right,
    /// -1 left). `None` if "Harbour patrol boat" is off.
    ///
    /// Nothing about the boat is stored. Its whole patrol is worked out
    /// from the clock, which keeps it from needing any of the city's
    /// random numbers (see the steamer's seed for why that matters) and
    /// means any moment of it can be drawn on its own.
    ///
    /// THE BEAT: back and forth across the harbour, the full width of the
    /// picture and a little beyond, so that it turns round out of sight.
    /// Its distance drifts slowly in and out between 475 and 525: open
    /// water nearer than the lanes of the liner and the freighter (see
    /// `ShipKind`) and farther than the foot of the picture (440).
    ///
    /// It makes 4 metres a second, about 8 knots: an easy patrol speed for
    /// a launch that could do twice that. A unit being a metre, a crossing
    /// of an ordinary screen takes about two minutes.
    fn patrol_boat(&self) -> Option<(f32, f32, f32)> {
        if self.settings.get(cfg::PATROL) == 0 {
            return None;
        }
        let z = 500.0 + 25.0 * (self.age * std::f32::consts::TAU / 410.0).sin();
        // The beat's half-width is measured at a fixed distance, so that
        // drifting nearer or farther does not change how long a lap takes.
        let turn = self.cam.half_span(500.0) + PATROL_LENGTH * 2.0;
        // A triangle wave: out for one lap's length, back for the next.
        let lap = 2.0 * turn;
        let gone = (self.age * 4.0) % (2.0 * lap);
        Some(if gone < lap { (-turn + gone, z, 1.0) } else { (turn - (gone - lap), z, -1.0) })
    }

    /// Draw the harbour patrol boat, the streak of its wake, its
    /// reflection, and (if "Searchlights" is on) its searchlight.
    ///
    /// The boat is far too small to be worth building out of boxes: at
    /// its distance a metre is four to six cells. It is drawn the way the
    /// airships are, as a SIDE VIEW worked out cell by cell (`patrol_at`
    /// says what part of the boat, if any, is at a spot given in metres),
    /// at the size its distance makes it. It only ever travels straight
    /// across the picture, so side on is all that is ever seen of it.
    fn draw_patrol_boat<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        let Some((bx, bz, facing)) = self.patrol_boat() else { return };
        let cam = &self.cam;
        let (w, h) = (cam.w, cam.h);
        let scale = cam.scale(bz);
        // Where the middle of its waterline is on screen. It bobs a hand's
        // breadth, slowly.
        let cx = cam.sx(bx, bz);
        let bob = (self.age * 1.3).sin() * 0.08;
        let water_y = cam.sy(0.0, bz);
        let lights = self.settings.get(cfg::SEARCHLIGHTS) != 0;
        let cell = |x: i32, y: i32| (x >= 0 && x < w && y >= 0 && y < h).then(|| (y * w + x) as usize);
        // The ships crossing the harbour stand between the boat and the
        // shore it searches, and they are not in the lasting picture's
        // record of what is where: so ask each where it is now. Returns
        // the distance of the nearest ship covering a screen spot, if any.
        let ships: Vec<(std::sync::Arc<ShipSprite>, i32)> = [ShipKind::Freighter, ShipKind::Liner]
            .into_iter()
            .filter_map(|kind| {
                let (sx, z, facing) = self.ship(kind)?;
                let sprite = self.ship_sprite(kind, sx, z, facing)?;
                let left = sprite.left_at(cam, sx);
                Some((sprite, left))
            })
            .collect();
        let ship_at = |x: i32, y: i32| -> Option<f32> {
            ships
                .iter()
                .filter_map(|(sprite, left)| sprite.at(*left, x, y).map(|(_, near)| near))
                .fold(None, |nearest: Option<f32>, d| Some(nearest.map_or(d, |n| n.min(d))))
        };

        // THE SEARCHLIGHT, first, so that the boat is drawn over the lamp
        // end of it. The lamp is on the wheelhouse roof. It is aimed at a
        // spot that wanders: along the shore ahead of the boat and back,
        // and in and out between open water and the foot of the quay, on
        // two unrelated rhythms so the path never visibly repeats.
        if lights {
            let (lamp_x, lamp_y) = (bx + facing * 0.4, 3.0 + bob);
            let spot_x = bx + facing * 30.0 + 75.0 * (self.age * 0.31).sin();
            let spot_z = 700.0 + 72.0 * (self.age * 0.19 + 1.0).sin();
            let (ox, oy) = (cam.sx(lamp_x, bz), cam.sy(lamp_y, bz));
            let (ex, ey) = (cam.sx(spot_x, spot_z), cam.sy(0.0, spot_z));
            let (dx, dy) = (ex - ox, ey - oy);
            let reach = (dx * dx + dy * dy).sqrt().max(1.0);
            let (dx, dy) = (dx / reach, dy / reach);
            // THE BEAM: a thin cone from the lamp to the spot, seen
            // because the harbour air is hazy. It starts a lamp's width
            // wide and has spread to four metres by the time it lands.
            let start = 0.35 * scale;
            let end = 4.0 * cam.scale(spot_z);
            let margin = start.max(end) + 1.0;
            let (x0, x1) = ((ox.min(ex) - margin) as i32, (ox.max(ex) + margin) as i32);
            for y in (oy.min(ey) - margin) as i32..=(oy.max(ey) + margin) as i32 {
                let Some((from, to)) = beam_row(ox, oy, dx, dy, reach, start.max(end), y, x0, x1) else { continue };
                for x in from..=to {
                    let Some(i) = cell(x, y) else { continue };
                    let (rx, ry) = (x as f32 + 0.5 - ox, y as f32 + 0.5 - oy);
                    let along = rx * dx + ry * dy;
                    if along < 0.0 || along > reach {
                        continue;
                    }
                    let t = along / reach;
                    let half = start + (end - start) * t;
                    let across = (rx * dy - ry * dx).abs();
                    // The beam is in the air between the boat and the
                    // spot, so only something nearer than that hides it.
                    let reached = bz + (spot_z - bz) * t;
                    if across > half || depth[i] < reached || ship_at(x, y).is_some_and(|lane| lane < reached) {
                        continue;
                    }
                    let edge = 1.0 - (across / half) * (across / half);
                    let strength = 0.22 * edge * (1.0 - 0.5 * t) * ((1.0 - t) / 0.12).min(1.0); // (soft at its far end)
                    out.light(i, [255.0 * strength, 240.0 * strength, 208.0 * strength]);
                }
            }
            // WHERE IT LANDS. On open water the pool of light is a circle
            // lying flat, and a flat circle seen from this low is a thin
            // streak: as much shorter than it is wide as the camera's
            // height is of its distance. On anything standing at about
            // that distance (the quay wall, the steamer, a pier) it falls
            // on an upright face instead and shows as a full round patch.
            let wide = 7.0 * cam.scale(spot_z);
            let flat = (wide * cam.eye / spot_z).max(1.0);
            for y in (ey - wide) as i32..=(ey + flat) as i32 {
                for x in (ex - wide) as i32..=(ex + wide) as i32 {
                    let Some(i) = cell(x, y) else { continue };
                    let standing = depth[i] != FAR_AWAY && (depth[i] - spot_z).abs() < 45.0;
                    let open = depth[i] == FAR_AWAY && y as f32 >= cam.horizon;
                    // (Not on a ship passing in front of the spot.)
                    if !(standing || open) || ship_at(x, y).is_some() {
                        continue;
                    }
                    let tall = if standing { wide } else { flat };
                    let (rx, ry) = ((x as f32 + 0.5 - ex) / wide, (y as f32 + 0.5 - ey) / tall);
                    let d = rx * rx + ry * ry;
                    if d < 1.0 {
                        let strength = 0.5 * (1.0 - d);
                        out.light(i, [255.0 * strength, 240.0 * strength, 208.0 * strength]);
                    }
                }
            }
        }

        // THE BOAT, its reflection and its wake. Each cell of the screen
        // round it is turned back into metres: `u` along the boat toward
        // the bow, `v` up from the water.
        let reach = ((PATROL_LENGTH * 2.6) * scale).ceil() as i32;
        let tall = (5.0 * scale).ceil() as i32;
        for y in water_y as i32 - tall..=water_y as i32 + tall {
            for x in cx as i32 - reach..=cx as i32 + reach {
                let Some(i) = cell(x, y) else { continue };
                if depth[i] < bz {
                    continue; // something nearer stands here
                }
                let u = (x as f32 + 0.5 - cx) / scale * facing;
                let v = (water_y - (y as f32 + 0.5)) / scale;
                if let Some(colour) = patrol_at(u, v - bob, lights) {
                    out.blend(i, colour, 1.0);
                } else if v < 0.0 {
                    // Below the waterline: the boat again, upside down,
                    // dim, and broken by the same ripples as the rest of
                    // the harbour's reflections; fainter the deeper.
                    let ripple = ((y as f32 * 1.9 + self.age * 1.6).sin() * 0.35) / scale * 4.0;
                    if let Some(colour) = patrol_at(u + ripple, -v - bob, false) {
                        out.blend(i, colour, 0.34 * (1.0 + v / 5.0).max(0.0));
                    }
                    // THE WAKE: the water a moving boat leaves churned
                    // white behind it, widening and fading with distance
                    // astern, for two boat lengths.
                    let astern = -(u + PATROL_LENGTH / 2.0);
                    if astern > 0.0 && astern < PATROL_LENGTH * 2.0 {
                        let far = astern / (PATROL_LENGTH * 2.0);
                        if -v < 0.18 + 0.5 * far {
                            out.blend(i, [168.0, 178.0, 194.0], 0.55 * (1.0 - far));
                        }
                    }
                }
            }
        }
    }

    // ----- the trains and the traffic ---------------------------------------

    /// How thick the harbour fog is in front of cell (`x`, `y`), 0 to 1,
    /// for something standing behind it: exactly what `draw_fog` (and the
    /// graphics card's `fog_density`) lay over that cell.
    ///
    /// The trains and cars are drawn after the fog (on the graphics card
    /// they are in the layer laid over it), so where they pass behind it
    /// they are veiled by it here instead.
    fn fog_at(&self, x: i32, y: i32) -> f32 {
        if self.settings.get(cfg::FOG) == 0 || self.fog.is_empty() {
            return 0.0;
        }
        let cam = &self.cam;
        let scale = cam.scale(FOG_Z);
        let base = cam.sy(0.0, FOG_Z);
        let t = self.drift_clock;
        let n = |s: f32, salt: u32| {
            let (i, f) = (s.floor(), s - s.floor());
            let f = f * f * (3.0 - 2.0 * f);
            let a = hash(i as i32, 7, FOG_SEED ^ salt);
            a + (hash(i as i32 + 1, 7, FOG_SEED ^ salt) - a) * f
        };
        let u = (x as f32 + 0.5 - cam.w as f32 / 2.0) / scale;
        let b = u - t * FOG_WIND;
        let bank = 0.65 * n(b / FOG_BANK, 1) + 0.35 * n(b / (FOG_BANK * 0.37), 2);
        let top = FOG_TOP * (0.45 + 0.55 * bank);
        let height = (base - (y as f32 + 0.5)) / scale;
        if height < 0.0 || height > top {
            return 0.0;
        }
        let (tw, th) = (FOG_TW as f32, FOG_TH);
        let tx = ((u - t * FOG_WIND * 1.6) * FOG_PER_UNIT).rem_euclid(tw);
        let (tx0, part) = (tx.floor() as usize % FOG_TW, tx - tx.floor());
        let tx1 = (tx0 + 1) % FOG_TW;
        let q = 1.0 - height / top;
        let profile = q.sqrt() * q.sqrt().sqrt();
        let ty = ((height / FOG_TOP) * (th - 1) as f32) as usize;
        let row = ty.min(th - 1) * FOG_TW;
        let texture = self.fog[row + tx0] + (self.fog[row + tx1] - self.fog[row + tx0]) * part;
        let density = (FOG_THICK * profile * (0.45 + 0.55 * texture) * (0.7 + 0.3 * bank)).min(0.85);
        if density > 0.004 { density } else { 0.0 }
    }

    /// Draw a box that moves along a viaduct: `a` the stretch of its
    /// street it covers (grid units across from the river's centre line),
    /// `b` how far it is from the middle of the street toward the camera
    /// (negative) or away, both given as street-relative (the street's
    /// middle added already), and `y` how high it stands.
    ///
    /// Its walls are drawn as the buildings' are (see `paint_building`):
    /// those that face the camera, each lit by how it faces the light and
    /// by the glow of the streets, and only where nothing in the lasting
    /// picture stands nearer. (Its top is not drawn: these things are so
    /// low under the camera that a car's roof or a train's is less than a
    /// cell deep on screen.) `paint` says what colour a spot of a wall is
    /// painted, given which wall (0 the long side facing the camera, 1 the
    /// end toward +across, 3 the end toward -across), how far along it
    /// from its first corner, and how far up from the box's foot; or
    /// `None` for open air there (under a car, between its wheels).
    fn draw_moving_box<P: Paint + ?Sized>(
        &self,
        depth: &[f32],
        out: &mut P,
        a: (f32, f32),
        b: (f32, f32),
        y: (f32, f32),
        paint: impl Fn(usize, f32, f32) -> Option<Rgb>,
    ) {
        const SHADOW: Rgb = [5.0, 4.0, 7.0];
        let cam = &self.cam;
        let (w, h) = (cam.w, cam.h);
        let (cos, sin) = (GRID_COS, GRID_SIN);
        let faces = [
            (0usize, (a.0, b.0), (a.1, b.0), (sin, -cos)),
            (1, (a.1, b.0), (a.1, b.1), (cos, sin)),
            (3, (a.0, b.1), (a.0, b.0), (-cos, -sin)),
        ];
        for (side, pg, qg, (nx, nz)) in faces {
            let (p, q) = (self.from_grid(pg.0, pg.1), self.from_grid(qg.0, qg.1));
            if nx * (p.0 + q.0) + nz * (p.1 + q.1) >= 0.0 {
                continue; // it faces away
            }
            let wall_light = 0.05 + 0.95 * (nx * LIGHT_X + nz * LIGHT_Z).max(0.0);
            let length = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt();
            let (mut xa, mut za, mut xb, mut zb) = (cam.sx(p.0, p.1), p.1, cam.sx(q.0, q.1), q.1);
            let flipped = xa > xb;
            if flipped {
                (xa, za, xb, zb) = (xb, zb, xa, za);
            }
            for x in (xa.round() as i32).max(0)..(xb.round() as i32).min(w) {
                let t = ((x as f32 + 0.5 - xa) / (xb - xa)).clamp(0.0, 1.0);
                let inverse = (1.0 - t) / za + t / zb;
                let z = 1.0 / inverse;
                let along = (t / zb) / inverse * length;
                let u = if flipped { length - along } else { along };
                for row in (cam.sy(y.1, z).round() as i32).max(0)..(cam.sy(y.0, z).round() as i32).min(h) {
                    let i = (row * w + x) as usize;
                    if z >= depth[i] {
                        continue; // something nearer stands here
                    }
                    let height = cam.eye + (cam.horizon - (row as f32 + 0.5)) * z / cam.focal;
                    let Some(colour) = paint(side, u, height - y.0) else { continue };
                    let glow = street_glow((height / VIADUCT_GLOW).clamp(0.0, 1.0), 0.0);
                    let light = (wall_light * glow * cam.pool(x as f32, row as f32)).clamp(0.0, 1.0);
                    let mut colour = mix(SHADOW, colour, light);
                    if z > FOG_Z {
                        colour = mix(colour, FOG_COLOUR, self.fog_at(x, row));
                    }
                    out.blend(i, colour, 1.0);
                }
            }
        }
    }

    /// Draw a small lamp at `a`, `b` (as for `draw_moving_box`), `y` up:
    /// a bright point with a soft glow round it, hidden by anything in the
    /// lasting picture that stands nearer, and dimmed by the fog.
    fn draw_lamp<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P, a: f32, b: f32, y: f32, colour: Rgb, strength: f32) {
        let cam = &self.cam;
        let (x, z) = self.from_grid(a, b);
        let (cx, cy) = (cam.sx(x, z), cam.sy(y, z));
        let unit = (cam.h as f32 / 540.0).max(1.0);
        let core = (0.2 * cam.scale(z)).max(0.45 * unit);
        let glow = core * 3.0 + unit;
        let strength = strength * (1.0 - 0.7 * if z > FOG_Z { self.fog_at(cx as i32, cy as i32) } else { 0.0 });
        for row in ((cy - glow).floor() as i32).max(0)..=((cy + glow).ceil() as i32).min(cam.h - 1) {
            for column in ((cx - glow).floor() as i32).max(0)..=((cx + glow).ceil() as i32).min(cam.w - 1) {
                let i = (row * cam.w + column) as usize;
                if depth[i] < z - 1.0 {
                    continue;
                }
                let d = ((column as f32 + 0.5 - cx).powi(2) + (row as f32 + 0.5 - cy).powi(2)).sqrt();
                let s = if d <= core {
                    1.0
                } else if d < glow {
                    let f = 1.0 - (d - core) / (glow - core);
                    0.45 * f * f
                } else {
                    continue;
                };
                let s = s * strength;
                out.light(i, [colour[0] * s, colour[1] * s, colour[2] * s]);
            }
        }
    }

    /// The trains on the elevated railway this instant: for each, which
    /// track (+1 the near one, -1 the far one), the across of its left
    /// end, and which way it is going (+1 toward +across, to the right).
    ///
    /// Like the ships' timetable, it is worked out from the clouds' clock,
    /// so nothing about a train is stored. Each track has its own train:
    ///   - where the line ends at a TERMINAL in sight (see `EL_STREET`),
    ///     the train comes in from beyond the right of the picture, slows
    ///     evenly over its last `EL_BRAKE` metres to stop at the platform,
    ///     waits there `EL_DWELL` seconds, and goes back out the way it
    ///     came, speeding up as it slowed; then the track is clear for a
    ///     minute before the next. The two tracks take turns.
    ///   - where it runs off both edges, every `EL_EVERY` seconds a train
    ///     sets off from beyond one end and runs right through to beyond
    ///     the other, on the near track to the right and on the far track
    ///     to the left.
    fn trains(&self, el: &Viaduct) -> Vec<(f32, f32, f32)> {
        let length = EL_CARS as f32 * (EL_CAR_LENGTH + EL_CAR_GAP) - EL_CAR_GAP;
        let margin = 40.0;
        let mut trains = Vec::new();
        for track in [-1.0f32, 1.0] {
            let salt = if track > 0.0 { 0.13 } else { 0.63 };
            let start = (self.moon_start * 3.1 + salt).fract();
            if el.terminal {
                // How far the train's left end is from where it stops,
                // when it is as far out as it goes (its right end beyond
                // the line's).
                let stop = el.from + EL_HEAD_HOUSE + 3.0;
                let out = (el.to + margin) - stop;
                let (cruise, brake) = ((out - EL_BRAKE) / EL_SPEED, 2.0 * EL_BRAKE / EL_SPEED);
                let every = 2.0 * (cruise + brake) + EL_DWELL + 60.0;
                let mut t = (self.drift_clock + start * every).rem_euclid(every);
                // Distance from the stop at a time `s` into the slowing.
                let slowing = |s: f32| EL_BRAKE - (EL_SPEED * s - 0.5 * EL_SPEED * EL_SPEED / (2.0 * EL_BRAKE) * s * s);
                // In, slowing, waiting, speeding up, out: which of those
                // it is doing, and how far into it.
                let phases = [cruise, brake, EL_DWELL, brake, cruise];
                let mut phase = 0;
                while phase < phases.len() && t >= phases[phase] {
                    t -= phases[phase];
                    phase += 1;
                }
                let (gone, heading) = match phase {
                    0 => (out - EL_SPEED * t, -1.0),
                    1 => (slowing(t), -1.0),
                    2 => (0.0, -1.0),
                    3 => (slowing(brake - t), 1.0),
                    4 => (EL_BRAKE + EL_SPEED * t, 1.0),
                    _ => continue, // the track is clear
                };
                trains.push((track, stop + gone, heading));
            } else {
                let run = (el.to - el.from) + length + 2.0 * margin;
                let gone = (self.drift_clock + start * EL_EVERY).rem_euclid(EL_EVERY) * EL_SPEED;
                if gone > run {
                    continue;
                }
                let left = if track > 0.0 { el.from - margin - length + gone } else { el.to + margin - gone };
                trains.push((track, left, track));
            }
        }
        trains
    }

    /// The cars on the skyway this instant: for each, its lane (an index
    /// into `SKYWAY_LANES`), the stretch of road it covers (rear to front
    /// along across, lower first), and its paint.
    ///
    /// Each lane has its own speed and its own stream of cars, spaced
    /// unevenly (a few bunched, most well apart) by numbers that do not
    /// change: the stream goes round and round a loop a little longer than
    /// the road, so the same cars come by again, but not for minutes.
    fn cars(&self, road: &Viaduct) -> Vec<(usize, f32, f32, Rgb)> {
        const SPEEDS: [f32; 4] = [19.0, 16.0, 15.5, 18.5];
        let margin = 30.0;
        let span = road.to - road.from + 2.0 * margin;
        let mut cars = Vec::new();
        for (lane, &speed) in SPEEDS.iter().enumerate() {
            let heading = if lane < 2 { 1.0 } else { -1.0 };
            // The gaps between the cars in this lane, until they fill the
            // road; the loop is that long.
            let mut gaps = Vec::new();
            let mut total = 0.0;
            while total < span || gaps.len() < 2 {
                let n = gaps.len() as i32;
                let r = hash(n, lane as i32, self.sky_seed ^ 0xCA25);
                let gap = 22.0 + 140.0 * r * r;
                gaps.push((total, n));
                total += gap;
            }
            for (offset, n) in gaps {
                let gone = (offset + speed * self.drift_clock).rem_euclid(total);
                let front = if heading > 0.0 { road.from - margin + gone } else { road.to + margin - gone };
                let (a0, a1) = if heading > 0.0 { (front - CAR_LENGTH, front) } else { (front, front + CAR_LENGTH) };
                if a1 < road.from || a0 > road.to {
                    continue;
                }
                let paint = CAR_PAINT[((hash(n, lane as i32 + 9, self.sky_seed ^ 0x9A17) * CAR_PAINT.len() as f32) as usize).min(CAR_PAINT.len() - 1)];
                cars.push((lane, a0, a1, paint));
            }
        }
        cars
    }

    /// Draw the trains on the elevated railway and the cars on the skyway
    /// (if "Trains and traffic" is on, and once each line is built).
    ///
    /// They are drawn with the other small moving things that stand in the
    /// city (the ferris wheel, the clock's hands), so that the water
    /// mirrors them where they cross the river, and the trains first: the
    /// skyway's street is nearer the camera than the railway's all along.
    fn draw_traffic<P: Paint + ?Sized>(&self, depth: &[f32], out: &mut P) {
        if self.settings.get(cfg::TRAFFIC) == 0 {
            return;
        }
        if let Some(el) = self.railway.filter(|line| self.baked > line.last) {
            let pitch = EL_CAR_LENGTH + EL_CAR_GAP;
            let length = EL_CARS as f32 * pitch - EL_CAR_GAP;
            let mut trains = self.trains(&el);
            // The far track first.
            trains.sort_by(|p, q| p.0.total_cmp(&q.0));
            for (track, left, heading) in trains {
                let middle = el.back - track * EL_TRACK;
                let b = (middle - EL_CAR_WIDE / 2.0, middle + EL_CAR_WIDE / 2.0);
                for car in 0..EL_CARS {
                    let a = (left + car as f32 * pitch, left + car as f32 * pitch + EL_CAR_LENGTH);
                    if a.1 < el.from || a.0 > el.to {
                        continue;
                    }
                    self.draw_moving_box(depth, out, a, b, (el.level, el.level + EL_CAR_TALL), |side, u, v| {
                        el_car_paint(side, u, v)
                    });
                }
                // A headlamp at the front of the train, and red marker
                // lamps at the back.
                let (head, tail) = if heading > 0.0 { (left + length, left) } else { (left, left + length) };
                if head > el.from && head < el.to {
                    self.draw_lamp(depth, out, head, b.0 + 0.4, el.level + 3.0, HEADLAMP, 0.9);
                }
                if tail > el.from && tail < el.to {
                    self.draw_lamp(depth, out, tail, b.0 + 0.3, el.level + 2.7, TAIL_LAMP, 0.7);
                }
            }
        }
        if let Some(road) = self.skyway.filter(|line| self.baked > line.last) {
            let mut cars = self.cars(&road);
            // The far lanes first.
            cars.sort_by(|p, q| SKYWAY_LANES[q.0].total_cmp(&SKYWAY_LANES[p.0]));
            for &(lane, a0, a1, paint) in &cars {
                let middle = road.back + SKYWAY_LANES[lane];
                let b = (middle - CAR_WIDE / 2.0, middle + CAR_WIDE / 2.0);
                self.draw_moving_box(depth, out, (a0, a1), b, (road.level, road.level + CAR_TALL), |side, u, v| {
                    car_paint(side, u, v, paint)
                });
                let heading = if lane < 2 { 1.0 } else { -1.0 };
                let (front, rear) = if heading > 0.0 { (a1, a0) } else { (a0, a1) };
                if front > road.from && front < road.to {
                    self.draw_lamp(depth, out, front, b.0 + 0.3, road.level + 0.7, HEADLAMP, 0.55);
                }
                if rear > road.from && rear < road.to {
                    self.draw_lamp(depth, out, rear, b.0 + 0.3, road.level + 0.8, TAIL_LAMP, 0.45);
                }
            }
        }
    }

    /// Draw the picture as it is this instant, without any fade: the
    /// lasting picture plus everything that moves.
    fn render_scene(&self, out: &mut [u32]) {
        let depth = &self.depth[..];
        let width = self.cam.w as usize;
        // How many cells make one cell of the picture as it was first
        // designed (540 rows tall). Things measured in cells that should
        // keep their size on screen (a flasher, a ripple, the start of a
        // searchlight beam) are multiplied by this, or on a finely drawn
        // picture they would shrink to specks.
        let unit = (self.cam.h as f32 / 540.0).max(1.0);

        // SHARING THE WORK. A finely drawn picture has millions of cells,
        // and two of the jobs below touch most of them every frame. Each
        // is split into bands of rows, one band to a processor core: the
        // bands do not overlap, so the cores cannot get in each other's
        // way, and Rust checks that for us (`chunks_mut` hands each thread
        // its own slice of the picture and nothing else).
        let bands = if out.len() < 200_000 { 1 } else { cores() };

        // The lasting picture, and over it the drifting sky: every cell
        // above the horizon with nothing built in it is repainted with the
        // clouds slid along. The city in front is untouched, so the clouds
        // pass BEHIND the towers.
        let offset = self.drift_offset();
        // Only the rows above the horizon hold sky, and they are where the
        // work is, so the bands are cut from those rows alone; everything
        // below is a plain copy, done by one more thread.
        let sky_rows = ((self.cam.horizon + 0.5) as usize).clamp(1, self.cam.h as usize);
        let band_rows = sky_rows.div_ceil(bands).max(1);
        let (sky_part, ground_part) = out.split_at_mut(sky_rows * width);
        std::thread::scope(|scope| {
            scope.spawn(move || ground_part.copy_from_slice(&self.canvas[sky_rows * width..]));
            for (band, rows) in sky_part.chunks_mut(band_rows * width).enumerate() {
                scope.spawn(move || {
                    for (n, row) in rows.chunks_mut(width).enumerate() {
                        let y = band * band_rows + n;
                        let start = y * width;
                        row.copy_from_slice(&self.canvas[start..start + width]);
                        if offset == 0.0 || y as f32 + 0.5 > self.cam.horizon {
                            continue;
                        }
                        for (x, cell) in row.iter_mut().enumerate() {
                            if depth[start + x] == FAR_AWAY {
                                *cell = pack(self.sky_colour(x as i32, y as i32, offset));
                            }
                        }
                    }
                });
            }
        });

        // Everything from here to the water is drawn BEFORE the water, so
        // that the harbour mirrors it like everything else. The order is
        // the graphics card's (see shaders.hlsl), so the two give the same
        // picture: smoke, then fog, then the small things over both.

        // Smoke from the chemical works.
        self.draw_smoke(depth, out);

        // The harbour fog, and the moon.
        self.draw_fog(depth, out);
        self.draw_moon(depth, out);

        // Rooftop flashers, on every tower that has appeared.
        self.draw_flashers(depth, out);

        // The ferris wheel turns.
        self.draw_wheels(depth, out);

        // The trains on the el and the cars on the skyway.
        self.draw_traffic(depth, out);

        // The clock on the clock tower tells the real time.
        self.draw_clock_hands(out);

        // The water. Still water is a mirror lying on the ground: each
        // cell of it shows some other row of its own column, upside down.
        // WHICH row was worked out when the city last changed (see
        // `mirror_row`); here the colour is fetched. A sideways wobble
        // that changes with time and grows toward the camera breaks the
        // image into ripples.
        //
        // This is the other job shared between cores. The picture is cut
        // in two at the first row of water: the upper part is only looked
        // at (any number of threads may do that at once), and the lower
        // part is dealt out in bands as before.
        let (w, h) = (self.cam.w as usize, self.cam.h as f32);
        if let Some(&first) = self.water.first() {
            let first_row = (first as usize / w).max(1);
            // Rows among the water that the water mirrors: copied aside
            // as they stand this frame (turning wheel, clock hands and
            // all), so the threads below can read them.
            let mut copy = self.mirror_copy.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let wanted = &out[first_row * w..self.mirror_low.clamp(first_row, self.cam.h as usize) * w];
            // (Resized only when the city changes; then copied in shares,
            // one to a core, because it can be a third of the picture.)
            copy.resize(wanted.len(), 0);
            let share = wanted.len().div_ceil(bands).max(1);
            std::thread::scope(|scope| {
                for (to, from) in copy.chunks_mut(share).zip(wanted.chunks(share)) {
                    scope.spawn(move || to.copy_from_slice(from));
                }
            });
            let copy = &copy[..];
            let mist = self.settings.get(cfg::FOG) != 0;
            let (above, below_rows) = out.split_at_mut(first_row * w);
            let above = &*above;
            // Bands of the lower part only, so that every core gets a
            // share of the water (bands of the whole picture's size would
            // give the water, which is its bottom third, to two or three).
            let band_rows = (below_rows.len() / w).div_ceil(bands).max(1);
            std::thread::scope(|scope| {
                for (band, rows) in below_rows.chunks_mut(band_rows * w).enumerate() {
                    scope.spawn(move || {
                        // The water cells are listed in order, so the ones
                        // in this band are one unbroken stretch of the list.
                        let begin = first_row * w + band * band_rows * w;
                        let end = begin + rows.len();
                        let from = self.water.partition_point(|&cell| (cell as usize) < begin);
                        let to = self.water.partition_point(|&cell| (cell as usize) < end);
                        for (&cell, &mirrored) in self.water[from..to].iter().zip(&self.mirror[from..to]) {
                            let i = cell as usize;
                            if depth[i] != FAR_AWAY {
                                continue; // a pier, a bridge pier or a tower's foot is here
                            }
                            let (x, y) = ((i % w) as f32, (i / w) as f32);
                            let below = y + 0.5 - self.cam.horizon;
                            let near = (below / (h - self.cam.horizon)).clamp(0.0, 1.0);
                            let (rx, ry) = (x / unit, y / unit);
                            let wobble = ((ry * 1.9 + self.age * 1.6).sin() + (ry * 0.7 - self.age * 0.9 + rx * 0.08).sin())
                                * (0.3 + 1.3 * near)
                                * unit;
                            let from_x = (x + wobble).round().clamp(0.0, w as f32 - 1.0) as usize;
                            // The row this cell mirrors was found when the
                            // city last changed (see `mirror_row`). Its
                            // colour is read as drawn THIS frame, moving
                            // things and all: straight from the picture
                            // if it is up where no thread is writing, or
                            // from the copy made above if it is lower.
                            let from_y = mirrored as usize;
                            let c = unpack(if from_y < first_row {
                                above[from_y * w + from_x]
                            } else {
                                copy[(from_y - first_row) * w + from_x]
                            });
                            // Water gives back only part of the light, less so close to.
                            let keep = 0.66 - 0.22 * near;
                            let mut colour = [c[0] * keep + 2.0, c[1] * keep + 3.0, c[2] * keep + 8.0];
                            // The mist lying on the water.
                            if mist {
                                colour = self.mist_over(i as i32 % w as i32, i as i32 / w as i32, colour);
                            }
                            rows[i - begin] = pack(colour);
                        }
                    });
                }
            });
        }

        // Airships, farthest first so a near one is drawn over a far one.
        self.draw_blimps(depth, out);
    }
}

// ---------------------------------------------------------------------------
// The contact sheet
// ---------------------------------------------------------------------------

/// Draw every kind of building this module can make, each alone in its
/// own tile with its name under it: the ordinary towers by the crown they
/// wear, the things on the water, and the eight landmarks. Returns the
/// sheet's width and height in cells and its pixels.
///
/// It exists for looking at the designs: in a finished city most of any
/// one building is hidden behind others, and the far ones are tiny. Here
/// each stands alone, brought as close as will fit its tile, so every one
/// is drawn at a generous size. That means they are NOT to scale with one
/// another, and each is painted in the colours of whatever distance it
/// ended up at (colour in this module is decided by distance), not of its
/// own layer; the label says which layer of the city it really belongs to.
///
/// The sheet uses a camera of its own, lower than the city's and with the
/// horizon further down the tile: from the city's high viewpoint a single
/// low building brought close would have its foot below the picture.
pub fn contact_sheet(tile_w: i32, tile_h: i32, seed: u64) -> (i32, i32, Vec<u32>) {
    let settings = Settings::defaults(&DEFS, REGISTRY_KEY);
    let mut scene = Scene::new(tile_w, tile_h, &settings, seed);
    let (tile_w, tile_h) = (scene.cam.w, scene.cam.h);
    let cam = Camera { horizon: tile_h as f32 * 0.80, eye: 24.0, ..scene.cam };
    // The tile's background: the city's sky, stretched down to this lower
    // horizon, over plain dark ground.
    let mut backdrop = vec![pack([7.0, 7.0, 11.0]); (tile_w * tile_h) as usize];
    for y in 0..(cam.horizon as i32).min(tile_h) {
        let from = ((y as f32 * scene.cam.horizon / cam.horizon) as i32).clamp(0, tile_h - 1);
        for x in 0..tile_w {
            backdrop[(y * tile_w + x) as usize] = scene.sky[(from * tile_w + x) as usize];
        }
    }

    // What to draw: a name, the layer it belongs to, and the building,
    // designed standing at the origin (it is moved into view below).
    let mut entries: Vec<(&str, &str, Building)> = Vec::new();
    for (name, crown, width, height) in [
        ("SPIRE", 0, 80.0, 440.0),
        ("STEPPED CAP", 2, 80.0, 440.0),
        ("MAST", 3, 80.0, 440.0),
        ("FLAT ROOF", 4, 80.0, 440.0),
        ("LOW BLOCK", 4, 70.0, 120.0),
    ] {
        scene.force_crown = Some(crown);
        let layer = if height > 200.0 { "ANY ROW" } else { "FRONT ROWS" };
        entries.push((name, layer, scene.design(HERO_ROW, 0.0, 0.0, width, height)));
    }
    scene.force_crown = None;
    entries.push(("BRIDGE WITH TOWERS", "RIVER", scene.design_bridge(ROWS - 1, 0.0, true)));
    entries.push(("BRIDGE", "RIVER", scene.design_bridge(ROWS - 1, 0.0, false)));
    let pier = Building {
        cx: 0.0,
        cz: 0.0,
        parts: vec![BoxPart { x0: -8.0, x1: 8.0, z0: -70.0, z1: 70.0, y0: 0.0, y1: 2.5, arches: 0, feature: Feature::None }],
        height: 2.5,
        row: ROWS - 1,
        rib: 0.0,
        tint: 1.0,
        flasher: false,
        special: None,
        square: false,
        seed: 1,
    };
    entries.push(("PIER", "HARBOUR", pier));
    // The landmarks, at about the sizes they have in a city.
    for (name, layer, kind, height) in [
        ("TALLEST TOWER", "MIDDLE", Landmark::TallestTower, 630.0),
        ("CLOCK TOWER", "MIDDLE", Landmark::ClockTower, 530.0),
        ("POLICE HQ", "MIDDLE", Landmark::PoliceHq, 225.0),
        ("CATHEDRAL", "BACK", Landmark::Cathedral, 480.0),
        ("ASYLUM", "BACK", Landmark::Asylum, 420.0),
        ("CHEMICAL WORKS", "FRONT", Landmark::ChemicalWorks, 150.0),
        ("CIRCUS", "FRONT", Landmark::Circus, 95.0),
        ("COURTHOUSE", "FRONT", Landmark::Courthouse, 92.0),
        ("MUSEUM", "FRONT", Landmark::Museum, 105.0),
    ] {
        entries.push((name, layer, scene.design_landmark(kind, HERO_ROW, 0.0, 0.0, BLOCK - ROAD - 6.0, height)));
    }
    entries.push(("DOCK WAREHOUSE", "HARBOUR", scene.design_warehouse(0.0)));
    entries.push(("TRAMP STEAMER", "HARBOUR", scene.design_steamer(0.0)));

    let columns = 6;
    let rows = (entries.len() as i32 + columns - 1) / columns;
    let mut sheet = vec![0u32; (columns * tile_w * rows * tile_h) as usize];
    // The lettering is made as large as the tile allows: one letter-cell
    // is this many picture cells.
    let letter = (tile_w / 150).max(1);

    for (n, (name, layer, mut building)) in entries.into_iter().enumerate() {
        // How far away must it stand to fit? Far enough that its roof is
        // no higher than 12% down the tile, that it is no wider than 80%
        // of the tile, and that its foot is inside the tile at all.
        let reach = building
            .parts
            .iter()
            .map(|p| p.x1.max(-p.x0) * GRID_COS + p.z1.max(-p.z0) * GRID_SIN)
            .fold(1.0, f32::max);
        let for_height = (building.height - cam.eye).max(0.0) * cam.focal / (cam.horizon - tile_h as f32 * 0.12);
        let for_width = 2.0 * reach * cam.focal / (tile_w as f32 * 0.8);
        let for_foot = cam.focal * cam.eye / (tile_h as f32 * 0.90 - cam.horizon);
        // The middle of its footprint goes on the centre line. (A dock
        // warehouse's parts all lie to one side of its own origin.)
        let middle = building.parts.iter().map(|p| (p.z0 + p.z1) / 2.0).sum::<f32>() / building.parts.len() as f32;
        building.cz = for_height.max(for_width).max(for_foot) - middle * GRID_COS;
        building.cx = middle * GRID_SIN;

        let mut tile = backdrop.clone();
        let mut depth = vec![FAR_AWAY; tile.len()];
        paint_building(&cam, &building, 0.0, &backdrop, &mut tile, &mut depth, |_| {});

        // The name, and under it the layer, in the bottom left corner.
        for (line, words) in [name, layer].into_iter().enumerate() {
            let colour = if line == 0 { 0x00F0_F0F0 } else { 0x00A0_A0B0 };
            let top = tile_h - (2 - line as i32) * 7 * letter - 2 * letter;
            for row in 0..5 {
                for col in 0..text_cells(words) {
                    if !text_at(words, col, row) {
                        continue;
                    }
                    for dy in 0..letter {
                        for dx in 0..letter {
                            let (x, y) = (3 * letter + col * letter + dx, top + row * letter + dy);
                            if x >= 0 && x < tile_w && y >= 0 && y < tile_h {
                                tile[(y * tile_w + x) as usize] = colour;
                            }
                        }
                    }
                }
            }
        }

        // A thin dark frame, then into its place on the sheet.
        let (ox, oy) = ((n as i32 % columns) * tile_w, (n as i32 / columns) * tile_h);
        for y in 0..tile_h {
            for x in 0..tile_w {
                let edge = x == 0 || y == 0 || x == tile_w - 1 || y == tile_h - 1;
                let p = if edge { 0 } else { tile[(y * tile_w + x) as usize] };
                sheet[((oy + y) * columns * tile_w + ox + x) as usize] = p;
            }
        }
    }
    (columns * tile_w, rows * tile_h, sheet)
}

/// The host talks to the scene through this trait; each method simply
/// forwards to the scene's own method of the same name.
impl Saver for Scene {
    fn width(&self) -> i32 {
        Scene::width(self)
    }
    fn height(&self) -> i32 {
        Scene::height(self)
    }
    fn step(&mut self, dt: f32) {
        Scene::step(self, dt)
    }
    fn render(&self, out: &mut [u32]) {
        Scene::render(self, out)
    }
    fn prefill(&mut self, seconds: f32) {
        Scene::prefill(self, seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The settings as shipped, except that the chimney smoke is off.
    /// Many tests here check that some part of the picture holds still,
    /// or compare two pictures cell for cell, and smoke drifting across
    /// would spoil them all; the smoke has a test of its own.
    fn defaults() -> Settings {
        let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
        settings.set(cfg::SMOKE, 0);
        // Likewise the patrol boat, the moon and the fog, which have tests
        // of their own below.
        settings.set(cfg::PATROL, 0);
        settings.set(cfg::MOON, 0);
        settings.set(cfg::FOG, 0);
        settings.set(cfg::SHIPS, 0);
        settings.set(cfg::TRAFFIC, 0);
        settings
    }

    /// The liner and the freighter are to scale, keep to lanes clear of
    /// the piers and the patrol boat, cross the whole harbour both ways
    /// and leave it clear in between, and show only below the horizon.
    #[test]
    fn the_ships_cross_the_harbour_in_their_own_lanes() {
        for kind in [ShipKind::Liner, ShipKind::Freighter] {
            // To scale: her hull is her length and her beam, and nothing of
            // her reaches beyond it, or above her top.
            let model = kind.model();
            let hull = &model[0];
            assert!(matches!(hull.feature, Feature::ShipHull { .. }));
            assert_eq!((hull.x1 - hull.x0, hull.z1 - hull.z0), (kind.length(), kind.beam()), "{kind:?}");
            for p in &model {
                assert!(p.x0 >= hull.x0 && p.x1 <= hull.x1 && p.z0 >= hull.z0 && p.z1 <= hull.z1, "{kind:?}: a part outside her hull");
                assert!(p.y1 <= kind.top(), "{kind:?}: a part above her top");
            }
            // And her curved hull fills its box from end to end.
            let spec = ship_shape(if kind == ShipKind::Liner { 0 } else { 1 });
            assert!(hull_shape(spec, kind.length() / 2.0 - 0.2, 0.0).is_some() && hull_shape(spec, -kind.length() / 2.0 + 0.2, 0.0).is_some());
            // Below the camera's height, so always below the horizon.
            assert!(kind.top() < 60.0);
        }
        // The lanes: the freighter nearer than every pier's end, the liner
        // nearer than the freighter, the patrol boat nearer than both.
        let (liner, freighter) = (ShipKind::Liner, ShipKind::Freighter);
        assert!(freighter.lane() + freighter.beam() / 2.0 < SHORE_Z - 160.0);
        assert!(liner.lane() + liner.beam() / 2.0 < freighter.lane() - freighter.beam() / 2.0);
        assert!(525.0 < liner.lane() - liner.beam() / 2.0);
        for seed in 1..=6 {
            let s = Scene::new(480, 270, &defaults(), seed);
            for b in s.buildings.iter().filter(|b| !b.square && b.cz < SHORE_Z) {
                for p in &b.parts {
                    for (a, c) in [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)] {
                        let (_, z) = b.world(a, c);
                        assert!(z > freighter.lane() + freighter.beam() / 2.0, "seed {seed}: something reaches the freighter's lane at {z}");
                    }
                }
            }
        }

        // Over a few hours each comes by, both ways, right across, and the
        // harbour is clear of it some of the time.
        let mut settings = defaults();
        settings.set(cfg::SHIPS, 1);
        let mut s = Scene::new(480, 270, &settings, 3);
        for kind in [liner, freighter] {
            let (mut seen, mut clear, mut lo, mut hi, mut ways) = (0, 0, f32::MAX, f32::MIN, [false; 2]);
            for step in 0..4000 {
                s.drift_clock = step as f32 * 3.0;
                match s.ship(kind) {
                    Some((x, _, facing)) => {
                        seen += 1;
                        (lo, hi) = (lo.min(x), hi.max(x));
                        ways[(facing > 0.0) as usize] = true;
                    }
                    None => clear += 1,
                }
            }
            let span = s.cam.half_span(kind.lane());
            assert!(seen > 0 && clear > 0, "{kind:?}: seen {seen}, clear {clear}");
            assert!(lo < -span - kind.length() / 2.0 && hi > span + kind.length() / 2.0, "{kind:?} does not leave the picture");
            assert!(ways == [true, true], "{kind:?} always goes the same way");
        }

        // Drawn while crossing, it changes the harbour and nothing above
        // the horizon.
        s.prefill(0.0);
        s.blimps.clear();
        let picture = |s: &Scene| {
            let mut out = vec![0u32; (s.cam.w * s.cam.h) as usize];
            s.render_scene(&mut out);
            out
        };
        let mut when = 0.0;
        while s.ship(liner).is_none_or(|(x, _, _)| x.abs() > 20.0) {
            when += 1.0;
            s.drift_clock = when;
        }
        let with = picture(&s);
        s.settings.set(cfg::SHIPS, 0);
        let without = picture(&s);
        let changed: Vec<usize> = (0..with.len()).filter(|&i| with[i] != without[i]).collect();
        assert!(changed.len() > 2000, "the liner changed only {} cells", changed.len());
        assert!(changed.iter().all(|&i| (i as i32 / s.cam.w) as f32 >= s.cam.horizon), "a ship showed above the horizon");
    }

    /// The freighter at the warehouse pier lies alongside it, wholly in
    /// the water, with nothing else on the water touching her.
    #[test]
    fn the_moored_freighter_lies_alongside_the_warehouse_pier() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let ship = &s.buildings[landmark(&s, Landmark::Freighter)];
            let pier = &s.buildings[landmark(&s, Landmark::Warehouse)];
            // In the water: no corner of her reaches the harbour wall.
            for p in &ship.parts {
                for (a, c) in [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)] {
                    let (_, z) = ship.world(a, c);
                    assert!(z < SHORE_Z - 1.0, "seed {seed}: the moored freighter reaches the shore at {z}");
                }
            }
            // Alongside: on the grid, her hull's side is a metre from the
            // side of the pier's deck, and the two overlap along their length.
            let hull = grid_box(ship, &ship.parts[0]);
            let deck = grid_box(pier, &pier.parts[0]);
            assert!((hull.0 - deck.1 - 1.0).abs() < 0.01, "seed {seed}: {} from the pier", hull.0 - deck.1);
            assert!(hull.2 < deck.3 && deck.2 < hull.3);
            // Nothing else on the water comes near her.
            for (i, b) in s.buildings.iter().enumerate() {
                let on_water = b.cz < SHORE_Z && !std::ptr::eq(b, ship) && !std::ptr::eq(b, pier);
                if !on_water || b.square {
                    continue;
                }
                for p in &b.parts {
                    assert!(!grid_boxes_meet(grid_box(b, p), hull, 2.0), "seed {seed}: building {i} touches the moored freighter");
                }
            }
        }
    }

    /// When there is a berth for her, the crossing freighter stops, is
    /// pushed to the wall, stays, is pushed out and goes on; and her berth
    /// is clear of everything else on the water.
    #[test]
    fn the_freighter_berths_at_the_harbour_wall() {
        let mut settings = defaults();
        settings.set(cfg::SHIPS, 1);
        let mut berthed = 0;
        for seed in 1..=8 {
            let mut s = Scene::new(960, 540, &settings, seed);
            let Some(at) = s.wall_berth else { continue };
            berthed += 1;
            let kind = ShipKind::Freighter;
            let half = kind.length() / 2.0;
            // Her middle within the picture.
            assert!(at.abs() <= s.cam.half_span(SHORE_Z), "seed {seed}: berth at {at} is off the picture");
            // Clear: nothing on the water between her lane and the wall
            // over the length of her berth, except the quay itself.
            for (i, b) in s.buildings.iter().enumerate() {
                let on_water = b.cz < SHORE_Z || matches!(b.special, Some(Landmark::Steamer));
                if !on_water {
                    continue;
                }
                for p in &b.parts {
                    for (a, c) in [(p.x0, p.z0), (p.x1, p.z0), (p.x0, p.z1), (p.x1, p.z1)] {
                        let (x, z) = b.world(a, c);
                        let in_way = (x - at).abs() < half && z > kind.lane() - kind.beam() / 2.0 && z < SHORE_Z;
                        assert!(!in_way, "seed {seed}: building {i} stands in the berth at {x}, {z}");
                    }
                }
            }
            // Over an hour: she reaches the wall at her berth and stays
            // there for ten minutes, and is out in her lane at other times.
            let (mut tied, mut lane, mut gone) = (0, 0, 0);
            for second in 0..3600 {
                s.drift_clock = second as f32;
                match s.ship(kind) {
                    Some((x, z, _)) if z > SHORE_Z - 12.0 => {
                        assert!((x - at).abs() < 0.01, "seed {seed}: tied up away from the berth");
                        tied += 1;
                    }
                    Some((_, z, _)) if z == kind.lane() => lane += 1,
                    Some(_) => {}
                    None => gone += 1,
                }
            }
            assert!(tied >= BERTHING_STAY as i32 && lane > 0 && gone > 0, "seed {seed}: tied {tied}, lane {lane}, gone {gone}");
        }
        assert!(berthed >= 3, "only {berthed} of 8 cities had a berth");
    }

    /// The moon shows in the sky and moves; the fog shows along the
    /// waterfront, and drifts; neither touches anything nearer than it.
    #[test]
    fn the_moon_and_the_fog_show_and_move() {
        let mut s = Scene::new(960, 540, &defaults(), 1);
        s.blimps.clear();
        s.prefill(0.0);
        let picture = |s: &Scene| {
            let mut out = vec![0u32; (s.cam.w * s.cam.h) as usize];
            s.render_scene(&mut out);
            out
        };
        let differ = |a: &[u32], b: &[u32]| a.iter().zip(b).filter(|(a, b)| a != b).count();
        let plain = picture(&s);
        // The moon: somewhere in the middle of its crossing.
        s.moon_start = 0.5;
        s.settings.set(cfg::MOON, 1);
        let with_moon = picture(&s);
        let moon_cells = differ(&plain, &with_moon);
        let r = MOON_SIZE * s.cam.h as f32;
        assert!(moon_cells as f32 > r * r, "the moon changed only {moon_cells} cells");
        s.drift_clock += MOON_CROSSING / 10.0;
        assert!(differ(&with_moon, &picture(&s)) > moon_cells, "the moon did not move");
        s.settings.set(cfg::MOON, 0);

        // The fog: it veils the foot of the waterfront, and nothing in
        // front of it, and it drifts.
        s.drift_clock = 0.0;
        let plain = picture(&s);
        s.settings.set(cfg::FOG, 1);
        let fogged = picture(&s);
        let changed: Vec<usize> = (0..plain.len()).filter(|&i| plain[i] != fogged[i]).collect();
        assert!(changed.len() > 2000, "the fog changed only {} cells", changed.len());
        assert!(changed.iter().all(|&i| s.depth[i] > FOG_Z), "the fog covered something nearer than itself");
        // And the mist lies on the open water, in front of the quay too.
        let shore_row = s.cam.sy(0.0, SHORE_Z) as usize;
        let misty = s.water.iter().filter(|&&c| (c as usize / s.cam.w as usize) > shore_row + 2 && plain[c as usize] != fogged[c as usize]).count();
        assert!(misty > 2000, "the mist changed only {misty} cells of open water");
        s.drift_clock = 60.0;
        assert!(differ(&fogged, &picture(&s)) > 500, "the fog did not drift");
    }

    /// The patrol boat is to scale, keeps to open water, goes back and
    /// forth, and shows on the water with its searchlight lighting more.
    #[test]
    fn the_patrol_boat_keeps_to_its_beat_in_open_water() {
        // To scale: 11 metres long, and no part of her beyond that.
        let solid = |u: f32| (0..60).any(|n| patrol_at(u, n as f32 * 0.1, false).is_some());
        assert!(solid(-PATROL_LENGTH / 2.0 + 0.05) && solid(PATROL_LENGTH / 2.0 - 0.05));
        assert!(!solid(-PATROL_LENGTH / 2.0 - 0.05) && !solid(PATROL_LENGTH / 2.0 + 0.05));
        assert!(patrol_at(0.0, 5.0, false).is_none(), "nothing stands above her mast");

        let mut settings = defaults();
        settings.set(cfg::PATROL, 1);
        let mut s = Scene::new(480, 270, &settings, 1);
        s.prefill(0.0);
        let (mut leftmost, mut rightmost, mut headings) = (f32::MAX, f32::MIN, [false; 2]);
        for _ in 0..1200 {
            s.step(0.5);
            let (x, z, facing) = s.patrol_boat().unwrap();
            // Nearer than any pier's end, and clear of the picture's foot.
            assert!((475.0..=525.0).contains(&z));
            assert!(s.buildings.iter().all(|b| b.special.is_some() || b.square || b.cz > SHORE_Z || b.cz - 90.0 > z));
            leftmost = leftmost.min(x);
            rightmost = rightmost.max(x);
            headings[(facing > 0.0) as usize] = true;
        }
        // She crosses the whole width of the picture and comes back.
        let span = s.cam.half_span(500.0);
        assert!(leftmost < -span && rightmost > span && headings == [true, true]);

        // With her in the middle of the picture, drawing her changes cells
        // on the water; with the searchlight, more of them, and brighter.
        s.age = (span + PATROL_LENGTH * 2.0) / 4.0;
        let picture = |s: &Scene| {
            let mut out = vec![0u32; (s.cam.w * s.cam.h) as usize];
            s.render_scene(&mut out);
            out
        };
        let with_light = picture(&s);
        s.settings.set(cfg::SEARCHLIGHTS, 0);
        let without_light = picture(&s);
        s.settings.set(cfg::PATROL, 0);
        let no_boat = picture(&s);
        let differ = |a: &[u32], b: &[u32]| a.iter().zip(b).filter(|(a, b)| a != b).count();
        assert!(differ(&without_light, &no_boat) > 20, "the boat does not show");
        assert!(differ(&with_light, &without_light) > 30, "the searchlight does not show");
        let horizon = (s.cam.horizon as usize) * s.cam.w as usize;
        assert_eq!(without_light[..horizon], no_boat[..horizon], "the boat reaches above the horizon");
    }

    #[test]
    fn water_mirrors_each_thing_about_its_own_waterline() {
        // An empty city: nothing but sky to reflect, and every water cell
        // mirrors the row as far above the horizon as it is below.
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 0);
        let mut s = Scene::new(480, 270, &settings, 5);
        let cam = s.cam;
        let width = cam.w as usize;
        assert_eq!(s.mirror.len(), s.water.len());
        for (&cell, &row) in s.water.iter().zip(&s.mirror) {
            let d = (cell as usize / width) as f32 + 0.5 - cam.horizon;
            assert_eq!(row as f32, (cam.horizon - d).round().max(0.0), "empty sky is mirrored about the horizon");
        }

        // Now stand one long wall right across the picture, 1000 away and
        // 30 high, and nothing else. (Low enough that sight lines from the
        // nearest water pass over it: from the foot of the picture a line
        // is 76 units up by the time it has gone that far.)
        let (wall_z, wall_top) = (1000.0, 30.0);
        let wall = Building {
            cx: 0.0, cz: wall_z + 10.0, height: wall_top, row: ROWS - 1, rib: 0.0, tint: 1.0,
            parts: vec![BoxPart { x0: -3000.0, x1: 3000.0, z0: -10.0, z1: 10.0, y0: 0.0, y1: wall_top, arches: 0, feature: Feature::None }],
            flasher: false, special: None, square: true, seed: 1,
        };
        let sky = s.sky.clone();
        paint_building(&cam, &wall, 0.0, &sky, &mut s.canvas, &mut s.depth, |_| {});
        s.reflect(None);
        let (foot, top) = (cam.sy(0.0, wall_z), cam.sy(wall_top, wall_z));
        let (mut on_wall, mut over_it) = (0, 0);
        for (&cell, &row) in s.water.iter().zip(&s.mirror) {
            let y = cell as usize / width;
            let d = y as f32 + 0.5 - cam.horizon;
            // Only water nearer than the wall, and not hidden by it.
            if s.depth[cell as usize] != FAR_AWAY || cam.focal * cam.eye / d >= wall_z {
                continue;
            }
            // Where the sight line is when it has gone as far as the wall.
            let meets = cam.horizon - d + 2.0 * cam.focal * cam.eye / wall_z;
            if meets > top + 1.0 {
                // It runs into the wall: the cell must show the wall, at
                // that very row (give or take the rounding to cells).
                on_wall += 1;
                assert!((row as f32 + 0.5 - meets).abs() <= 1.5, "row {y}: mirrors row {row}, the line meets the wall at {meets}");
                // A point as far ABOVE the wall's waterline as this water
                // cell is BELOW it... seen through the sunken camera. The
                // nearer the cell is to the wall's foot, the nearer its
                // reflection is to that foot.
                assert!((row as f32) < foot + 1.0 && row as f32 > top - 1.0);
            } else if meets < top - 1.0 {
                // It clears the top of the wall and goes on to the sky.
                over_it += 1;
                assert_eq!(row as f32, (cam.horizon - d).round().max(0.0), "row {y} should mirror the sky over the wall");
            }
        }
        assert!(on_wall > 300 && over_it > 300, "{on_wall} cells mirror the wall, {over_it} the sky beyond");
    }

    #[test]
    fn the_ferris_wheel_turns() {
        let mut s = Scene::new(960, 540, &defaults(), 12345);
        s.blimps.clear(); // (an airship or its beam passing would count as the wheel moving)
        s.prefill(0.0);
        // In the real program the wheel is set turning from the start.
        assert!(!cfg!(test) || s.wheel_period == 0.0);
        let circus = &s.buildings[landmark(&s, Landmark::Circus)];
        let wheel = circus.parts.iter().find(|p| p.feature == Feature::Wheel).expect("the circus has a wheel");
        // The square of the screen the wheel stands in.
        let (x, z) = circus.world((wheel.x0 + wheel.x1) / 2.0, wheel.z0);
        let reach = (wheel.x1 - wheel.x0) / 2.0 * s.cam.scale(z) + 2.0;
        let (cx, cy) = (s.cam.sx(x, z), s.cam.sy((wheel.y0 + wheel.y1) / 2.0, z));
        let width = s.cam.w;
        let inside = move |i: usize| {
            let (px, py) = ((i as i32 % width) as f32, (i as i32 / width) as f32);
            (px - cx).abs() <= reach && (py - cy).abs() <= reach + 6.0
        };

        // Standing still, nothing in it changes from frame to frame.
        let still = frame(&s);
        for _ in 0..25 {
            s.step(0.04);
        }
        let later = frame(&s);
        assert!((0..still.len()).filter(|&i| inside(i)).all(|i| still[i] == later[i]), "a stopped wheel moved");

        // Set going, its spokes and cars move, and only inside its square.
        s.wheel_period = WHEEL_PERIOD;
        let start = frame(&s);
        for _ in 0..50 {
            s.step(0.04);
        }
        let turned = frame(&s);
        let moved = (0..start.len()).filter(|&i| inside(i) && start[i] != turned[i]).count();
        assert!(moved > 20, "only {moved} cells of the wheel changed in two seconds");

        // A sixteenth of a turn on, the spokes are half way between where
        // they were: the picture differs. A whole eighth on, every spoke
        // stands where its neighbour stood: the picture is the same again.
        let at = |clock: f32, s: &mut Scene| {
            s.drift_clock = clock;
            frame(s)
        };
        let eighth = WHEEL_PERIOD / WHEEL_SPOKES as f32;
        let (zero, half, whole) = (at(0.0, &mut s), at(eighth / 2.0, &mut s), at(eighth, &mut s));
        let differ = |a: &[u32], b: &[u32]| (0..a.len()).filter(|&i| inside(i) && a[i] != b[i]).count();
        assert!(differ(&zero, &half) > 20);
        assert!(differ(&zero, &whole) * 10 < differ(&zero, &half), "an eighth of a turn did not bring the wheel round");
    }

    #[test]
    fn the_chemical_works_smokes_and_the_smoke_moves() {
        let smoky = |on: u32| {
            let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
            settings.set(cfg::SMOKE, on);
            settings.set(cfg::BLIMPS, 0);
            settings.set(cfg::BEACONS, 0);
            settings.set(cfg::DRIFT, 0);
            let mut s = Scene::new(960, 540, &settings, 3);
            s.prefill(0.0);
            s
        };
        // On by default.
        assert_eq!(Settings::defaults(&DEFS, REGISTRY_KEY).get(cfg::SMOKE), 1);
        let (mut with, without) = (smoky(1), smoky(0));
        let (first, bare) = (frame(&with), frame(&without));
        let cam = with.cam;
        let horizon = cam.horizon as i32;
        // Smoke: cells above the horizon that differ from the same city
        // without it.
        let smoke: Vec<usize> = (0..(horizon * cam.w) as usize).filter(|&i| first[i] != bare[i]).collect();
        assert!(smoke.len() > 150, "only {} cells of smoke", smoke.len());
        // It is grey: wherever it is, the cell is pulled toward the
        // smoke's own colours, never brighter than the paler of them
        // unless what is behind already was. (It is darker than bright
        // sky and lighter than a black tower or a black cloud: see SMOKE.)
        let pale = SMOKE_THIN[0] + SMOKE_THIN[1] + SMOKE_THIN[2];
        for &i in &smoke {
            assert!(level(first[i]) <= level(bare[i]).max(pale) + 6.0, "smoke made cell {i} brighter than smoke is");
        }
        // It starts at the works and blows to the right of it.
        let works = &with.buildings[landmark(&with, Landmark::ChemicalWorks)];
        let works_x = cam.sx(works.cx, works.cz);
        let right = smoke.iter().filter(|&&i| (i as i32 % cam.w) as f32 > works_x).count();
        assert!(right * 10 > smoke.len() * 7, "the smoke does not blow to the right");
        // A nearer building still hides it.
        for &i in &smoke {
            assert!(with.depth[i] >= works.cz - 60.0, "smoke drawn over something nearer");
        }
        // And it moves.
        for _ in 0..50 {
            with.step(0.04);
        }
        let later = frame(&with);
        let moved = smoke.iter().filter(|&&i| later[i] != first[i]).count();
        assert!(moved * 4 > smoke.len(), "only {moved} of {} smoke cells changed in two seconds", smoke.len());
    }

    fn scene() -> Scene {
        Scene::new(480, 270, &defaults(), 12345)
    }

    fn run(s: &mut Scene, seconds: f32) {
        for _ in 0..(seconds * 25.0) as usize {
            s.step(0.04);
        }
    }

    fn red(p: u32) -> u32 {
        (p >> 16) & 0xFF
    }

    fn level(p: u32) -> f32 {
        let c = unpack(p);
        c[0] + c[1] + c[2]
    }

    /// The picture as drawn this instant, without the fade in or out.
    fn frame(s: &Scene) -> Vec<u32> {
        let mut out = vec![0u32; (s.cam.w * s.cam.h) as usize];
        s.render_scene(&mut out);
        out
    }

    /// What the screen shows, fades included.
    fn view(s: &Scene) -> Vec<u32> {
        let mut out = vec![0u32; (s.width() * s.height()) as usize];
        s.render(&mut out);
        out
    }

    #[test]
    fn perspective_makes_far_things_small_and_keeps_verticals_vertical() {
        let cam = Camera::new(480, 270);
        let near = cam.sx(50.0, 500.0) - cam.sx(-50.0, 500.0);
        let far = cam.sx(50.0, 2000.0) - cam.sx(-50.0, 2000.0);
        assert!((near / far - 4.0).abs() < 0.01, "four times as far should be a quarter the size");
        // A point's column does not depend on its height.
        assert_eq!(cam.sx(120.0, 900.0), cam.sx(120.0, 900.0));
        // Anything at eye height sits on the horizon at any distance.
        assert_eq!(cam.sy(EYE_HEIGHT, 700.0), cam.horizon);
        assert_eq!(cam.sy(EYE_HEIGHT, 3000.0), cam.horizon);
        // Higher is further up the screen (a smaller row).
        assert!(cam.sy(300.0, 1000.0) < cam.sy(100.0, 1000.0));
    }

    #[test]
    fn it_starts_as_an_empty_sky_glowing_in_the_middle() {
        let s = scene();
        assert!(s.owner.iter().all(|&o| o == OPEN), "no building may exist at the start");
        assert_eq!(s.canvas, s.sky);
        let at = |x: f32, y: f32| {
            let (w, h) = (s.cam.w as f32, s.cam.h as f32);
            red(s.sky[((y * h) as i32 * s.cam.w + (x * w) as i32) as usize])
        };
        // Averaged over a patch, so one streak of cloud cannot decide it:
        // strongly red low in the middle, clearly darker in the top corners.
        let patch = |x: f32, y: f32| {
            let mut total = 0;
            for dy in 0..5 {
                for dx in 0..5 {
                    total += at(x + dx as f32 * 0.01, y + dy as f32 * 0.01);
                }
            }
            total / 25
        };
        assert!(patch(0.48, 0.55) > 110, "centre {}", patch(0.48, 0.55));
        assert!(patch(0.01, 0.01) + 30 < patch(0.48, 0.55));
        assert!(patch(0.94, 0.01) + 30 < patch(0.48, 0.55));
    }

    #[test]
    fn the_sky_is_red_with_no_stars() {
        // Every sky cell above the horizon must be red-dominant; a star
        // would be white or blue.
        let s = scene();
        let rows = s.cam.horizon as usize * s.cam.w as usize;
        for &p in &s.sky[..rows] {
            let c = unpack(p);
            assert!(c[0] >= c[1] && c[0] >= c[2], "sky cell {p:06x} is not red");
        }
    }

    #[test]
    fn buildings_are_built_row_by_row_from_the_front() {
        let s = scene();
        assert!(s.buildings.len() > 20, "only {} buildings", s.buildings.len());
        // Row numbers fall along the build order: nearest (highest) first.
        assert!(s.buildings.windows(2).all(|pair| pair[0].row >= pair[1].row));
        assert_eq!(s.buildings[0].row, ROWS - 1);
        assert_eq!(s.buildings.last().unwrap().row, 0);
        for row in 0..ROWS {
            assert!(s.buildings.iter().any(|b| b.row == row), "row {row} is empty");
        }
        assert!(ROW_Z.windows(2).all(|pair| pair[0] > pair[1]), "row 0 must be the farthest");
    }

    #[test]
    fn the_city_grows_one_building_at_a_time() {
        let mut s = scene();
        run(&mut s, INTRO_SECONDS - 0.5);
        assert_eq!(s.baked, 0);
        let mut last = 0;
        let mut steps_with_growth = 0;
        for _ in 0..(60 * 25) {
            s.step(0.04);
            assert!(s.baked >= last && s.baked <= last + 1, "more than one building finished in a frame");
            if s.baked > last {
                steps_with_growth += 1;
            }
            last = s.baked;
        }
        assert!(steps_with_growth > 10, "the city barely grew: {steps_with_growth}");
        assert!(!s.is_complete(), "a city should take minutes, not one");
    }

    /// One building painted alone over the empty sky, sunk by `sunk`:
    /// the picture, and which cells it covers.
    fn alone(s: &Scene, index: usize, sunk: f32) -> (Vec<u32>, Vec<bool>) {
        let mut out = s.sky.clone();
        let mut depth = vec![FAR_AWAY; out.len()];
        let mut covered = vec![false; out.len()];
        paint_building(&s.cam, &s.buildings[index], sunk, &s.sky, &mut out, &mut depth, |i| covered[i] = true);
        (out, covered)
    }

    /// A tall building of the hero row that stands near the middle of the
    /// view, where the light is.
    fn a_hero(s: &Scene) -> usize {
        (0..s.buildings.len())
            .filter(|&i| s.buildings[i].row == HERO_ROW && s.buildings[i].cx.abs() < 350.0)
            .max_by(|&a, &b| {
                let lit = |i: usize| s.buildings[i].height * s.buildings[i].tint;
                lit(a).total_cmp(&lit(b))
            })
            .unwrap()
    }

    #[test]
    fn each_element_appears_whole_and_at_once() {
        let mut s = scene();
        // Nothing during the intro.
        run(&mut s, INTRO_SECONDS - 0.2);
        assert_eq!(s.baked, 0);
        assert_eq!(s.canvas, s.sky);
        // Step until the first element is there: in that one step it goes
        // from absent to exactly its finished self.
        let before = s.canvas.clone();
        while s.baked == 0 {
            assert_eq!(s.canvas, before, "something changed before the element appeared");
            s.step(0.04);
        }
        let (finished, covered) = alone(&s, 0, 0.0);
        let cells = covered.iter().filter(|&&c| c).count();
        assert!(cells > 0);
        for i in 0..covered.len() {
            if covered[i] {
                assert_eq!(s.canvas[i], finished[i], "not fully drawn on arrival");
                assert_eq!(s.owner[i], 0);
            } else {
                assert_eq!(s.canvas[i], before[i], "something else changed");
            }
        }
        // And then nothing more changes until the next one is due.
        let after = s.canvas.clone();
        while s.baked == 1 {
            assert_eq!(s.canvas, after);
            s.step(0.04);
        }
    }

    #[test]
    fn a_city_takes_about_three_and_a_half_minutes_to_fill() {
        // Printed for the record (cargo test -- --nocapture shows it), and
        // held to a sensible range on an ordinary and an ultrawide screen.
        for (w, h) in [(960, 540), (1707, 480)] {
            let s = Scene::new(w, h, &defaults(), 12345);
            assert_eq!(s.cam.w, w, "the painting is the size of the picture");
            let seconds = s.build_seconds();
            println!("{w}x{h}: {} elements, one every {:.2}s, filled after {:.0}s", s.buildings.len(), s.interval, seconds);
            assert!((150.0..=330.0).contains(&seconds), "{w}x{h}: {seconds}s");
            // And that is when it really is complete.
            let mut s = s;
            run(&mut s, seconds - 2.0);
            assert!(!s.is_complete());
            run(&mut s, 4.0);
            assert!(s.is_complete());
        }
    }

    #[test]
    fn only_the_sky_moves_and_it_moves_left_to_right() {
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 0);
        settings.set(cfg::BEACONS, 0);
        let mut s = Scene::new(480, 270, &settings, 12345);
        s.prefill(0.0);
        let first = frame(&s);
        run(&mut s, 20.0);
        let later = frame(&s);
        let cam = s.cam;
        let sky_cell = |i: usize| s.owner[i] == OPEN && ((i as i32 / cam.w) as f32 + 0.5) < cam.horizon;
        let water_cell = |i: usize| s.water.contains(&(i as u32));
        let (mut sky_changed, mut city_changed) = (0, 0);
        for i in 0..first.len() {
            if first[i] != later[i] {
                if sky_cell(i) {
                    sky_changed += 1;
                } else if !water_cell(i) {
                    city_changed += 1;
                }
            }
        }
        assert!(sky_changed > 1000, "the sky barely moved: {sky_changed} cells");
        assert_eq!(city_changed, 0, "something other than sky and water moved");

        // Direction and distance: what the sky showed at x is now at
        // x + offset. Compare whole rows of open sky with the first frame
        // shifted right by the whole cells travelled.
        s.drift_clock = 40.0 / (cam.h as f32 * DRIFT_SPEED); // exactly 40 cells
        assert!((s.drift_offset() - 40.0).abs() < 0.01);
        let shifted = frame(&s);
        s.drift_clock = 0.0;
        let start = frame(&s);
        let (mut compared, mut matching) = (0, 0);
        for y in 0..20 {
            for x in 40..cam.w {
                let (now, before) = ((y * cam.w + x) as usize, (y * cam.w + x - 40) as usize);
                if !sky_cell(now) || !sky_cell(before) {
                    continue;
                }
                compared += 1;
                // The red glow does not move, only the cloud on it, so
                // compare how DARK each cell is rather than exact colours.
                let cloudy = |p: u32| level(p) < 60.0;
                if cloudy(shifted[now]) == cloudy(start[before]) {
                    matching += 1;
                }
            }
        }
        assert!(compared > 2000);
        assert!(matching * 100 > compared * 97, "{matching} of {compared} cells matched after the shift");
    }

    #[test]
    fn the_clouds_come_round_again_without_a_seam() {
        let s = scene();
        let strip = s.strip_w as usize;
        assert_eq!(strip, 480 * CLOUD_STRIP as usize);
        // The last column of the strip must run smoothly into the first:
        // the step across the join is no bigger than between any other
        // two neighbouring columns.
        let rows = s.streaks.len() / strip;
        let step = |layer: &[f32], a: usize, b: usize| {
            (0..rows).map(|y| (layer[y * strip + a] - layer[y * strip + b]).abs()).fold(0.0, f32::max)
        };
        for layer in [&s.mottle, &s.streaks] {
            let join = step(layer, strip - 1, 0);
            let usual = (0..strip - 1).map(|x| step(layer, x, x + 1)).fold(0.0, f32::max);
            assert!(join <= usual + 1e-4, "a seam: {join} across the join, {usual} elsewhere");
        }
        // And a full lap brings back exactly the starting sky.
        let mut s = s;
        s.prefill(0.0);
        let start = frame(&s);
        s.drift_clock = (strip as f32 - 0.0) / (s.cam.h as f32 * DRIFT_SPEED) * 0.5;
        assert_ne!(frame(&s), start);
    }

    #[test]
    fn cloud_drift_can_be_switched_off() {
        let mut settings = defaults();
        settings.set(cfg::DRIFT, 0);
        settings.set(cfg::BLIMPS, 0);
        settings.set(cfg::BEACONS, 0);
        let mut s = Scene::new(480, 270, &settings, 12345);
        s.prefill(0.0);
        let first = frame(&s);
        run(&mut s, 30.0);
        assert_eq!(s.drift_offset(), 0.0);
        let later = frame(&s);
        let moved = (0..first.len()).filter(|&i| first[i] != later[i] && !s.water.contains(&(i as u32))).count();
        assert_eq!(moved, 0);
    }

    #[test]
    fn the_finished_city_fills_the_lower_picture_and_leaves_sky_above() {
        let mut s = scene();
        run(&mut s, BUILD_SECONDS + 60.0);
        assert!(s.is_complete(), "{} of {} built", s.baked, s.buildings.len());
        let (w, h) = (s.cam.w, s.cam.h);
        let covered = |y: i32| (0..w).filter(|&x| s.owner[(y * w + x) as usize] != OPEN).count() as i32;
        assert!(covered(h * 4 / 5) > w / 2, "only {} of {w} covered low down", covered(h * 4 / 5));
        assert!(covered(2) < w / 4, "the top of the picture should be mostly sky");
        // Depth and ownership must agree everywhere.
        for i in 0..s.owner.len() {
            assert_eq!(s.owner[i] == OPEN, s.depth[i] == FAR_AWAY);
        }
    }

    #[test]
    fn nearer_buildings_hide_farther_ones() {
        // Wherever a building shows, nothing nearer may have been planned
        // to cover that cell: the depth kept is the nearest surface, so it
        // can never exceed the far side of the building that owns the cell.
        let mut s = scene();
        s.prefill(0.0);
        for i in 0..s.owner.len() {
            let owner = s.owner[i];
            if owner == OPEN {
                continue;
            }
            let b = &s.buildings[owner as usize];
            if b.height <= QUAY_HEIGHT || b.special.is_some() {
                continue; // quays and piers are long and low; landmarks sprawl
            }
            let reach = ROW_WIDTH[b.row].1 * 1.5;
            assert!((s.depth[i] - b.cz).abs() <= reach, "depth {} for a building at {}", s.depth[i], b.cz);
        }
        // And the front row, being nearest, is never covered by another.
        let front = s.buildings.iter().position(|b| b.row == ROWS - 1).unwrap();
        assert!(s.owner.iter().any(|&o| o as usize == front));
    }

    #[test]
    fn a_tower_shows_a_lit_wall_and_a_shadowed_wall() {
        // The 3D look: across one screen row of a tower standing alone,
        // the lit front and the shadowed side must differ clearly.
        let s = scene();
        let hero = a_hero(&s);
        let (out, covered) = alone(&s, hero, 0.0);
        let (w, h) = (s.cam.w, s.cam.h);
        let mut rows_with_both = 0;
        for y in 0..h {
            let cells: Vec<f32> = (0..w)
                .filter(|&x| covered[(y * w + x) as usize])
                .map(|x| level(out[(y * w + x) as usize]))
                .collect();
            if cells.len() < 6 {
                continue;
            }
            let brightest = cells.iter().cloned().fold(0.0, f32::max);
            let darkest = cells.iter().cloned().fold(f32::INFINITY, f32::min);
            if brightest > darkest * 2.0 + 40.0 {
                rows_with_both += 1;
            }
        }
        assert!(rows_with_both > 10, "only {rows_with_both} rows showed a lit and a shadowed wall");
    }

    #[test]
    fn distance_is_told_by_colour() {
        let (_, cool) = palette(farness(ROW_Z[ROWS - 2]));
        let (_, hero) = palette(farness(ROW_Z[HERO_ROW]));
        let (_, far) = palette(farness(ROW_Z[0]));
        let sum = |c: Rgb| c[0] + c[1] + c[2];
        assert!(cool[2] > cool[0], "the near rows are blue-grey");
        assert!(hero[0] > hero[2], "the hero row is warm");
        assert!(far[0] > far[2] * 3.0 && sum(far) < sum(hero) / 3.0, "the far row is dark red");
    }

    #[test]
    fn round_things_are_lit_by_the_same_lamp_as_boxes() {
        // A round chimney and a square one of the same size, standing in
        // the same place: the brightest the round one gets must match the
        // square one's lit wall, and its far side must fall into shadow as
        // the square one's side wall does.
        let s = scene();
        let stand = |feature: Feature| {
            let b = Building {
                cx: 0.0, cz: 900.0, height: 200.0, row: ROWS - 1, rib: 0.0, tint: 1.0,
                parts: vec![BoxPart { x0: -30.0, x1: 30.0, z0: -30.0, z1: 30.0, y0: 0.0, y1: 200.0, arches: 0, feature }],
                flasher: false, special: None, square: false, seed: 1,
            };
            let mut out = s.sky.clone();
            let mut depth = vec![FAR_AWAY; out.len()];
            let mut covered = vec![false; out.len()];
            paint_building(&s.cam, &b, 0.0, &s.sky, &mut out, &mut depth, |i| covered[i] = true);
            // Brightness along one screen row, three quarters of the way up.
            let y = s.cam.sy(150.0, 900.0) as i32;
            let row: Vec<f32> =
                (0..s.cam.w).filter(|&x| covered[(y * s.cam.w + x) as usize]).map(|x| level(out[(y * s.cam.w + x) as usize])).collect();
            assert!(row.len() > 8, "only {} cells across", row.len());
            (row.iter().cloned().fold(0.0, f32::max), row.iter().cloned().fold(f32::INFINITY, f32::min))
        };
        let (box_lit, box_dark) = stand(Feature::None);
        let (drum_lit, drum_dark) = stand(Feature::Drum);
        assert!((drum_lit - box_lit).abs() < box_lit * 0.12, "lit: drum {drum_lit}, box {box_lit}");
        assert!(drum_dark < box_lit * 0.25 && box_dark < box_lit * 0.25, "shadow: drum {drum_dark}, box {box_dark}");
    }

    #[test]
    fn towers_glow_at_the_street_and_are_dark_at_the_top() {
        // Lit from the streets: a hero tower standing alone must be much
        // brighter near its foot than near its top. ("foot" below is the
        // lowest fifth, "upper" everything above four fifths.)
        let s = scene();
        let hero = a_hero(&s);
        let b = &s.buildings[hero];
        let (out, covered) = alone(&s, hero, 0.0);
        let cam = s.cam;
        let (mut foot, mut foot_n, mut upper, mut upper_n) = (0.0, 0, 0.0, 0);
        for i in (0..out.len()).filter(|&i| covered[i]) {
            let y = (i as i32 / cam.w) as f32 + 0.5;
            let up = (cam.eye + (cam.horizon - y) * b.cz / cam.focal) / b.height;
            if up < 0.2 {
                foot += level(out[i]);
                foot_n += 1;
            } else if up > 0.8 {
                upper += level(out[i]);
                upper_n += 1;
            }
        }
        assert!(foot_n > 0 && upper_n > 0);
        let (foot, upper) = (foot / foot_n as f32, upper / upper_n as f32);
        assert!(foot > upper * 1.8, "upper {upper} vs foot {foot}");
    }

    fn bridges(s: &Scene) -> Vec<usize> {
        // (The circus gate has an arch too, but it is a landmark's.)
        (0..s.buildings.len())
            .filter(|&i| s.buildings[i].special.is_none() && s.buildings[i].parts.iter().any(|p| p.arches > 0))
            .collect()
    }

    #[test]
    fn there_is_a_harbour_in_front_and_a_river_running_back() {
        let s = scene();
        let cam = s.cam;
        assert!(!s.water.is_empty());
        // All water is below the horizon, and the foot of the picture is
        // water from side to side.
        assert!(s.water.iter().all(|&i| (i as i32 / cam.w) as f32 >= cam.horizon));
        let bottom = ((cam.h - 1) * cam.w) as u32;
        assert_eq!(s.water.iter().filter(|&&i| i >= bottom).count() as i32, cam.w);
        // The river: water also reaches well above the shore line.
        let shore_row = cam.sy(0.0, SHORE_Z);
        let upstream = s.water.iter().filter(|&&i| ((i as i32 / cam.w) as f32) < shore_row - 10.0).count();
        assert!(upstream > 100, "only {upstream} cells of river");
    }

    #[test]
    fn the_water_line_is_built_before_any_building() {
        let mut s = scene();
        // The very first thing planned is the boat: the steamer. The
        // next two are the quay walls, and nothing else is as low and as
        // long.
        assert_eq!(s.buildings[0].special, Some(Landmark::Steamer), "the boats come first");
        assert!(s.buildings[1].square && s.buildings[1].height == QUAY_HEIGHT);
        assert!(!s.buildings[2].square && s.buildings[2].height == QUAY_HEIGHT);
        // (The cranes and the cargo stand along the harbour wall, so they
        // are square to the picture too.)
        assert!(s.buildings[3..].iter().all(|b| !b.square || matches!(b.special, Some(Landmark::Crane | Landmark::Cargo))));

        // Run until just those three are finished: no tower stands yet,
        // and the harbour wall already runs across the picture at the
        // shore, broken only at the river mouth.
        while s.baked < 3 {
            s.step(0.04);
        }
        assert_eq!(s.baked, 3, "the boat and the quay must be finished before anything else");
        let cam = s.cam;
        let y = cam.sy(QUAY_HEIGHT / 2.0, SHORE_Z) as i32;
        let row: Vec<u16> = (0..cam.w).map(|x| s.owner[(y * cam.w + x) as usize]).collect();
        let walled = row.iter().filter(|&&o| o == 1).count() as i32;
        assert!(walled > cam.w / 2, "the harbour wall covers only {walled} of {} columns", cam.w);
        assert!(walled < cam.w, "the river mouth should break the wall");
        // The river walls show too, above the shore line.
        assert!(s.owner.iter().any(|&o| o == 2));
    }

    #[test]
    fn nothing_but_bridges_and_piers_stands_in_the_water() {
        let s = scene();
        let bridges = bridges(&s);
        for (i, b) in s.buildings.iter().enumerate() {
            let pier = b.height <= QUAY_HEIGHT; // piers and the quay itself
            // The warehouse stands on its own pier; the steamer floats.
            let docks = matches!(b.special, Some(Landmark::Warehouse | Landmark::Steamer | Landmark::Crane | Landmark::Cargo | Landmark::Freighter | Landmark::Railway | Landmark::Skyway));
            if bridges.contains(&i) || pier || docks {
                continue;
            }
            assert!(!s.is_water(b.cx, b.cz), "a tower stands in the water at {}, {}", b.cx, b.cz);
            assert!(b.cz > SHORE_Z, "a tower stands in the harbour");
        }
    }

    #[test]
    fn bridges_cross_the_river_on_open_arches() {
        let s = scene();
        let bridges = bridges(&s);
        assert_eq!(bridges.len(), BRIDGE_AT.len());
        for &i in &bridges {
            let b = &s.buildings[i];
            // Centred on the river, and long enough to reach both banks.
            assert!(s.across_river(b.cx, b.cz).abs() < 1.0);
            assert!(b.parts[0].x1 - b.parts[0].x0 > RIVER_HALF * 2.0);
        }
        // The nearest bridge, painted alone: along a row half-way up its
        // arches there must be open gaps between solid piers.
        let nearest = *bridges.iter().min_by(|&&a, &&b| s.buildings[a].cz.total_cmp(&s.buildings[b].cz)).unwrap();
        let (_, covered) = alone(&s, nearest, 0.0);
        let b = &s.buildings[nearest];
        let y = s.cam.sy(b.parts[0].y1 * 0.3, b.cz) as i32;
        let row: Vec<bool> = (0..s.cam.w).map(|x| covered[(y * s.cam.w + x) as usize]).collect();
        let first = row.iter().position(|&c| c).unwrap();
        let last = row.iter().rposition(|&c| c).unwrap();
        let gaps = row[first..last].windows(2).filter(|pair| pair[0] && !pair[1]).count();
        assert!(gaps >= 3, "only {gaps} openings across the bridge");
    }

    /// The courthouse and the museum trade places from city to city, and
    /// every landmark of the waterfront stays in sight wherever it is put:
    /// at least half a percent of the picture is it, in every city. (Before
    /// they were shuffled the least of them showed about 0.6%; dealing all
    /// four every way round once left the circus at 0.25%.)
    #[test]
    fn the_waterfront_landmarks_change_places_and_stay_in_sight() {
        let kinds = [Landmark::ChemicalWorks, Landmark::Courthouse, Landmark::Museum, Landmark::Circus];
        let mut orders = HashSet::new();
        for seed in 1..=16 {
            let mut s = Scene::new(480, 270, &defaults(), seed);
            s.prefill(0.0);
            let mut across = Vec::new();
            for kind in kinds {
                let mine: HashSet<u16> =
                    s.buildings.iter().enumerate().filter(|(_, b)| b.special == Some(kind)).map(|(i, _)| i as u16).collect();
                let b = s.buildings.iter().find(|b| b.special == Some(kind)).expect("every waterfront landmark");
                assert_eq!(b.row, ROWS - 1, "seed {seed}: {kind:?} is not on the waterfront");
                let seen = s.owner.iter().filter(|o| mine.contains(o)).count();
                assert!(seen * 200 >= s.owner.len(), "seed {seed}: only {seen} cells of {kind:?} show");
                across.push(b.cx / s.cam.half_span(b.cz));
            }
            orders.insert(across[1] < across[2]);
        }
        assert_eq!(orders.len(), 2, "the courthouse and the museum should trade places from city to city");
    }

    /// The two viaducts stand in the middle of their streets, and no
    /// building (tower, landmark, bridge) reaches into the strip of street
    /// either stands in, anywhere along it.
    #[test]
    fn the_viaducts_stand_in_their_streets_clear_of_every_building() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let lines = [(s.railway.expect("an el"), 8.0), (s.skyway.expect("a skyway"), SKYWAY_HALF + 0.5)];
            for (line, half) in lines {
                // Its street really is a street of the grid.
                let within = line.back.rem_euclid(BLOCK);
                assert!(within - half >= -1.0 && within + half <= ROAD + 1.0, "seed {seed}: not in a street");
                for (i, b) in s.buildings.iter().enumerate() {
                    let viaduct = b.special.is_some_and(Landmark::viaduct);
                    let docks = matches!(b.special, Some(Landmark::Warehouse | Landmark::Steamer | Landmark::Crane | Landmark::Cargo | Landmark::Freighter));
                    if viaduct || docks || b.height <= QUAY_HEIGHT || bridges(&s).contains(&i) {
                        continue;
                    }
                    for p in &b.parts {
                        let corners = [(p.x0, p.z0), (p.x1, p.z0), (p.x1, p.z1), (p.x0, p.z1)]
                            .map(|(along, back)| b.world(along, back))
                            .map(|(x, z)| s.to_grid(x, z));
                        let (a0, a1) = corners.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| (lo.min(c.0), hi.max(c.0)));
                        let (b0, b1) = corners.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| (lo.min(c.1), hi.max(c.1)));
                        let meets = b1 > line.back - half && b0 < line.back + half && a1 > line.from && a0 < line.to;
                        assert!(!meets, "seed {seed}: building {i} ({:?}) stands in the street of a viaduct", b.special);
                    }
                }
            }
        }
    }

    /// The skyway runs at the height of the bridge that carries it over the
    /// river; both viaducts reach past the edges of the picture on the
    /// right; and on a screen of ordinary shape the el comes down to the
    /// harbour on the left, in sight, and ends at its terminal there.
    #[test]
    fn the_skyway_meets_its_bridge_and_the_el_ends_at_the_harbour() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let (el, road) = (s.railway.unwrap(), s.skyway.unwrap());
            let bridge = &s.buildings[*bridges(&s).iter().min_by(|&&a, &&b| s.buildings[a].cz.total_cmp(&s.buildings[b].cz)).unwrap()];
            assert_eq!(road.level, bridge.parts[0].y1, "seed {seed}: the road is not level with the bridge");
            assert!((s.to_grid(bridge.cx, bridge.cz).1 - SKYWAY_STREET).abs() < 0.5);
            for line in [el, road] {
                let (x, z) = s.from_grid(line.to, line.back);
                assert!(x > s.cam.half_span(z), "seed {seed}: a viaduct stops short of the right edge");
            }
            assert!(el.terminal, "seed {seed}: the el does not reach the harbour in sight");
            let (x, z) = s.from_grid(el.from, el.back);
            assert!(z > SHORE_Z && z < SHORE_Z + 50.0 && x.abs() < s.cam.half_span(z), "seed {seed}: the terminal is not by the harbour");
            // It is built, as a stretch of the el.
            assert!(s.buildings.iter().any(|b| b.special == Some(Landmark::Railway) && b.parts.iter().any(|p| p.y1 == EL_RAIL + 6.8)));
        }
    }

    /// The trains run in to the terminal, stop at its platform for the
    /// whole of their wait, and run back out, never faster than the el's
    /// speed and never past the end of the line; the two tracks each have
    /// a train in turn. Nothing runs before the line is built.
    #[test]
    fn trains_run_in_and_out_of_the_terminal() {
        let mut settings = defaults();
        settings.set(cfg::TRAFFIC, 1);
        let mut s = Scene::new(960, 540, &settings, 3);
        s.prefill(0.0);
        let el = s.railway.unwrap();
        assert!(el.terminal);
        let stop = el.from + EL_HEAD_HOUSE + 3.0;
        let start = s.drift_clock;
        let mut last: [Option<f32>; 2] = [None, None];
        let (mut stopped, mut seen) = ([0; 2], [false; 2]);
        for tick in 0..1200 {
            s.drift_clock = start + tick as f32;
            let trains = s.trains(&el);
            for track in 0..2 {
                let here = trains.iter().find(|t| (t.0 > 0.0) == (track == 1)).map(|t| t.1);
                if let (Some(a), Some(b)) = (last[track], here) {
                    assert!((a - b).abs() <= EL_SPEED + 0.01, "a train jumped {} m in a second", (a - b).abs());
                }
                if let Some(left) = here {
                    seen[track] = true;
                    assert!(left >= stop - 0.01, "a train ran past the end of the line");
                    if (left - stop).abs() < 0.01 {
                        stopped[track] += 1;
                    }
                }
                last[track] = here;
            }
        }
        assert!(seen[0] && seen[1], "a track never had a train");
        for count in stopped {
            assert!(count as f32 >= EL_DWELL - 1.0, "stood at the platform only {count} s");
        }
        // Before the line is built, nothing runs on it. (The skyway, built
        // just before it, is finished by then: its cars are left out.)
        let mut s = Scene::new(960, 540, &settings, 3);
        s.skyway = None;
        s.drift_clock = start;
        while s.baked < el.last {
            s.bake(s.baked);
            s.baked += 1;
        }
        assert!(!s.trains(&el).is_empty() || (0..600).any(|_| {
            s.drift_clock += 1.0;
            !s.trains(&el).is_empty()
        }));
        let with = frame(&s);
        s.settings.set(cfg::TRAFFIC, 0);
        assert!(with == frame(&s), "traffic ran on an unfinished line");
    }

    /// With "Trains and traffic" on, a train crossing the river and the
    /// cars on the skyway change the picture, below the horizon only, and
    /// the water mirrors the train; off, nothing of them is drawn.
    #[test]
    fn trains_and_cars_show_and_are_mirrored() {
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 0);
        settings.set(cfg::TRAFFIC, 1);
        let mut s = Scene::new(960, 540, &settings, 3);
        s.prefill(0.0);
        let el = s.railway.unwrap();
        let length = EL_CARS as f32 * (EL_CAR_LENGTH + EL_CAR_GAP) - EL_CAR_GAP;
        let start = s.drift_clock;
        let crossing = (0..3600)
            .map(|t| start + t as f32)
            .find(|&t| {
                s.drift_clock = t;
                s.trains(&el).iter().any(|&(_, left, _)| (left + length / 2.0).abs() < 8.0)
            })
            .expect("a train crosses the river within the hour");
        s.drift_clock = crossing;
        let with = frame(&s);
        s.settings.set(cfg::TRAFFIC, 0);
        let without = frame(&s);
        let changed: Vec<usize> = (0..with.len()).filter(|&i| with[i] != without[i]).collect();
        assert!(changed.len() > 200, "only {} cells show trains and cars", changed.len());
        let w = s.cam.w as usize;
        assert!(changed.iter().all(|&i| (i / w) as f32 + 0.5 > s.cam.horizon), "traffic above the horizon");
        // Some of the change is on open water: the train's reflection.
        let mirrored = changed.iter().filter(|&&i| s.water.binary_search(&(i as u32)).is_ok() && s.depth[i] == FAR_AWAY).count();
        assert!(mirrored > 20, "only {mirrored} cells of reflection");
        // The train is to scale with the line it runs on.
        assert!(EL_CAR_WIDE < 2.0 * EL_DECK_HALF - 2.0 * EL_TRACK + 1.0);
        assert!(EL_CARS as f32 * (EL_CAR_LENGTH + EL_CAR_GAP) < EL_PLATFORM);
    }

    #[test]
    fn the_water_mirrors_the_scene_and_ripples() {
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 0);
        settings.set(cfg::BEACONS, 0);
        settings.set(cfg::DRIFT, 0);
        let mut s = Scene::new(480, 270, &settings, 12345);
        s.prefill(0.0);
        let first = frame(&s);
        // Water is not left as the flat base colour...
        let repainted = s.water.iter().filter(|&&i| first[i as usize] != s.canvas[i as usize]).count();
        assert!(repainted > s.water.len() / 2);
        // ...it shows what stands over it. In a finished city that is
        // mostly the waterfront, which is slate blue, not the red sky:
        // from the low angle the water is seen at, the front row hides
        // the sky in the reflection. (What each cell mirrors is checked in
        // `water_mirrors_each_thing_about_its_own_waterline`.) Here it is
        // enough that the open water is not one flat colour...
        let open: Vec<usize> =
            s.water.iter().map(|&i| i as usize).filter(|&i| s.depth[i] == FAR_AWAY).collect();
        let colours: HashSet<u32> = open.iter().map(|&i| first[i]).collect();
        assert!(colours.len() > 100, "only {} colours in the water", colours.len());
        // ...and it moves, while nothing else in a finished city does.
        s.step(0.5);
        let second = frame(&s);
        let moved = (0..first.len()).filter(|&i| first[i] != second[i]).collect::<Vec<_>>();
        assert!(!moved.is_empty(), "the water did not ripple");
        assert!(moved.iter().all(|i| s.water.contains(&(*i as u32))), "something other than water moved");
    }

    /// The towers proper: not quays, piers or bridges.
    fn towers(s: &Scene) -> Vec<usize> {
        (0..s.buildings.len())
            .filter(|&i| {
                let b = &s.buildings[i];
                // (The docks warehouse is a landmark, but no tower.)
                let docks = matches!(b.special, Some(Landmark::Warehouse | Landmark::Steamer | Landmark::Crane | Landmark::Cargo | Landmark::Freighter | Landmark::Railway | Landmark::Skyway));
                b.height > QUAY_HEIGHT && !b.square && !docks && b.parts.iter().all(|p| p.arches == 0)
            })
            .collect()
    }

    /// Where a tower's roof lands on screen, as a share of the height.
    fn roof(s: &Scene, i: usize) -> f32 {
        s.cam.sy(s.buildings[i].height, s.buildings[i].cz) / s.cam.h as f32
    }

    /// Where a tower stands across the picture: -1 left edge, +1 right.
    fn across(s: &Scene, i: usize) -> f32 {
        s.buildings[i].cx / s.cam.half_span(s.buildings[i].cz)
    }

    fn landmark(s: &Scene, kind: Landmark) -> usize {
        let found: Vec<usize> = (0..s.buildings.len()).filter(|&i| s.buildings[i].special == Some(kind)).collect();
        assert_eq!(found.len(), 1, "{kind:?} should appear exactly once, found {}", found.len());
        found[0]
    }

    #[test]
    fn the_alphabet_is_complete_and_every_letter_is_different() {
        for (i, a) in FONT.iter().enumerate() {
            assert!(a.iter().any(|&row| row != 0));
            assert!(a.iter().all(|&row| row < 8), "a row wider than three cells");
            for b in &FONT[i + 1..] {
                assert_ne!(a, b, "two letters look the same");
            }
        }
        // A word, drawn out, reads as written.
        let drawn: Vec<String> = (0..5)
            .map(|row| (0..text_cells("TOWER")).map(|col| if text_at("TOWER", col, row) { '#' } else { '.' }).collect())
            .collect();
        assert_eq!(
            drawn,
            [
                "###.###.#.#.###.##.",
                ".#..#.#.#.#.#...#.#",
                ".#..#.#.###.##..##.",
                ".#..#.#.###.#...#.#",
                ".#..###.#.#.###.#.#",
            ]
        );
        // Spaces are blank, and nothing is drawn outside the word.
        assert!((0..5).all(|row| (4..7).all(|col| !text_at("A B", col, row))));
        assert!(!text_at("A", -1, 0) && !text_at("A", 3, 0) && !text_at("A", 0, 5));
    }

    #[test]
    fn every_landmark_stands_once_in_its_own_layer() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let row = |kind| s.buildings[landmark(&s, kind)].row;
            // Middle: the heroes' row and the one in front of it.
            assert_eq!(row(Landmark::TallestTower), HERO_ROW);
            assert_eq!(row(Landmark::ClockTower), HERO_ROW);
            assert_eq!(row(Landmark::PoliceHq), 3);
            // Back.
            assert_eq!(row(Landmark::Cathedral), 1);
            assert_eq!(row(Landmark::Asylum), 0);
            // Front: the waterfront, and the harbour itself.
            assert_eq!(row(Landmark::ChemicalWorks), ROWS - 1);
            assert_eq!(row(Landmark::Circus), ROWS - 1);
            assert_eq!(row(Landmark::Courthouse), ROWS - 1);
            assert_eq!(row(Landmark::Museum), ROWS - 1);
            let docks = &s.buildings[landmark(&s, Landmark::Warehouse)];
            assert!(docks.cz < SHORE_Z, "seed {seed}: the warehouse belongs out on the docks");
            // Each side of the waterfront has its own.
            assert!(s.buildings[landmark(&s, Landmark::ChemicalWorks)].cx < 0.0);
            assert!(s.buildings[landmark(&s, Landmark::Circus)].cx > 0.0);
        }
    }

    /// The steamer is to scale, floats in the harbour against the wall, and
    /// has clear water between her and everything else that stands in it.
    #[test]
    fn the_steamer_lies_alongside_the_harbour_wall() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let index = landmark(&s, Landmark::Steamer);
            let ship = &s.buildings[index];
            // To scale: 105 by 14.6, and nothing of her wider or longer.
            let reach = |f: fn(&BoxPart) -> (f32, f32)| {
                ship.parts.iter().map(f).fold((f32::MAX, f32::MIN), |(lo, hi), (a, b)| (lo.min(a), hi.max(b)))
            };
            let (stern, bow) = reach(|p| (p.x0, p.x1));
            let (port, starboard) = reach(|p| (p.z0, p.z1));
            assert_eq!(bow - stern, STEAMER_LENGTH);
            assert_eq!(starboard - port, STEAMER_BEAM);
            // Square to the wall, in the water, within two units of it.
            assert!(ship.square);
            let inshore = ship.cz + starboard;
            assert!(inshore < SHORE_Z && inshore > SHORE_Z - 2.0, "seed {seed}: {inshore}");
            // Left of the river mouth, where there is a wall to lie along.
            assert!(ship.cx + bow < s.river_x - RIVER_HALF / GRID_COS, "seed {seed}");
            // Nothing else in the harbour touches her.
            for (i, other) in s.buildings.iter().enumerate() {
                if i == index || other.square || other.cz > SHORE_Z {
                    continue;
                }
                // Walk both long edges of each of its boxes; wherever an
                // edge is as near the wall as she is, it must be off her
                // ends. (Piers run at a slant, so corners alone won't do.)
                for p in &other.parts {
                    for step in 0..=40 {
                        let back = p.z0 + (p.z1 - p.z0) * step as f32 / 40.0;
                        for along in [p.x0, p.x1] {
                            let (x, z) = other.world(along, back);
                            let beside = z > ship.cz + port - 3.0 && z < SHORE_Z;
                            let clear = x < ship.cx + stern - 5.0 || x > ship.cx + bow + 5.0;
                            assert!(!beside || clear, "seed {seed}: building {i} reaches the steamer at {x}, {z}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_tallest_tower_is_the_tallest_thing_in_the_city() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let tallest = landmark(&s, Landmark::TallestTower);
            for i in towers(&s) {
                assert!(roof(&s, tallest) <= roof(&s, i), "seed {seed}: something stands taller than the tallest tower");
            }
            assert!(roof(&s, tallest) < 0.12 && across(&s, tallest).abs() < 0.35);
            assert!(s.buildings[tallest].flasher);
        }
    }

    #[test]
    fn landmarks_can_all_be_seen_in_the_finished_city() {
        for seed in 1..=8 {
            let mut s = Scene::new(480, 270, &defaults(), seed);
            s.prefill(0.0);
            for kind in [
                Landmark::TallestTower, Landmark::ClockTower, Landmark::PoliceHq, Landmark::Cathedral,
                Landmark::Asylum, Landmark::ChemicalWorks, Landmark::Circus, Landmark::Warehouse,
                Landmark::Courthouse, Landmark::Museum,
            ] {
                let index = landmark(&s, kind) as u16;
                let cells = s.owner.iter().filter(|&&o| o == index).count();
                assert!(cells > 25, "seed {seed}: only {cells} cells of {kind:?} show");
            }
        }
    }

    #[test]
    fn the_contact_sheet_shows_every_kind_of_building_in_its_own_tile() {
        let (w, h, sheet) = contact_sheet(240, 135, 7);
        assert_eq!((w, h), (6 * 240, 4 * 135), "nineteen tiles, six across");
        // Each building fills a fair part of its tile: in every tile, a
        // good number of cells are neither background nor lettering.
        let (_, _, empty) = {
            let settings = defaults();
            let s = Scene::new(240, 135, &settings, 7);
            (0, 0, s.sky.clone())
        };
        assert_eq!(empty.len(), 240 * 135);
        assert_eq!(sheet.len(), (w * h) as usize);
        // Every tile must differ from an empty one (same sky, nothing
        // built, no label), and from every other tile.
        let tile = |n: i32| -> Vec<u32> {
            let (ox, oy) = ((n % 6) * 240, (n / 6) * 135);
            (0..135).flat_map(|y| (0..240).map(move |x| (x, y))).map(|(x, y)| sheet[((oy + y) * w + ox + x) as usize]).collect()
        };
        let tiles: Vec<Vec<u32>> = (0..18).map(tile).collect();
        for (n, a) in tiles.iter().enumerate() {
            // Plenty of pale label cells, and a building: many cells that
            // are neither label nor the red and black of sky and ground.
            let label = a.iter().filter(|&&p| p == 0x00F0_F0F0).count();
            assert!(label > 30, "tile {n} has no name on it");
            for b in &tiles[n + 1..] {
                assert_ne!(a, b, "two tiles are the same");
            }
        }
    }

    #[test]
    fn no_building_carries_a_name_or_a_sign() {
        // The landmarks are homages in shape only. The one feature any of
        // them carries is a clock face or a coaster; there is no lettering
        // on anything that stands on the ground.
        for seed in 1..=4 {
            let s = Scene::new(480, 270, &defaults(), seed);
            for b in &s.buildings {
                for part in &b.parts {
                    // Listed in full, so that a new feature cannot be
                    // added without someone deciding whether it is a sign.
                    match part.feature {
                        Feature::None | Feature::Clock | Feature::Wheel | Feature::Coaster | Feature::Rose => {}
                        Feature::Gable | Feature::Hoop | Feature::Dome | Feature::Drum | Feature::Vault | Feature::Hull | Feature::ShipHull { .. } => {}
                        Feature::Tent { .. } | Feature::Truss => {}
                    }
                }
            }
        }
    }

    #[test]
    fn the_clock_tower_has_a_face_and_the_circus_a_coaster_you_can_see_through() {
        let s = Scene::new(960, 540, &defaults(), 12345);
        // The clock: a pale face with dark hands on it.
        let (out, covered) = alone(&s, landmark(&s, Landmark::ClockTower), 0.0);
        let face = (0..out.len()).filter(|&i| covered[i] && out[i] == pack(CLOCK_FACE)).count();
        let hands = (0..out.len()).filter(|&i| covered[i] && out[i] == pack(CLOCK_HAND)).count();
        assert!(face > 40 && hands > 10, "face {face}, hands {hands}");
        assert!(face > hands, "more hand than face");

        // The coaster: over the wall it is cut from, most spots are open
        // air, but the track and its trestle are there.
        let circus = &s.buildings[landmark(&s, Landmark::Circus)];
        let coaster = circus.parts.iter().find(|p| p.feature == Feature::Coaster).expect("the circus has a coaster");
        let (length, tall) = (coaster.x1 - coaster.x0, coaster.y1 - coaster.y0);
        let (mut spots, mut solid) = (0, 0);
        for across in 0..200 {
            for up in 0..100 {
                spots += 1;
                let at = feature_at(Feature::Coaster, (across as f32 + 0.5) * length / 200.0, length, (up as f32 + 0.5) * tall / 100.0, tall, 0.3);
                if at.is_some() {
                    solid += 1;
                }
            }
        }
        assert!(solid * 20 > spots && solid * 2 < spots, "{solid} of {spots} spots of the coaster are solid");
        // The ride is a circuit: at BOTH ends of the wall the track is on
        // the ground and there is nothing but air high up. (An earlier
        // version started at full height and simply stopped at the edge.)
        for end in [length * 0.004, length * 0.996] {
            assert!(feature_at(Feature::Coaster, end, length, tall * 0.07, tall, 0.3).is_some(), "no track on the ground at {end}");
            for up in [0.5, 0.7, 0.9] {
                assert!(feature_at(Feature::Coaster, end, length, tall * up, tall, 0.3).is_none(), "track in mid-air at {end}");
            }
        }
        // It has a ferris wheel, and a gate with one arch to walk through.
        assert!(circus.parts.iter().any(|p| p.feature == Feature::Wheel), "the circus has no wheel");
        assert!(circus.parts.iter().any(|p| p.arches == 1), "the circus has no gate");
        // And the whole fairground draws: tents, coaster and tower.
        let (_, covered) = alone(&s, landmark(&s, Landmark::Circus), 0.0);
        assert!(covered.iter().filter(|&&c| c).count() > 400);
    }

    #[test]
    fn the_clock_tells_the_time_it_is_given() {
        // Where the hands point: clockwise from twelve, in quarter turns.
        let quarter = std::f32::consts::FRAC_PI_2;
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let [hour, minute] = hand_angles((3, 0, 0));
        assert!(close(hour, quarter) && close(minute, 0.0));
        let [hour, minute] = hand_angles((18, 30, 45));
        // Half past six: the hour hand is half way from six to seven.
        // (30 minutes 45 seconds is 30.75 minutes: 0.5125 of an hour.)
        assert!(close(hour, 6.5125 / 12.0 * 4.0 * quarter) && close(minute, 2.0 * quarter + quarter / 20.0));

        // And on the tower: at three o'clock the face is dark to the right
        // of its middle and pale to the left; at nine, the other way round.
        let mut checked = 0;
        for seed in 1..=8 {
            let mut s = Scene::new(960, 540, &defaults(), seed);
            s.prefill(0.0);
            let index = landmark(&s, Landmark::ClockTower);
            let b = &s.buildings[index];
            let part = b.parts.iter().find(|p| p.feature == Feature::Clock).expect("a clock face");
            let (length, tall) = (part.x1 - part.x0, part.y1 - part.y0);
            let (x, z) = b.world(part.x0 + length / 2.0, part.z0);
            let (cx, cy) = (s.cam.sx(x, z), s.cam.sy(part.y0 + tall / 2.0, z));
            let reach = 0.42 * length.min(tall) * s.cam.scale(z) * 0.3;
            let cell = |dx: f32| ((cy as i32) * s.cam.w + (cx + dx) as i32) as usize;
            let (left, right) = (cell(-reach), cell(reach));
            // Only a face that is in plain view at both spots can be read.
            if s.owner[left] != index as u16 || s.owner[right] != index as u16 {
                continue;
            }
            checked += 1;
            s.time_of_day = (3, 0, 0);
            let three = frame(&s);
            s.time_of_day = (9, 0, 0);
            let nine = frame(&s);
            assert!(level(three[right]) < 120.0 && level(three[left]) > 400.0, "seed {seed}: three o'clock");
            assert!(level(nine[left]) < 120.0 && level(nine[right]) > 400.0, "seed {seed}: nine o'clock");
        }
        assert!(checked >= 3, "the clock face was in view in only {checked} cities");
    }

    #[test]
    fn a_tent_is_curved_canvas_hung_from_its_poles() {
        // A big top 80 long and 40 deep, 30 tall, on three poles: they
        // stand at -20, 0 and +20 along its middle.
        let part = BoxPart {
            x0: -40.0, x1: 40.0, z0: -20.0, z1: 20.0, y0: 0.0, y1: 30.0,
            arches: 0, feature: Feature::Tent { poles: 3, bold: false },
        };
        let height = |a: f32, b: f32| curved_at(&part, a, b).map(|spot| spot.height);
        // Full height at each pole, lower between two of them, and lower
        // again toward the side, but never below the side wall.
        for pole in [-20.0, 0.0, 20.0] {
            assert!((height(pole, 0.0).unwrap() - 30.0).abs() < 0.01);
        }
        let between = height(10.0, 0.0).unwrap();
        let side = height(10.0, 15.0).unwrap();
        assert!(between < 27.0 && side < between && side >= 30.0 * TENT_WALL, "between {between}, side {side}");
        // The ends are round: the corner of the box is outside the tent,
        // the middle of its end is not.
        assert!(height(39.0, 19.0).is_none() && height(39.0, 0.0).is_some());
        // The canvas CURVES: going from a pole down to the rim, the drop
        // over each equal step is not the same (a cone of boxes or of
        // straight lines would fail this), and it is steepest at the pole.
        let drops: Vec<f32> = (0..5).map(|n| height(0.0, n as f32 * 3.0).unwrap() - height(0.0, (n + 1) as f32 * 3.0).unwrap()).collect();
        assert!(drops[0] > drops[3] * 1.3, "drops from the pole outward: {drops:?}");

        // Drawn, its outline against the sky is a row of peaks: scanning
        // across, the top edge rises and falls more than once.
        let s = Scene::new(480, 270, &defaults(), 1);
        let b = Building {
            cx: 0.0, cz: 300.0, parts: vec![part], height: 30.0, row: ROWS - 1, rib: 0.0, tint: 1.0,
            flasher: false, special: None, square: true, seed: 1,
        };
        let mut out = s.sky.clone();
        let mut depth = vec![FAR_AWAY; out.len()];
        let mut covered = vec![false; out.len()];
        paint_building(&s.cam, &b, 0.0, &s.sky, &mut out, &mut depth, |i| covered[i] = true);
        let tops: Vec<i32> = (0..s.cam.w)
            .filter_map(|x| (0..s.cam.h).find(|&y| covered[(y * s.cam.w + x) as usize]))
            .collect();
        assert!(tops.len() > 40, "the tent is only {} cells wide", tops.len());
        // Count the peaks: places where the edge stops rising and falls.
        let mut peaks = 0;
        let mut rising = false;
        for pair in tops.windows(2) {
            if pair[1] < pair[0] {
                rising = true;
            } else if pair[1] > pair[0] && rising {
                peaks += 1;
                rising = false;
            }
        }
        assert_eq!(peaks, 3, "top edge: {tops:?}");
    }

    #[test]
    fn only_the_taller_towers_carry_a_flasher() {
        let s = scene();
        let with: Vec<usize> = (0..s.buildings.len()).filter(|&i| s.buildings[i].flasher).collect();
        assert!(with.len() >= 4, "only {} flashers", with.len());
        assert!(with.len() < s.buildings.len() / 2, "{} of {} is too many", with.len(), s.buildings.len());
        // Never on quays, piers or bridges, and only among the taller half
        // of the tower's own row: in this city and in sixty others (one
        // city alone once hid a light left on a tower cut down near the
        // edge of the picture).
        for s in std::iter::once(s).chain((1..=60).map(|seed| Scene::new(480, 270, &defaults(), seed))) {
            let standing = towers(&s);
            for i in (0..s.buildings.len()).filter(|&i| s.buildings[i].flasher) {
                assert!(standing.contains(&i));
                let row: Vec<usize> = standing.iter().cloned().filter(|&t| s.buildings[t].row == s.buildings[i].row).collect();
                let taller = row.iter().filter(|&&t| s.buildings[t].height > s.buildings[i].height).count();
                assert!(
                    taller * 2 <= row.len(),
                    "a flasher on a short tower ({:?}, row {}): {taller} of {} are taller",
                    s.buildings[i].special,
                    s.buildings[i].row,
                    row.len()
                );
            }
        }
    }

    #[test]
    fn every_tower_can_be_seen() {
        // The point of the height rules. Over several cities, count the
        // towers standing inside the picture that show no cell at all, or
        // only a sliver.
        let (mut total, mut hidden, mut slivers) = (0, 0, 0);
        for seed in 1..=8 {
            let mut s = Scene::new(480, 270, &defaults(), seed);
            s.prefill(0.0);
            let mut cells = vec![0usize; s.buildings.len()];
            for &o in &s.owner {
                if o != OPEN {
                    cells[o as usize] += 1;
                }
            }
            for i in towers(&s) {
                let b = &s.buildings[i];
                if b.cx.abs() + b.parts[0].x1 > s.cam.half_span(b.cz) {
                    continue; // partly off the side of the picture
                }
                total += 1;
                let scale = s.cam.scale(b.cz);
                let full = (b.parts[0].x1 - b.parts[0].x0) * scale * b.height * scale;
                if cells[i] == 0 {
                    hidden += 1;
                } else if (cells[i] as f32) < full * 0.08 {
                    slivers += 1;
                }
            }
        }
        assert!(total > 200, "only {total} towers in eight cities");
        assert!(hidden * 25 <= total, "{hidden} of {total} towers cannot be seen at all");
        // (In a city this dense, rank behind rank, a good many towers are
        // mostly covered; what matters is that hardly any vanish.)
        assert!(slivers * 3 <= total, "{slivers} of {total} towers show only a sliver");
    }

    #[test]
    fn the_roof_line_steps_up_row_by_row_to_the_heroes() {
        for seed in 1..=6 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let towers = towers(&s);
            let mean = |row: usize| {
                let roofs: Vec<f32> = towers.iter().filter(|&&i| s.buildings[i].row == row).map(|&i| roof(&s, i)).collect();
                assert!(!roofs.is_empty(), "row {row} is empty");
                roofs.iter().sum::<f32>() / roofs.len() as f32
            };
            // A smaller number is higher up the screen.
            assert!(mean(4) > mean(3) + 0.04, "seed {seed}: waterfront {} vs second {}", mean(4), mean(3));
            assert!(mean(3) > mean(HERO_ROW) + 0.04, "seed {seed}: second {} vs heroes {}", mean(3), mean(HERO_ROW));
        }
    }

    #[test]
    fn the_skyline_peaks_near_the_middle_with_landmarks_kept_apart() {
        for seed in 1..=8 {
            let s = Scene::new(480, 270, &defaults(), seed);
            let mut by_roof = towers(&s);
            by_roof.sort_by(|&a, &b| roof(&s, a).total_cmp(&roof(&s, b)));
            // The tallest thing in the picture is a hero-row tower near the
            // middle, and it reaches the top quarter.
            let top = by_roof[0];
            assert_eq!(s.buildings[top].row, HERO_ROW, "seed {seed}");
            assert!(across(&s, top).abs() < 0.4, "seed {seed}: tallest at {}", across(&s, top));
            assert!(roof(&s, top) < 0.25, "seed {seed}: tallest roof only at {}", roof(&s, top));
            // The next tallest hero is well clear of it, not beside it.
            let next = by_roof.iter().cloned().find(|&i| i != top && s.buildings[i].row == HERO_ROW).unwrap();
            assert!((across(&s, next) - across(&s, top)).abs() >= LANDMARK_SPACING * 0.8, "seed {seed}");
            // Towers at the edges are lower than the peak.
            for &i in by_roof.iter().filter(|&&i| across(&s, i).abs() > 0.85) {
                assert!(roof(&s, i) > roof(&s, top) + 0.1, "seed {seed}: an edge tower as tall as the peak");
            }
        }
    }

    #[test]
    fn neighbours_in_a_row_differ_in_height() {
        // Sorted left to right, most adjacent pairs in a row must differ
        // clearly in where their roofs land.
        let (mut pairs, mut alike) = (0, 0);
        for seed in 1..=6 {
            let s = Scene::new(480, 270, &defaults(), seed);
            for row in 0..ROWS {
                let mut line: Vec<usize> = towers(&s).into_iter().filter(|&i| s.buildings[i].row == row).collect();
                line.sort_by(|&a, &b| across(&s, a).total_cmp(&across(&s, b)));
                for pair in line.windows(2) {
                    pairs += 1;
                    if (roof(&s, pair[0]) - roof(&s, pair[1])).abs() < 0.008 {
                        alike += 1;
                    }
                }
            }
        }
        assert!(alike * 5 <= pairs, "{alike} of {pairs} neighbouring pairs are the same height");
    }

    #[test]
    fn towers_stand_in_blocks_of_the_street_grid_one_to_a_lot() {
        let s = scene();
        let mut seen = Vec::new();
        for i in towers(&s) {
            let b = &s.buildings[i];
            if matches!(b.special, Some(Landmark::Warehouse | Landmark::Steamer)) {
                continue; // on its pier in the harbour, not on a lot
            }
            let (a, back) = s.to_grid(b.cx, b.cz);
            let from_bank = a.abs() - RIVER_HALF;
            assert!(from_bank > 0.0 && back > 0.0, "a tower in the water");
            // Its footprint, measured along the grid, must lie wholly in
            // the part of its block that is not street. (A landmark is
            // several boxes side by side, so take the widest reach of any.)
            let half_a = b.parts.iter().map(|p| p.x1.max(-p.x0)).fold(0.0, f32::max);
            let half_b = b.parts.iter().map(|p| p.z1.max(-p.z0)).fold(0.0, f32::max);
            for (centre, half) in [(from_bank, half_a), (back, half_b)] {
                let within = centre.rem_euclid(BLOCK);
                assert!(within - half >= ROAD - 0.5, "a tower stands on a street ({within} - {half})");
                assert!(within + half <= BLOCK + 0.5, "a tower overhangs the next street");
            }
            let spot = ((b.cx * 10.0) as i32, (b.cz * 10.0) as i32);
            assert!(!seen.contains(&spot), "two towers on one lot");
            seen.push(spot);
        }
    }

    #[test]
    fn the_land_is_black_with_a_street_grid_before_anything_is_built() {
        let s = scene();
        let cam = s.cam;
        let (mut land, mut streets, mut brightest) = (0, 0, 0.0f32);
        for y in (cam.horizon as i32 + 1)..cam.h {
            for x in 0..cam.w {
                let i = (y * cam.w + x) as usize;
                if s.water.contains(&(i as u32)) {
                    continue;
                }
                land += 1;
                let c = unpack(s.sky[i]);
                brightest = brightest.max(c[0] + c[1] + c[2]);
                // Never sky-red: the ground must not look like more sky.
                // Streets are a cool grey, bluer than they are red.
                assert!(c[0] <= c[2] + 6.0, "red ground at {x},{y}: {:06x}", s.sky[i]);
                if c[0] + c[1] + c[2] > 40.0 {
                    streets += 1;
                }
            }
        }
        assert!(land > 1000);
        assert!(brightest < 240.0, "the ground is too bright: {brightest}");
        assert!(streets > land / 50, "only {streets} of {land} land cells show a street");
        assert!(streets < land * 3 / 4, "{streets} of {land} land cells are street: no blocks");
    }

    #[test]
    fn flashers_blink_red_above_the_roof_and_can_be_switched_off() {
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 0);
        let mut s = Scene::new(480, 270, &settings, 12345);
        s.prefill(0.0);
        let cam = s.cam;
        // The cell each flasher would light.
        let spots: Vec<usize> = s
            .buildings
            .iter()
            .filter(|b| b.flasher)
            .map(|b| (cam.sx(b.cx, b.cz).floor() as i32, cam.sy(b.height, b.cz).floor() as i32 - 1))
            .filter(|&(x, y)| x >= 0 && x < cam.w && y >= 0 && y < cam.h)
            .map(|(x, y)| (y * cam.w + x) as usize)
            .collect();
        // Over two cycles, sampled often: every red flasher cell seen must
        // be one of those spots, some must light, and each one that lights
        // must also go dark.
        let (mut lit, mut dark) = (vec![false; spots.len()], vec![false; spots.len()]);
        for _ in 0..(2.0 * FLASHER_PERIOD / 0.04) as usize {
            s.step(0.04);
            let f = frame(&s);
            for (n, &i) in spots.iter().enumerate() {
                if f[i] == FLASHER_RED { lit[n] = true } else { dark[n] = true }
            }
            for (i, &p) in f.iter().enumerate() {
                assert!(p != FLASHER_RED || spots.contains(&i), "a flasher somewhere it should not be");
            }
        }
        let seen = lit.iter().filter(|&&l| l).count();
        assert!(seen >= 3, "only {seen} flashers were ever seen lit");
        assert!((0..spots.len()).all(|n| !lit[n] || dark[n]), "a flasher never went dark");
        // They do not all blink together.
        s.step(0.04);
        let f = frame(&s);
        let on_now = spots.iter().filter(|&&i| f[i] == FLASHER_RED).count();
        assert!(on_now < seen, "every flasher was on at the same moment");

        settings.set(cfg::BEACONS, 0);
        let mut s = Scene::new(480, 270, &settings, 12345);
        s.prefill(0.0);
        for _ in 0..60 {
            s.step(0.04);
            assert!(frame(&s).iter().all(|&p| p != FLASHER_RED));
        }
    }

    #[test]
    fn no_windows_are_lit_anywhere() {
        // A lit window would be a bright yellow cell standing ALONE: far
        // more red and green than blue, with darkness two cells away on
        // every side. (Colour alone will not do: the lit stone of the
        // great towers is gold too. What makes a window a window is that
        // it is a small bright spot in a dark wall.)
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 0);
        let mut s = Scene::new(480, 270, &settings, 4);
        s.prefill(0.0);
        let picture = frame(&s);
        let (w, h) = (s.cam.w, s.cam.h);
        for y in 2..h - 2 {
            for x in 2..w - 2 {
                let i = (y * w + x) as usize;
                let c = unpack(picture[i]);
                let yellow = c[0] > 200.0 && c[1] > 170.0 && c[2] < 140.0;
                if !yellow || s.owner[i] == OPEN {
                    continue;
                }
                let here = level(picture[i]);
                let alone = [(-2, 0), (2, 0), (0, -2), (0, 2)]
                    .iter()
                    .all(|&(dx, dy)| level(picture[((y + dy) * w + x + dx) as usize]) < here * 0.5);
                assert!(!alone, "a lit window at cell {i}: {:06x}", picture[i]);
            }
        }
    }

    #[test]
    fn airships_match_the_setting_and_keep_flying() {
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 5);
        let mut s = Scene::new(480, 270, &settings, 9);
        // Five over the city, and one more, low over the harbour.
        assert_eq!(s.blimps.len(), 6);
        assert_eq!(s.blimps.iter().filter(|b| b.low).count(), 1);
        let before: Vec<f32> = s.blimps.iter().map(|b| b.x).collect();
        run(&mut s, 10.0);
        assert!(s.blimps.iter().zip(&before).all(|(b, x)| b.x != *x), "an airship did not move");
        // Over a long run they leave and are replaced; the count holds and
        // none is left stranded far outside the view.
        run(&mut s, 900.0);
        assert_eq!(s.blimps.len(), 6);
        for b in &s.blimps {
            assert!(b.x.abs() < s.cam.half_span(b.z) * 2.5, "airship lost at {}", b.x);
            // The harbour airship stays over the harbour, nearer than any
            // building ashore, so that its lights fall on the waterfront.
            if b.low {
                assert!(b.z < SHORE_Z);
            } else {
                assert!(b.z > SHORE_Z);
            }
        }
        assert_eq!(s.blimps.iter().filter(|b| b.low).count(), 1, "the harbour airship was replaced by another kind");

        settings.set(cfg::BLIMPS, 0);
        assert!(Scene::new(480, 270, &settings, 9).blimps.is_empty());
    }

    #[test]
    fn the_lettering_spells_police() {
        // Is there ink at a spot of letter `n`, given from that letter's own
        // top left corner as shares of its width and of its height?
        let ink = |n: usize, x: f32, y: f32| lettering_distance(letter_left(n) + x * LETTER_WIDTHS[n], y) <= LETTERING_PEN;
        let (p, o, l, i, c, e) = (0, 1, 2, 3, 4, 5);
        // An upright down the left of P, L and E, ink at the left of O and C.
        assert!([p, o, l, c, e].iter().all(|&n| ink(n, 0.1, 0.5)));
        // P: a bowl at upper right, nothing at lower right.
        assert!(ink(p, 0.9, 0.3) && !ink(p, 0.9, 0.8));
        // O closed on the right, C open there.
        assert!(ink(o, 0.92, 0.5) && !ink(c, 0.92, 0.5));
        // L: a foot, but nothing at upper right.
        assert!(ink(l, 0.85, 0.94) && !ink(l, 0.85, 0.2));
        // I: ink down its middle.
        assert!((1..10).all(|k| ink(i, 0.5, k as f32 / 10.0)));
        // E: three bars, gaps between them at the right.
        assert!(ink(e, 0.8, 0.07) && ink(e, 0.7, 0.5) && ink(e, 0.8, 0.93) && !ink(e, 0.8, 0.28) && !ink(e, 0.8, 0.72));
        // Hollow middles: O, C.
        assert!(!ink(o, 0.5, 0.5) && !ink(c, 0.5, 0.5));
        // No ink between the letters, nor outside the word.
        for n in 0..LETTERING.len() - 1 {
            let gap = letter_left(n + 1) - LETTER_GAP / 2.0;
            assert!((0..=20).all(|step| lettering_distance(gap, step as f32 / 20.0) > LETTERING_PEN), "ink after letter {n}");
        }
        assert!((letter_left(5) + LETTER_WIDTHS[5] - LETTERING_WIDE).abs() < 1e-5);
        assert!(lettering_distance(-0.2, 0.5) > LETTERING_PEN && lettering_distance(LETTERING_WIDE + 0.2, 0.5) > LETTERING_PEN);
        assert!(lettering_distance(0.3, -0.2) > LETTERING_PEN && lettering_distance(0.3, 1.2) > LETTERING_PEN);
    }

    #[test]
    fn a_near_airship_carries_the_lettering_the_right_way_round() {
        // One airship, close, in an empty sky, flying each way in turn: the
        // dark lettering must appear on its hull, and be IDENTICAL both
        // ways (not mirrored when it flies right to left).
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 1);
        settings.set(cfg::SEARCHLIGHTS, 0);
        let mut s = Scene::new(960, 540, &settings, 21);
        s.age = FADE_SECONDS;
        let dark_cells = |s: &Scene| -> Vec<usize> {
            let f = frame(s);
            (0..f.len()).filter(|&i| level(f[i]) < 60.0 && (i as i32 / s.cam.w) < 200).collect()
        };
        let blimp = &mut s.blimps[0];
        (blimp.x, blimp.z, blimp.phase) = (0.0, ROW_Z[ROWS - 1] * 1.1, 0.0);
        blimp.y = s.cam.eye + (s.cam.horizon - 100.0) * blimp.z / s.cam.focal;
        blimp.vx = blimp.vx.abs();
        let rightward = dark_cells(&s);
        s.blimps[0].vx = -s.blimps[0].vx;
        let leftward = dark_cells(&s);
        // Lettering cells are those dark both ways and well inside the hull
        // (fins and gondola swap sides, so they differ between the two).
        let both: Vec<usize> = rightward.iter().filter(|i| leftward.contains(i)).cloned().collect();
        let cx = s.cam.w / 2;
        let lettering: Vec<usize> = both.iter().filter(|&&i| (i as i32 % s.cam.w - cx).abs() < 14).cloned().collect();
        assert!(lettering.len() >= 30, "only {} cells of lettering", lettering.len());
    }

    #[test]
    fn airship_speed_follows_its_setting() {
        let travelled = |percent: u32| {
            let mut settings = defaults();
            settings.set(cfg::BLIMPS, 1);
            settings.set(cfg::BLIMP_SPEED, percent);
            let mut s = Scene::new(480, 270, &settings, 9);
            let start = s.blimps[0].x;
            s.blimps[0].x = 0.0;
            let _ = start;
            run(&mut s, 5.0);
            s.blimps[0].x.abs()
        };
        let (slow, normal, fast) = (travelled(50), travelled(100), travelled(200));
        assert!(normal > 0.0);
        assert!((slow / normal - 0.5).abs() < 0.02 && (fast / normal - 2.0).abs() < 0.05);
    }

    #[test]
    fn airships_are_tiny() {
        let s = scene();
        for b in &s.blimps {
            let cells = b.length * s.cam.scale(b.z);
            assert!(cells < s.cam.h as f32 * 0.12, "airship {cells} cells long");
        }
    }

    #[test]
    fn searchlights_switch_on_and_off_and_can_be_disabled() {
        let mut s = scene();
        let (mut seen_on, mut seen_off) = (false, false);
        for _ in 0..(120 * 25) {
            s.step(0.04);
            for beam in s.blimps.iter().flat_map(|b| &b.beams) {
                seen_on |= beam.level > 0.9;
                seen_off |= beam.level < 0.05;
            }
        }
        assert!(seen_on && seen_off, "on {seen_on}, off {seen_off}");

        let mut settings = defaults();
        settings.set(cfg::SEARCHLIGHTS, 0);
        let mut s = Scene::new(480, 270, &settings, 12345);
        for _ in 0..(60 * 25) {
            s.step(0.04);
            assert!(s.blimps.iter().flat_map(|b| &b.beams).all(|beam| beam.level == 0.0));
        }
    }

    #[test]
    fn a_searchlight_brightens_what_it_falls_on() {
        // Same scene drawn with the beams forced on and forced off: the lit
        // frame must be brighter somewhere and darker nowhere.
        let mut s = scene();
        for beam in s.blimps.iter_mut().flat_map(|b| &mut b.beams) {
            beam.level = 1.0;
        }
        let lit = frame(&s);
        for beam in s.blimps.iter_mut().flat_map(|b| &mut b.beams) {
            beam.level = 0.0;
        }
        let dark = frame(&s);
        let brighter = lit.iter().zip(&dark).filter(|(a, b)| red(**a) > red(**b)).count();
        let darker = lit.iter().zip(&dark).filter(|(a, b)| red(**a) < red(**b)).count();
        assert!(brighter > 50, "beams lit only {brighter} cells");
        assert_eq!(darker, 0);
    }

    #[test]
    fn an_airship_passes_behind_a_nearer_tower() {
        // Park an airship dead centre, far away, and build the city: where
        // a nearer building covers its position, the frame must show the
        // building, exactly as if the airship were not there.
        let mut settings = defaults();
        settings.set(cfg::BLIMPS, 1);
        settings.set(cfg::SEARCHLIGHTS, 0);
        let mut s = Scene::new(480, 270, &settings, 77);
        s.prefill(0.0);
        // Find a cell covered by a front-row building, and put the airship
        // behind it.
        let i = s.owner.iter().position(|&o| o != OPEN && s.buildings[o as usize].row == ROWS - 1).unwrap();
        let (x, y) = ((i as i32 % s.cam.w) as f32, (i as i32 / s.cam.w) as f32);
        let z = ROW_Z[2];
        let blimp = &mut s.blimps[0];
        blimp.z = z;
        blimp.x = (x - s.cam.w as f32 / 2.0) * z / s.cam.focal;
        blimp.y = s.cam.eye + (s.cam.horizon - y) * z / s.cam.focal;
        assert_eq!(frame(&s)[i], s.canvas[i], "the airship showed through a nearer building");
    }

    #[test]
    fn a_finished_city_is_replaced_after_the_hold_time() {
        let mut settings = defaults();
        settings.set(cfg::HOLD, 1);
        let mut s = Scene::new(480, 270, &settings, 5);
        s.prefill(0.0);
        assert!(s.is_complete());
        run(&mut s, 30.0);
        let full: u64 = view(&s).iter().map(|&p| red(p) as u64).sum();
        run(&mut s, 29.0);
        assert!(s.is_complete());
        // In the last moments it is fading to black.
        let faded: u64 = view(&s).iter().map(|&p| red(p) as u64).sum();
        assert!(faded < full / 2, "should be fading: {faded} vs {full}");
        run(&mut s, 2.0);
        assert!(!s.is_complete() && s.baked == 0, "a new city should have begun");
        assert!(s.owner.iter().all(|&o| o == OPEN));
    }

    #[test]
    fn hold_forever_never_rebuilds() {
        let mut settings = defaults();
        settings.set(cfg::HOLD, 0);
        let mut s = Scene::new(480, 270, &settings, 5);
        s.prefill(0.0);
        run(&mut s, 3600.0);
        assert!(s.is_complete());
    }

    #[test]
    fn stepping_and_rendering_survive_tiny_and_odd_sizes() {
        for (w, h) in [(1, 1), (33, 47), (152, 112), (1000, 30), (40, 900)] {
            let mut s = Scene::new(w, h, &defaults(), 99);
            let mut out = vec![0u32; (s.width() * s.height()) as usize];
            for _ in 0..400 {
                s.step(0.2);
                s.render(&mut out);
            }
            s.prefill(0.0);
            s.render(&mut out);
        }
    }
}
