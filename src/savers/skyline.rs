//! The skyline simulation. Pure Rust: no Windows types appear in this file,
//! which is what lets `cargo test` exercise it without opening a window.
//!
//! THE TRICK
//! ---------
//! Nothing ever draws a building. Buildings are black on a black sky, so they
//! are invisible. All you ever see is:
//!
//!   - window lights, which can only appear INSIDE a building, and
//!   - stars, which can only appear in open sky.
//!
//! Three things happen continuously, each at its own rate:
//!
//!   lights  a random window somewhere in the city switches on
//!   stars   a random speck of sky becomes a star
//!   rain    a small black blot lands somewhere at random and wipes out
//!           whatever lights or stars were under it
//!
//! Lights and stars add; rain removes. The picture settles where the two
//! balance, and keeps shimmering there forever instead of filling solid.
//! The skyline emerges purely from where lights are and are not allowed.
//!
//! WHERE THE RULES COME FROM
//! -------------------------
//! No documentation of the original early-90s module could be found, so the
//! rules follow what a 2010 Windows recreation (evangreen/starryn) does:
//! buildings made of 8x8 tiles in several window styles, heights skewed
//! short by squaring a random number, buildings overlapping in depth, lights
//! and stars arriving at a steady rate, black "rain" erasing them, a red
//! flasher on the tallest roof, and occasional shooting stars. Only the rules
//! were taken; all code, tile patterns and numbers here are our own.
//!
//! UNITS
//! -----
//! Everything is measured in "cells". A cell is one pixel of this module's
//! own low-resolution picture; the host blows each cell up to several screen
//! pixels. Every rate below is per cell of picture area, so the scene fills
//! at the same pace and to the same density on any size of monitor.

use crate::host::auto_pixel;
use crate::rng::Rng;
use crate::settings::{Def, Kind, Settings};
use crate::sound::Sound;
use crate::{Saver, Spec};

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

/// Positions in `DEFS`, named so call sites read `get(cfg::HEIGHT)`.
mod cfg {
    pub const SPEED: usize = 0;
    pub const HEIGHT: usize = 1;
    pub const BUILDINGS: usize = 2;
    pub const LIGHTS: usize = 3;
    pub const STARS: usize = 4;
    pub const METEORS: usize = 5;
    pub const FLASHER: usize = 6;
    pub const PIXEL: usize = 7;
    pub const NEW_CITY: usize = 8;
    pub const SOUND: usize = 9;
    pub const VOLUME: usize = 10;
}

/// Building height, building count, the pace of lights and stars, and the
/// flasher are the controls other recreations of the original module agree
/// on. The remaining rows are additions.
static DEFS: [Def; 11] = [
    Def { key: "Speed", label: "Speed", kind: Kind::Slider,
          min: 10, max: 300, default: 100, unit: "%", zero_means: None },
    Def { key: "BuildingHeight", label: "Building height", kind: Kind::Slider,
          min: 10, max: 90, default: 35, unit: "%", zero_means: None },
    Def { key: "Buildings", label: "Buildings", kind: Kind::Slider,
          min: 10, max: 300, default: 70, unit: "", zero_means: None },
    Def { key: "Lights", label: "Window lights", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("None") },
    Def { key: "Stars", label: "Stars", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("None") },
    Def { key: "ShootingStars", label: "Shooting stars", kind: Kind::Slider,
          min: 0, max: 20, default: 5, unit: " / min", zero_means: Some("None") },
    Def { key: "Flasher", label: "Rooftop flasher", kind: Kind::Toggle,
          min: 0, max: 1, default: 1, unit: "", zero_means: None },
    Def { key: "PixelSize", label: "Pixel size", kind: Kind::Slider,
          min: 0, max: 8, default: 0, unit: " px", zero_means: Some("Auto") },
    Def { key: "NewCityMinutes", label: "New city every", kind: Kind::Slider,
          min: 0, max: 60, default: 20, unit: " min", zero_means: Some("Never") },
    // Off by default: a screensaver that starts making noise in an empty
    // room, unasked, is a surprise nobody wants.
    Def { key: "Sound", label: "City sound", kind: Kind::Toggle,
          min: 0, max: 1, default: 0, unit: "", zero_means: None },
    Def { key: "Volume", label: "Volume", kind: Kind::Slider,
          min: 0, max: 100, default: 40, unit: "%", zero_means: Some("Mute") },
];

