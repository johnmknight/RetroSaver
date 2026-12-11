//! RetroSaver - shared machinery for a family of Windows screensavers.
//!
//! Each screensaver is its own `.scr` file, because that is how Windows
//! lists them: one entry per file in Screen Saver Settings. All of them are
//! built from this one library, which splits into two halves:
//!
//!   THE HOST - everything that makes a program a screensaver, written once:
//!     app.rs       picks the mode from the command line (/s, /p, /c)
//!     host.rs      windows, timing, drawing, exit-on-input
//!     config.rs    the settings dialog, generated from a table
//!     settings.rs  the options table type and registry storage
//!     sound.rs     optional looping background audio
//!     i18n.rs      translations: which language, and the words in it
//!     rng.rs       a tiny random number generator
//!
//!   THE SAVERS - what is actually drawn, one file each, no Windows code:
//!     savers/skyline.rs   a city at night assembling from window lights
//!     savers/orions.rs    Orion spacecraft flying past, arrays folding
//!     savers/storm.rs     rain and lightning timed to a real storm
//!     savers/gotham.rs    an art-deco city growing under a red sky
//!     savers/lunar.rs     the Moon's real relief passing under an orbit
//!     savers/xmas.rs      Christmas scenes in the style of a 1980s PC
//!
//! The two halves meet at `Saver` and `Spec` below. Each binary in src/bin/
//! is three lines: hand one saver's `Spec` to `app::run`.
//!
//! TO ADD A SCREENSAVER: write savers/<name>.rs exporting a `SPEC`, add a
//! three-line src/bin/<name>.rs, and add one row to scripts\savers.ps1.

pub mod app;
pub mod config;
pub mod host;
pub mod i18n;
pub mod rng;
pub mod savers;
pub mod settings;
pub mod sound;

use settings::{Def, Settings};
use sound::Sound;

/// What the host needs from a running screensaver.
///
/// A saver draws into a low-resolution picture measured in "cells"; the host
/// enlarges each cell to a block of screen pixels. Pixels are 0x00RRGGBB.
pub trait Saver {
    /// Picture size in cells. Fixed for the life of the saver; the host
    /// builds a new one if the window changes size.
    fn width(&self) -> i32;
    fn height(&self) -> i32;

    /// Advance the animation by `dt` seconds.
    fn step(&mut self, dt: f32);

    /// Write the current picture into `out` (width * height pixels).
    fn render(&self, out: &mut [u32]);

    /// Fast-forward so the scene looks established. Used for the small
    /// preview, where a scene that takes minutes to develop would show
    /// nothing. Savers that look right from the first frame can ignore it.
    fn prefill(&mut self, _seconds: f32) {}

    /// Told, right after the saver is made, how many screen pixels make one
    /// "point" on the monitor it is on: 1.0 at 100% display scaling, 1.25 at
    /// 125%. A saver whose sizes are meant in points (as text and the rest
    /// of Windows are) multiplies by this; the rest ignore it. Not called
    /// for the preview pane, whose picture is a shrunk miniature anyway.
    fn screen_scale(&mut self, _pixels_per_point: f32) {}

    /// Told, right after the saver is made, which monitor it is on: `index`
    /// counts from 0, of `count` monitors the screensaver is covering. A
    /// saver that wants each monitor to show something different (another
    /// scene of a show, say) uses it; the rest ignore it, and each monitor
    /// then differs only by its random seed. Not called for the preview
    /// pane or the development window, which are one picture on their own.
    fn monitor(&mut self, _index: usize, _count: usize) {}

    /// Called every frame, before `step`, with how far through the
    /// background track playback is, in seconds - or `None` when no track is
    /// playing. A saver that wants its picture to follow its soundtrack
    /// reads the time from here; the rest ignore it.
    fn track_time(&mut self, _seconds: Option<f32>) {}

    /// How many times the saver's sound effect should be played for things
    /// that happened since this was last called. Asking resets the count.
    /// Savers without an effect leave this alone.
    fn sound_effects(&mut self) -> u32 {
        0
    }

    /// Music the saver has made itself and wants played (or stopped) from
    /// now: asked once a frame, after `step`. Asking takes the request, so
    /// each is given once. Savers with no music of their own leave this
    /// alone. Never asked for the preview pane, which is always silent.
    fn tune(&mut self) -> Option<Tune> {
        None
    }

    /// Put the current picture straight onto `window` (a window handle),
    /// each cell `pixel` screen pixels across, and say whether that was
    /// done. A saver that draws with the graphics card does it here.
    ///
    /// The default does nothing and answers `false`, and so does a saver
    /// whose graphics card has let it down: the host then calls `render`
    /// and puts the pixels on the window itself, which always works.
    fn present(&mut self, _window: isize, _pixel: i32) -> bool {
        false
    }
}

/// A saver's request about music it makes itself (see `Saver::tune`).
pub enum Tune {
    /// Play this from its start, once, in place of whatever tune is
    /// playing: a complete WAV file, header and all, held in memory.
    Play(Vec<u8>),
    /// Stop the tune that is playing.
    Stop,
}

/// Everything that differs between one screensaver and the next.
pub struct Spec {
    /// Window and dialog title.
    pub title: &'static str,
    /// Registry key under HKEY_CURRENT_USER where settings are stored.
    pub registry_key: &'static str,
    /// The user-adjustable options.
    pub defs: &'static [Def],
    /// The translation key (see i18n.rs and lang/en.txt) of a page
    /// explaining what each setting does, opened by a Help button in the
    /// settings dialog; `None` for no Help button.
    pub help: Option<&'static str>,
    /// The translation key of a credit shown on the settings dialog itself,
    /// above the buttons, for data or artwork the saver uses that is
    /// someone else's (NASA's heights and photographs, say). `None` for no
    /// credit line.
    pub credit: Option<&'static str>,
    /// Build a saver for a picture of the given size in cells.
    pub create: fn(width: i32, height: i32, settings: &Settings, seed: u64) -> Box<dyn Saver>,
    /// How many screen pixels each cell should cover, given the settings and
    /// the length in pixels of the screen's shorter side.
    pub pixel_size: fn(settings: &Settings, short_side: i32) -> i32,
    /// Optional looping background sound; `None` for a silent saver.
    pub sound: Option<Sound>,
    /// Optional short sound the saver triggers through
    /// `Saver::sound_effects`; `None` if it has none.
    pub effect: Option<Sound>,
}

/// Convert a Rust string to the null-terminated UTF-16 that Win32 "W"
/// functions take. The returned Vec must outlive any pointer taken from it.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