const REGISTRY_KEY: &str = "Software\\RetroSaver\\Skyline";

/// With "Pixel size" on Auto, aim for a picture about this many cells along
/// the screen's shorter side: 2 screen pixels per cell at 1080p, 4 at 4K.
const AUTO_SHORT_SIDE_CELLS: f32 = 540.0;

fn pixel_size(settings: &Settings, short_side: i32) -> i32 {
    match settings.get(cfg::PIXEL) as i32 {
        0 => auto_pixel(short_side, AUTO_SHORT_SIDE_CELLS),
        chosen => chosen,
    }
}

fn create(w: i32, h: i32, settings: &Settings, seed: u64) -> Box<dyn Saver> {
    Box::new(Scene::new(w, h, settings, seed))
}

/// What the host needs to know to run this screensaver.
pub static SPEC: Spec = Spec {
    title: "RetroSaver Skyline",
    registry_key: REGISTRY_KEY,
    defs: &DEFS,
    help: Some("Skyline.help"),
    credit: None,
    create,
    pixel_size,
    // A five-minute loop of city ambience, shipped beside the .scr.
    sound: Some(Sound {
        file: "NYC-Soundscape-5min.mp3",
        enabled: |settings| settings.get(cfg::SOUND) != 0,
        volume: |settings| settings.get(cfg::VOLUME),
    }),
    effect: None,
};

/// Buildings are measured in tiles of this many cells, and window patterns
/// repeat on the same grid.
pub const TILE: i32 = 8;

const MIN_WIDTH_TILES: i32 = 5;
const MAX_WIDTH_TILES: i32 = 18;
const STYLE_COUNT: u8 = 6;

/// Marks a cell of open sky in the `owner` map.
const SKY: u16 = u16::MAX;

// Colours are 0x00RRGGBB, the layout a 32-bit Windows bitmap expects.
const BLACK: u32 = 0x0000_0000;
const WINDOW_LIGHT: u32 = 0x00FF_D84A;
const FLASHER_RED: u32 = 0x00E0_1810;

// Rates at Speed = 100%, per cell of picture, per second.
//
// RAIN sets the pace of everything: with blots averaging about 18 cells, any
// given cell is wiped roughly once every three minutes, and that is also how
// long the city takes to come up from black. LIGHTS and STARS then set how
// full things are when arrivals and wipes balance: about 60% of windows lit
// and about one sky cell in 170 a star.
const LIGHTS_PER_CELL_SEC: f32 = 1.8e-4;
const STARS_PER_CELL_SEC: f32 = 3.0e-5;
const RAIN_PER_CELL_SEC: f32 = 2.85e-4;
const RAIN_MIN_SIZE: i32 = 2;
// Kept small on purpose: large blots leave visibly round holes in a lit
// building, which reads as damage rather than as lights going out.
const RAIN_MAX_SIZE: i32 = 8;

const FLASHER_PERIOD: f32 = 1.7; // seconds for one on/off cycle
const FADE_SECONDS: f32 = 2.0; // fade to black before a new city
const METEOR_TRAIL: i32 = 14; // cells of glowing tail

/// Building count is specified for a picture this many cells wide and scaled
/// to the real width, so "100 buildings" looks equally crowded everywhere.
const REFERENCE_WIDTH: f32 = 1920.0;

struct Building {
    /// Left edge in cells. May be negative: buildings can hang off-screen.
    x: i32,
    /// Row of the roof. y grows downward, so a smaller `top` is taller.
    top: i32,
    width: i32,
    style: u8,
}

/// Is the cell at tile-relative position (tx, ty) a window in this style?
///
/// `tx` counts cells from the building's own left edge and `ty` counts cells
/// UP from the ground, both wrapped to 0..8, so every building's pattern
/// starts cleanly at its own corner. These six patterns are what give
/// buildings distinct characters even though each is only a rectangle.
fn is_window(style: u8, tx: i32, ty: i32) -> bool {
    match style {
        // Fine grid of single lights - the classic.
        0 => tx % 2 == 1 && ty % 2 == 1,
        // Square 2x2 windows.
        1 => matches!(tx % 4, 1 | 2) && matches!(ty % 4, 1 | 2),
        // Horizontal ribbon windows, one band per half tile.
        2 => tx != 0 && tx != 7 && ty % 4 == 1,
        // Tall vertical strips of glass.
        3 => matches!(tx % 4, 1 | 2) && ty != 0,
        // Sparse single lights: an older, darker building.
        4 => tx % 4 == 1 && ty % 4 == 1,
        // Wide office windows.
        _ => tx % 4 != 0 && matches!(ty % 4, 1 | 2),
    }
}

struct Meteor {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// Seconds of flight left.
    life: f32,
}

pub struct Scene {
    w: i32,
    h: i32,
    /// The lasting picture: every light and star currently on.
    pixels: Vec<u32>,
    /// For each cell, the index of the building in front there, or SKY.
    owner: Vec<u16>,
    buildings: Vec<Building>,
    /// Row of the tallest roof. Lights are only ever aimed below this line,
    /// which keeps attempts from being wasted on empty sky.
    band_top: i32,
    flasher: Option<(i32, i32)>,
    meteor: Option<Meteor>,
    meteor_wait: f32,

    // Fractional events carried between frames. At 25 frames a second a rate
    // of, say, 10 events a second is 0.4 per frame; without carrying the
    // remainder that would round down to nothing, forever.
    light_debt: f32,
    star_debt: f32,
    rain_debt: f32,

    age: f32,
    rng: Rng,
    settings: Settings,
}

impl Scene {
    /// Build a new, dark city for a picture `w` x `h` cells.
    pub fn new(w: i32, h: i32, settings: &Settings, seed: u64) -> Scene {
        let w = w.max(TILE * 4);
        let h = h.max(TILE * 4);
        let mut scene = Scene {
            w,
            h,
            pixels: vec![BLACK; (w * h) as usize],
            owner: vec![SKY; (w * h) as usize],
            buildings: Vec::new(),
            band_top: h,
            flasher: None,
            meteor: None,
            meteor_wait: 0.0,
            light_debt: 0.0,
            star_debt: 0.0,
            rain_debt: 0.0,
            age: 0.0,
            rng: Rng::new(seed),
            settings: settings.clone(),
        };
        scene.rebuild();
        scene
    }

    pub fn width(&self) -> i32 {
        self.w
    }

    pub fn height(&self) -> i32 {
        self.h
    }

    /// Throw away the current city and lay out a new one, starting dark.
    fn rebuild(&mut self) {
        self.pixels.fill(BLACK);
        self.owner.fill(SKY);
        self.buildings.clear();
        self.meteor = None;
        self.age = 0.0;
        self.light_debt = 0.0;
        self.star_debt = 0.0;
        self.rain_debt = 0.0;

        let (w, h) = (self.w, self.h);
        let max_tiles = (h * self.settings.get(cfg::HEIGHT) as i32 / 100 / TILE).max(1);
        let count = ((self.settings.get(cfg::BUILDINGS) as f32 * w as f32 / REFERENCE_WIDTH)
            .round() as usize)
            .clamp(1, SKY as usize - 1);

        for index in 0..count {
            // Squaring a 0..1 random number skews it toward zero: most
            // buildings come out short, with the occasional tower. Uniform
            // heights would look like a bar chart, not a city.
            let r = self.rng.unit();
            let height = ((r * r * max_tiles as f32) as i32 + 1) * TILE;
            let width = self.rng.range(MIN_WIDTH_TILES, MAX_WIDTH_TILES + 1) * TILE;
            // Anywhere from fully visible to hanging off either edge.
            let x = self.rng.range(-width + TILE, w - TILE);
            let top = (h - height).max(0);
            let style = self.rng.range(0, STYLE_COUNT as i32) as u8;

            // Claim this building's cells. Later buildings overwrite earlier
            // ones, so list order is depth order: the last one is in front.
            // A short building in front hides the base of a tall one behind,
            // which is what makes the skyline read as having depth.
            for cy in top..h {
                let row = (cy * w) as usize;
                for cx in x.max(0)..(x + width).min(w) {
                    self.owner[row + cx as usize] = index as u16;
                }
            }
            self.buildings.push(Building { x, top, width, style });
        }

        self.band_top = self.buildings.iter().map(|b| b.top).min().unwrap_or(h);

        // The flasher sits just above the middle of the tallest roof, as if
        // on a mast too thin to see.
        self.flasher = None;
        if self.settings.get(cfg::FLASHER) != 0 {
            if let Some(b) = self.buildings.iter().min_by_key(|b| b.top) {
                let x = (b.x + b.width / 2).clamp(0, w - 1);
                let y = b.top - 3;
                if y >= 0 {
                    self.flasher = Some((x, y));
                }
            }
        }

        self.meteor_wait = self.next_meteor_wait();
    }

    fn next_meteor_wait(&mut self) -> f32 {
        let per_minute = self.settings.get(cfg::METEORS) as f32;
        if per_minute <= 0.0 {
            return f32::INFINITY;
        }
        // Irregular gaps that average out to the requested rate.
        self.rng.between(0.3, 1.7) * 60.0 / per_minute
    }

    fn index(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    // ----- the three continuous processes ---------------------------------

    /// Switch on one window light. Picks random cells until one lands on a
    /// window position; gives up after a few tries so an almost empty city
    /// cannot stall the frame.
    fn add_light(&mut self) {
        if self.band_top >= self.h {
            return;
        }
        for _ in 0..12 {
            let x = self.rng.range(0, self.w);
            let y = self.rng.range(self.band_top, self.h);
            let i = self.index(x, y);
            let owner = self.owner[i];
            if owner == SKY {
                continue;
            }
            let b = &self.buildings[owner as usize];
            // rem_euclid, not %, because b.x can be negative and Rust's %
            // would then give a negative remainder.
            let tx = (x - b.x).rem_euclid(TILE);
            let ty = (self.h - 1 - y).rem_euclid(TILE);
            if is_window(b.style, tx, ty) {
                self.pixels[i] = WINDOW_LIGHT;
                return;
            }
        }
    }

    /// Light one star, if the randomly chosen cell is open sky.
    fn add_star(&mut self) {
        let x = self.rng.range(0, self.w);
        let y = self.rng.range(0, self.h);
        let i = self.index(x, y);
        if self.owner[i] != SKY {
            return;
        }
        // Squaring skews toward dim: a sky of uniformly bright dots looks
        // like noise, while mostly-faint with a few bright reads as stars.
        let r = self.rng.unit();
        let level = 60 + (r * r * 195.0) as u32;
        // Mostly neutral white; a few slightly blue or slightly warm.
        let (red, green, blue) = match self.rng.range(0, 10) {
            0 => (level * 3 / 4, level * 7 / 8, level),
            1 => (level, level * 7 / 8, level * 3 / 4),
            _ => (level, level, level),
        };
        self.pixels[i] = (red << 16) | (green << 8) | blue;
    }

    /// Drop one black blot, wiping any lights or stars beneath it.
    fn add_rain(&mut self) {
        let size = self.rng.range(RAIN_MIN_SIZE, RAIN_MAX_SIZE);
        let radius = size as f32 / 2.0;
        let cx = self.rng.range(0, self.w) as f32;
        let cy = self.rng.range(0, self.h) as f32;
        let reach = radius.ceil() as i32;
        for y in (cy as i32 - reach).max(0)..=(cy as i32 + reach).min(self.h - 1) {
            for x in (cx as i32 - reach).max(0)..=(cx as i32 + reach).min(self.w - 1) {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                if dx * dx + dy * dy <= radius * radius {
                    let i = self.index(x, y);
                    self.pixels[i] = BLACK;
                }
            }
        }
    }

    // ----- time ------------------------------------------------------------

    /// Advance the simulation by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.age += dt;

        let new_city_after = self.settings.get(cfg::NEW_CITY) as f32 * 60.0;
        if new_city_after > 0.0 && self.age >= new_city_after {
            self.rebuild();
            return;
        }

        // Speed scales all three processes together, so it changes how fast
        // the scene evolves without changing how full it ends up. The Lights
        // and Stars settings scale only arrivals, which changes fullness.
        let cells = (self.w * self.h) as f32;
        let pace = cells * dt * self.settings.get(cfg::SPEED) as f32 / 100.0;
        self.light_debt += pace * LIGHTS_PER_CELL_SEC * self.settings.get(cfg::LIGHTS) as f32 / 100.0;
        self.star_debt += pace * STARS_PER_CELL_SEC * self.settings.get(cfg::STARS) as f32 / 100.0;
        self.rain_debt += pace * RAIN_PER_CELL_SEC;

        while self.rain_debt >= 1.0 {
            self.add_rain();
            self.rain_debt -= 1.0;
        }
        while self.light_debt >= 1.0 {
            self.add_light();
            self.light_debt -= 1.0;
        }
        while self.star_debt >= 1.0 {
            self.add_star();
            self.star_debt -= 1.0;
        }

        self.step_meteor(dt);
    }

    fn step_meteor(&mut self, dt: f32) {
        if let Some(m) = &mut self.meteor {
            m.x += m.vx * dt;
            m.y += m.vy * dt;
            m.life -= dt;
            let (x, y) = (m.x as i32, m.y as i32);
            let off_screen = x < 0 || x >= self.w || y < 0 || y >= self.h;
            // Burn out on leaving the picture or passing behind a building.
            if m.life <= 0.0 || off_screen || self.owner[(y * self.w + x) as usize] != SKY {
                self.meteor = None;
                self.meteor_wait = self.next_meteor_wait();
            }
            return;
        }

        self.meteor_wait -= dt;
        if self.meteor_wait <= 0.0 {
            // Start in the upper sky, travelling mostly sideways and a
            // little downward - a grazing streak rather than a falling rock.
            let direction = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let speed = self.rng.between(0.12, 0.35) * self.w as f32;
            let slope = self.rng.between(0.15, 0.6);
            self.meteor = Some(Meteor {
                x: self.rng.between(0.1, 0.9) * self.w as f32,
                y: self.rng.between(0.0, 0.3) * self.h as f32,
                vx: direction * speed,
                vy: speed * slope,
                life: self.rng.between(0.3, 1.0),
            });
        }
    }

    /// Run the simulation forward without drawing, so the city is already
    /// formed. The small preview in Windows' Screen Saver Settings uses this:
    /// a preview that stays black for three minutes tells you nothing.
    pub fn prefill(&mut self, seconds: f32) {
        // Suspend "new city" and meteors during the fast-forward by stepping
        // only the three accumulating processes.
        let saved_age = self.age;
        let saved_wait = self.meteor_wait;
        let mut remaining = seconds;
        while remaining > 0.0 {
            self.age = 0.0;
            self.meteor_wait = f32::INFINITY;
            self.step(0.5);
            remaining -= 0.5;
        }
        self.age = saved_age;
        self.meteor_wait = saved_wait;
    }

    // ----- drawing ---------------------------------------------------------

    /// Write the current frame into `out` (w*h pixels, 0x00RRGGBB).
    ///
    /// The lasting picture is copied, then the two things that move - the
    /// flasher and any shooting star - are drawn on top of the copy. Because
    /// they never touch the lasting picture, nothing has to be "un-drawn"
    /// when they move on.
    pub fn render(&self, out: &mut [u32]) {
        out.copy_from_slice(&self.pixels);

        if let Some((x, y)) = self.flasher {
            // On for the first half of each cycle.
            if self.age % FLASHER_PERIOD < FLASHER_PERIOD / 2.0 {
                out[self.index(x, y)] = FLASHER_RED;
            }
        }

        if let Some(m) = &self.meteor {
            // Walk backwards from the head along the direction of travel,
            // dimming with distance, to draw the tail.
            let length = (m.vx * m.vx + m.vy * m.vy).sqrt().max(1.0);
            let (ux, uy) = (m.vx / length, m.vy / length);
            for step in 0..METEOR_TRAIL {
                let x = (m.x - ux * step as f32) as i32;
                let y = (m.y - uy * step as f32) as i32;
                if x < 0 || x >= self.w || y < 0 || y >= self.h {
                    continue;
                }
                let i = self.index(x, y);
                if self.owner[i] != SKY {
                    continue;
                }
                let glow = 255 - (step * 215 / METEOR_TRAIL) as u32;
                out[i] = (glow << 16) | (glow << 8) | glow;
            }
        }

        // Fade to black over the last moments before a new city.
        let new_city_after = self.settings.get(cfg::NEW_CITY) as f32 * 60.0;
        let left = new_city_after - self.age;
        if new_city_after > 0.0 && left < FADE_SECONDS {
            let keep = ((left / FADE_SECONDS).clamp(0.0, 1.0) * 256.0) as u32;
            for p in out.iter_mut() {
                let r = ((*p >> 16) & 0xFF) * keep >> 8;
                let g = ((*p >> 8) & 0xFF) * keep >> 8;
                let b = (*p & 0xFF) * keep >> 8;
                *p = (r << 16) | (g << 8) | b;
            }
        }
    }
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

    fn defaults() -> Settings {
        Settings::defaults(&DEFS, REGISTRY_KEY)
    }

    fn scene() -> Scene {
        Scene::new(480, 270, &defaults(), 12345)
    }

    #[test]
    fn a_new_city_starts_dark() {
        assert!(scene().pixels.iter().all(|&p| p == BLACK));
    }

    #[test]
    fn lights_only_ever_appear_on_window_cells_of_buildings() {
        let mut s = scene();
        s.prefill(600.0);
        let mut lit = 0;
        for y in 0..s.h {
            for x in 0..s.w {
                let i = s.index(x, y);
                if s.pixels[i] != WINDOW_LIGHT {
                    continue;
                }
                lit += 1;
                let owner = s.owner[i];
                assert_ne!(owner, SKY, "window light in open sky at {x},{y}");
                let b = &s.buildings[owner as usize];
                let tx = (x - b.x).rem_euclid(TILE);
                let ty = (s.h - 1 - y).rem_euclid(TILE);
                assert!(is_window(b.style, tx, ty), "light off the grid at {x},{y}");
            }
        }
        assert!(lit > 500, "expected a lit city, found only {lit} lights");
    }

    #[test]
    fn stars_only_ever_appear_in_open_sky() {
        let mut s = scene();
        s.prefill(600.0);
        let mut stars = 0;
        for i in 0..s.pixels.len() {
            if s.pixels[i] != BLACK && s.pixels[i] != WINDOW_LIGHT {
                stars += 1;
                assert_eq!(s.owner[i], SKY);
            }
        }
        assert!(stars > 100, "expected a starry sky, found only {stars} stars");
    }

    #[test]
    fn rain_keeps_the_city_from_filling_solid() {
        // After a very long run some windows must still be dark, or the
        // scene would have frozen into a solid block of light.
        let mut s = scene();
        s.prefill(3600.0);
        let mut windows = 0;
        let mut lit = 0;
        for y in 0..s.h {
            for x in 0..s.w {
                let i = s.index(x, y);
                let owner = s.owner[i];
                if owner == SKY {
                    continue;
                }
                let b = &s.buildings[owner as usize];
                if is_window(b.style, (x - b.x).rem_euclid(TILE), (s.h - 1 - y).rem_euclid(TILE)) {
                    windows += 1;
                    if s.pixels[i] == WINDOW_LIGHT {
                        lit += 1;
                    }
                }
            }
        }
        let fraction = lit as f32 / windows as f32;
        assert!(fraction > 0.25 && fraction < 0.9, "lit fraction {fraction}");
    }

    #[test]
    fn building_height_setting_limits_the_skyline() {
        let mut settings = defaults();
        settings.set(cfg::HEIGHT, 20);
        let s = Scene::new(480, 270, &settings, 7);
        // Nothing may rise above 20% of the picture, plus the one tile every
        // building is guaranteed.
        let limit = s.h - (s.h * 20 / 100 + TILE);
        assert!(s.band_top >= limit, "roof at {} above limit {}", s.band_top, limit);
    }

    #[test]
    fn stepping_and_rendering_survive_tiny_and_odd_sizes() {
        for (w, h) in [(1, 1), (33, 47), (152, 112), (1000, 30)] {
            let mut s = Scene::new(w, h, &defaults(), 99);
            let mut frame = vec![0u32; (s.width() * s.height()) as usize];
            for _ in 0..200 {
                s.step(0.04);
                s.render(&mut frame);
            }
        }
    }

    #[test]
    fn a_new_city_replaces_the_old_one_on_schedule() {
        let mut settings = defaults();
        settings.set(cfg::NEW_CITY, 1);
        let mut s = Scene::new(480, 270, &settings, 5);
        for _ in 0..(59 * 25) {
            s.step(0.04);
        }
        assert!(s.pixels.iter().any(|&p| p != BLACK));
        for _ in 0..(2 * 25) {
            s.step(0.04);
        }
        assert!(s.age < 2.0, "city should have been rebuilt, age {}", s.age);
    }
}
