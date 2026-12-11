//! Retro PC Christmas: a show of Christmas scenes in the style of a
//! late-1980s PC, one after another, like the Christmas demos and electronic
//! Christmas cards that ran in shop windows then.
//!
//! WHAT IT IS MODELLED ON
//!   The structure is that of Commodore's 1982 dealer demo and the cards the
//!   PC game companies sent out a few years later: a greeting card, a run of
//!   self-contained scenes, a closing card, and round again. The look is the
//!   PC one of about 1988: 320 x 200 cells, the 16 EGA colours, extra shades
//!   by dithering, and a white bar across the top.
//!   Only the ideas are taken. Every picture here is drawn for this
//!   screensaver, by the code in this folder; nothing is copied from those
//!   programs.
//!
//! HOW IT IS BUILT
//!   xmas/ega.rs        the drawing kit: canvas, colours, shapes, letters, snow
//!   xmas/<scene>.rs    one file per scene; each exports `new(seed, snow)`
//!   this file          the show: which scene is up, the change between
//!                      scenes, the title bar, and fitting the picture to
//!                      whatever size the host asks for
//!
//! SCREENS WIDER THAN THE OLD ONE
//!   The picture is always 200 cells tall, and each cell a whole number of
//!   screen pixels, so the dithering stays crisp. On a 4:3 or 16:10 screen
//!   that makes it 320 cells wide, as it was in 1988. A wider screen has
//!   room for more columns: 384 on a 16:9 monitor, about 730 on a 32:9 one.
//!   Every scene draws a wider picture to fill them (see `Scene::width`),
//!   keeping its subject in the middle 320 columns that every screen shows
//!   and carrying its setting on either side: more street, more
//!   countryside, more of the room, more of the church wall. (A scene that
//!   did not say how wide it draws would be shown 320 wide in the middle,
//!   with black either side: that is how a new scene starts out.)
//!
//! A MONITOR TURNED ON ITS SIDE
//!   A portrait screen is the other way about: 1080 x 1920 pixels at 5 to a
//!   cell is 216 cells across and 384 down, too narrow for the old picture
//!   and nearly twice as tall. There each scene draws a picture of exactly
//!   that size: its subject as it always was, kept in the middle, with the
//!   setting carried on above and below it (a tall night sky, a high wall,
//!   more floor) in place of the wings. See `ega::Canvas` for how one set
//!   of numbers serves every shape of screen.
//!
//! MUSIC
//!   With Music on, a scene that has a carol (carols.rs) plays it, in three
//!   square-wave voices (synth.rs), and lasts as long as the carol does
//!   instead of the Scene length: once through, or as many times as comes
//!   nearest to that length. The scene is also told how many notes of the
//!   tune have been struck (`Scene::beat`), and can move on them, as the
//!   1982 demo stepped its animations on every note. The carol is worked
//!   out here, as sound in memory; playing it is the host's job
//!   (`Saver::tune`). With several monitors every one keeps the same time,
//!   but only the first makes the sound, since each shows a different
//!   scene and there is one set of loudspeakers.
//!
//! SEVERAL MONITORS
//!   Each monitor runs the same show, but starts it at a different scene
//!   (see `Saver::monitor`), so no two show the same picture at once.
//!
//! TO ADD A SCENE: write xmas/<name>.rs with a `new`, and add a row to
//! `SCENES` below.

pub mod carols;
pub mod ega;
pub mod synth;

mod closing;
mod fireplace;
mod snowman;
mod street;
mod title;
mod tree;
mod window;

use crate::settings::{Def, Kind, Settings};
use crate::{Saver, Spec};
use ega::{Canvas, EGA, H, W};

/// One picture of the show. A scene knows nothing about the others, the
/// title bar or the screen: it is asked to move on by a little time, and to
/// draw itself, whole, into a canvas.
pub trait Scene {
    /// How wide a canvas this scene draws on, in cells. A scene composed
    /// only for the old screen leaves this alone and is given a 320 x 200
    /// canvas. One that can fill a wider screen answers with the width it
    /// was made for (the `width` handed to its maker), and is given a canvas
    /// that wide: see `ega::Canvas` for how the extra columns are numbered.
    fn width(&self) -> i32 {
        W
    }
    /// An empty canvas of the size and placing this scene draws on (see
    /// `ega::Canvas::fit`). A scene that fills a wide screen need not say:
    /// it gets one as wide as `width`. One that also fills a tall screen
    /// answers with its own, since only it knows which part of the old
    /// picture it keeps in view there.
    fn canvas(&self) -> Canvas {
        Canvas::wide(self.width())
    }
    /// Told before each `step`, when the scene's carol is playing, how many
    /// notes of its tune have been struck so far; `None` when there is no
    /// music. A scene that wants something to move on the notes uses the
    /// number in place of its own clock; the rest ignore it.
    fn beat(&mut self, _notes: Option<i32>) {}
    /// Advance the scene's animation by `dt` seconds.
    fn step(&mut self, dt: f32);
    /// Draw the whole picture. Called once a frame; a scene with a lot of
    /// still detail draws that once, keeps it, and copies it in here.
    fn draw(&self, c: &mut Canvas);
}

/// Makes a scene. `seed` varies the details from one showing to the next;
/// `snow` is the Snow setting as a multiple (1.0 is the default amount);
/// `width` and `height` are the size in cells of the picture the screen
/// wants: 320 or more by 200 on a landscape screen, and something like 216
/// by 384 on a portrait one.
type Maker = fn(seed: u64, snow: f32, width: i32, height: i32) -> Box<dyn Scene>;

/// Every scene: its name (for the example program that renders one alone)
/// and how to make it. The first is the opening card and the last the
/// closing card; they keep those places even when the rest are shuffled.
pub const SCENES: [(&str, Maker); 7] = [
    ("title", title::new),
    ("street", street::new),
    ("window", window::new),
    ("tree", tree::new),
    ("snowman", snowman::new),
    ("fireplace", fireplace::new),
    ("closing", closing::new),
];

/// Make one scene by name, for looking at it on its own.
///
/// The size is taken as the show would take it (see `picture_size`): a size
/// no scene can be drawn at gives the old 320 x 200.
pub fn scene_by_name(name: &str, seed: u64, snow: f32, width: i32, height: i32) -> Option<Box<dyn Scene>> {
    let (w, h) = picture_size(width, height);
    SCENES.iter().find(|(n, _)| *n == name).map(|(_, make)| make(seed, snow, w, h))
}

/// The narrowest a portrait picture can be and still hold the greeting on
/// the opening card.
const PORTRAIT_MIN_W: i32 = 180;

/// The size of picture to draw on a screen of `w` by `h` cells.
///
///   * Taller than wide (a monitor on its side), and at least 180 cells
///     across: the whole screen.
///   * Otherwise, with room for the old 320 x 200: as wide as the screen and
///     200 tall. Any rows to spare are left black, above and below.
///   * Otherwise (the preview pane): the old 320 x 200, which `render` then
///     shrinks to fit.
pub fn picture_size(w: i32, h: i32) -> (i32, i32) {
    if h > w && w >= PORTRAIT_MIN_W && h >= H {
        (w, h)
    } else if w >= W && h >= H {
        (w, H)
    } else {
        (W, H)
    }
}

/// The greeting in the bar across the top of every scene. It is part of the
/// picture, in the picture's own letters, and is not translated.
const GREETING: &str = "Merry Christmas";

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

mod cfg {
    pub const SCENE_SECONDS: usize = 0;
    pub const SNOW: usize = 1;
    pub const SHUFFLE: usize = 2;
    pub const MUSIC: usize = 3;
    pub const VOLUME: usize = 4;
}

static DEFS: [Def; 5] = [
    Def { key: "SceneSeconds", label: "Scene length", kind: Kind::Slider,
          min: 15, max: 180, default: 45, unit: " s", zero_means: None },
    Def { key: "Snow", label: "Snow", kind: Kind::Slider,
          min: 0, max: 300, default: 100, unit: "%", zero_means: Some("None") },
    Def { key: "Shuffle", label: "Shuffle scenes", kind: Kind::Toggle,
          min: 0, max: 1, default: 0, unit: "", zero_means: None },
    // Off by default, like every RetroSaver sound: a screensaver that
    // starts playing carols in an empty room, unasked, is a surprise nobody
    // wants.
    Def { key: "Music", label: "Music", kind: Kind::Toggle,
          min: 0, max: 1, default: 0, unit: "", zero_means: None },
    Def { key: "Volume", label: "Volume", kind: Kind::Slider,
          min: 0, max: 100, default: 40, unit: "%", zero_means: Some("Mute") },
];

const REGISTRY_KEY: &str = "Software\\RetroSaver\\RetroPCChristmas";

/// As many screen pixels per cell as will fit 200 rows on the screen: 5 at
/// 1080p, 7 at 1440p, 10 at 4K. The picture then fills the height, and is
/// as many cells wide as the screen has room for. (On a monitor turned on
/// its side the shorter side is its width, and the same sum gives cells of
/// the same size as it would the right way up: 216 across and 384 down.)
fn pixel_size(_settings: &Settings, short_side: i32) -> i32 {
    (short_side / H).max(1)
}

/// The seed the scenes are shuffled with. It is the first window's, and
/// every later window (one per monitor) uses it too: the monitors then all
/// run the same order, each from a different place in it, and so never land
/// on the same scene. Left to its own seed, each would shuffle differently.
static ORDER_SEED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

/// FOR TRYING A SCENE OUT: set this environment variable to a scene's name
/// (`tree`, say) before starting the screensaver, and the show begins with
/// that scene instead of the opening card. Without it, hearing the tree's
/// carol means sitting through three scenes first. Nothing sets it in
/// ordinary use.
const START_VARIABLE: &str = "RETROSAVER_XMAS_SCENE";

fn create(w: i32, h: i32, settings: &Settings, seed: u64) -> Box<dyn Saver> {
    let mut show = Xmas::with_order(w, h, settings, seed, *ORDER_SEED.get_or_init(|| seed));
    if let Ok(name) = std::env::var(START_VARIABLE) {
        show.start_with(&name);
    }
    Box::new(show)
}

/// What the host needs to know to run this screensaver.
pub static SPEC: Spec = Spec {
    title: "RetroSaver Retro PC Christmas",
    registry_key: REGISTRY_KEY,
    defs: &DEFS,
    help: Some("RetroPCChristmas.help"),
    credit: None,
    create,
    pixel_size,
    sound: None,
    effect: None,
};

// ---------------------------------------------------------------------------
// The show
// ---------------------------------------------------------------------------

/// Seconds a change from one scene to the next takes.
const CHANGE_SECONDS: f32 = 1.6;

/// The opening and closing cards are shorter than the scenes between them:
/// this share of the Scene length setting.
const CARD_SHARE: f32 = 0.6;

/// How one scene gives way to the next. The 1982 demo had a different showy
/// change into each picture; these are in that spirit.
#[derive(Clone, Copy)]
enum Change {
    /// The new picture appears in small squares, in a scattered order.
    Dissolve,
    /// The new picture grows as a rectangle from the middle.
    Grow,
    /// Horizontal slats open, like a blind.
    Blinds,
}

const CHANGES: [Change; 3] = [Change::Dissolve, Change::Grow, Change::Blinds];

/// Is the cell (x, y) showing the new picture yet, `p` (0 to 1) of the way
/// through a change?
///
/// `x` counts from the picture's own left edge, and `w` is how wide the
/// picture is, so a change covers the whole of a wide screen.
///
/// `y` likewise counts from the picture's own top, and `h` is its height.
fn revealed(change: Change, p: f32, x: i32, y: i32, w: i32, h: i32) -> bool {
    match change {
        Change::Dissolve => ega::hash01(x / 4, y / 4) < p,
        Change::Grow => {
            let fx = (2 * x + 1 - w).abs() as f32 / w as f32;
            let fy = (2 * y + 1 - h).abs() as f32 / h as f32;
            fx.max(fy) < p
        }
        Change::Blinds => (y % 10) as f32 / 10.0 < p,
    }
}

pub struct Xmas {
    /// Size the host asked for, in cells.
    w: i32,
    h: i32,
    seed: u64,
    snow: f32,
    scene_seconds: f32,
    /// The scenes in the order they will be shown, as indexes into `SCENES`.
    order: Vec<usize>,
    /// Where in `order` the show is.
    at: usize,
    /// How many scenes have been started, to vary seeds and changes.
    started: u32,
    scene: Box<dyn Scene>,
    /// Seconds the current scene has been up.
    age: f32,
    /// The last picture of the scene before, kept while the new one takes
    /// over from it.
    before: Canvas,
    /// The picture as it is this frame, title bar and all: `wide` by `tall`
    /// cells.
    frame: Canvas,
    /// Scratch space for the current scene's own drawing: the size that
    /// scene draws, which is the picture's or the old 320 x 200.
    fresh: Canvas,
    /// Size of the picture in cells (see `picture_size`).
    wide: i32,
    tall: i32,
    /// Is Music on? It decides how long a scene with a carol lasts, on
    /// every monitor alike.
    music: bool,
    /// The Volume setting, 0 to 100.
    volume: u32,
    /// Does this show make the sound? Only one does: see `Saver::monitor`.
    plays: bool,
    /// What the host is to be told about the music, the next time it asks.
    request: Option<crate::Tune>,
}

impl Xmas {
    pub fn new(w: i32, h: i32, settings: &Settings, seed: u64) -> Self {
        Xmas::with_order(w, h, settings, seed, seed)
    }

    /// As `new`, with the shuffle decided by `order_seed` and not by `seed`,
    /// so that several shows can be made to run the same order.
    pub fn with_order(w: i32, h: i32, settings: &Settings, seed: u64, order_seed: u64) -> Self {
        let snow = settings.get(cfg::SNOW) as f32 / 100.0;
        let (wide, tall) = picture_size(w, h);
        let mut order: Vec<usize> = (0..SCENES.len()).collect();
        if settings.get(cfg::SHUFFLE) != 0 {
            // Shuffle everything between the two cards.
            let mut rng = crate::rng::Rng::new(order_seed);
            let last = order.len() - 1;
            for i in (2..last).rev() {
                order.swap(i, rng.range(1, i as i32) as usize);
            }
        }
        let mut show = Xmas {
            w,
            h,
            seed,
            snow,
            scene_seconds: settings.get(cfg::SCENE_SECONDS) as f32,
            scene: (SCENES[order[0]].1)(seed, snow, wide, tall),
            order,
            at: 0,
            started: 0,
            // The first scene is simply there (there is no scene before it
            // to change from), and its carol starts with it.
            age: 0.0,
            before: Canvas::fit(wide, tall, W / 2, 0.5),
            frame: Canvas::fit(wide, tall, W / 2, 0.5),
            fresh: Canvas::new(),
            wide,
            tall,
            music: settings.get(cfg::MUSIC) != 0,
            volume: settings.get(cfg::VOLUME).clamp(0, 100) as u32,
            plays: true,
            request: None,
        };
        show.fresh = show.scene.canvas();
        show.cue();
        show.compose();
        show
    }

    /// Begin the show with the named scene: the order is turned round so
    /// that scene is first, the rest following as they did. For trying a
    /// scene out (see `START_VARIABLE`); an unknown name changes nothing.
    /// (The two cards are then no longer at the ends of the order, and so
    /// run for a scene's full length.)
    pub fn start_with(&mut self, name: &str) {
        let Some(place) = self.order.iter().position(|&i| SCENES[i].0 == name) else { return };
        self.order.rotate_left(place);
        self.at = 0;
        self.scene = (SCENES[self.order[0]].1)(self.seed, self.snow, self.wide, self.tall);
        self.fresh = self.scene.canvas();
        // The scene is simply there, and its carol starts with it.
        self.age = 0.0;
        self.started = 0;
        self.cue();
        self.compose();
    }

    /// How long the scene now showing stays up.
    fn length(&self) -> f32 {
        self.length_at(self.at)
    }

    /// How long the scene at place `at` in the order stays up.
    fn length_at(&self, at: usize) -> f32 {
        let card = at == 0 || at == self.order.len() - 1;
        let set = self.scene_seconds * if card { CARD_SHARE } else { 1.0 };
        match self.carol_at(at) {
            // As long as its carol, however many times through.
            Some((carol, times)) => synth::seconds(carol, times),
            None => set,
        }
    }

    /// The carol the scene at place `at` plays, and how many times through:
    /// as many as comes nearest the Scene length setting, and at least
    /// once. `None` with Music off, or for a scene that has no carol.
    fn carol_at(&self, at: usize) -> Option<(&'static carols::Carol, u32)> {
        if !self.music {
            return None;
        }
        let carol = carols::carol_for(SCENES[self.order[at]].0)?;
        let times = (self.scene_seconds / synth::seconds(carol, 1)).round().max(1.0) as u32;
        Some((carol, times))
    }

    /// A scene has just come on: ask for its carol to be played from the
    /// start, or for silence if it has none. Only the show that makes the
    /// sound asks, and only with Music on (with it off there is never
    /// anything to stop).
    fn cue(&mut self) {
        if !(self.music && self.plays) {
            return;
        }
        self.request = Some(match self.carol_at(self.at) {
            Some((carol, times)) if self.volume > 0 => {
                crate::Tune::Play(synth::wav(&synth::render(carol, times, self.volume)))
            }
            _ => crate::Tune::Stop,
        });
    }

    /// Build this frame's picture: the scene, the scene before where the
    /// change has not reached yet, and the title bar over both.
    fn compose(&mut self) {
        self.scene.draw(&mut self.fresh);
        if (self.fresh.w, self.fresh.h) == (self.frame.w, self.frame.h) {
            self.frame.copy_from(&self.fresh);
        } else {
            // A scene that draws a smaller picture than the screen's (the
            // old 320 x 200, say): put it in the middle, as much of it as
            // there is room for, and leave the rest black.
            self.frame.px.fill(ega::BLACK);
            let (fw, fh, tw, th) = (self.fresh.w, self.fresh.h, self.frame.w, self.frame.h);
            let (cols, rows) = (fw.min(tw), fh.min(th));
            let (fx, fy, tx, ty) = ((fw - cols) / 2, (fh - rows) / 2, (tw - cols) / 2, (th - rows) / 2);
            for y in 0..rows {
                let (from, to) = (((fy + y) * fw + fx) as usize, ((ty + y) * tw + tx) as usize);
                self.frame.px[to..to + cols as usize].copy_from_slice(&self.fresh.px[from..from + cols as usize]);
            }
        }
        if self.age < CHANGE_SECONDS && self.started > 0 {
            let p = self.age / CHANGE_SECONDS;
            let change = CHANGES[self.started as usize % CHANGES.len()];
            let (w, h) = (self.wide, self.tall);
            for y in 0..h {
                for x in 0..w {
                    if !revealed(change, p, x, y, w, h) {
                        let i = (y * w + x) as usize;
                        self.frame.px[i] = self.before.px[i];
                    }
                }
            }
        }
        ega::title_bar(&mut self.frame, GREETING);
    }
}

impl Saver for Xmas {
    fn width(&self) -> i32 {
        self.w
    }

    fn height(&self) -> i32 {
        self.h
    }

    fn step(&mut self, dt: f32) {
        // Where the tune has got to, for a scene that moves on its notes.
        // It is reckoned from how long the scene has been up, not asked of
        // the loudspeaker, so every monitor agrees, sound or no sound.
        let notes = self.carol_at(self.at).map(|(carol, times)| synth::melody_notes_by(carol, times, self.age));
        self.scene.beat(notes);
        self.scene.step(dt);
        self.age += dt;
        if self.age >= self.length() {
            // Keep the outgoing picture, then bring on the next scene.
            self.before.copy_from(&self.frame);
            self.at = (self.at + 1) % self.order.len();
            self.started += 1;
            let seed = self.seed.wrapping_add(self.started as u64 * 0x9E37_79B9);
            self.scene = (SCENES[self.order[self.at]].1)(seed, self.snow, self.wide, self.tall);
            self.fresh = self.scene.canvas();
            self.age = 0.0;
            self.cue();
        }
        self.compose();
    }

    fn render(&self, out: &mut [u32]) {
        out.fill(0);
        let (w, h) = (self.w, self.h);
        let (pw, ph) = (self.wide, self.tall);
        if w >= pw && h >= ph {
            // Room for the whole picture, each cell as it is: it fills the
            // screen's width (and, on a portrait screen, its height), with
            // any rows to spare shared above and below.
            let (ox, oy) = ((w - pw) / 2, (h - ph) / 2);
            for y in 0..ph {
                let row = ((oy + y) * w + ox) as usize;
                for x in 0..pw {
                    out[row + x as usize] = EGA[self.frame.px[(y * pw + x) as usize] as usize];
                }
            }
        } else {
            // Smaller than the picture (the preview pane in Screen Saver
            // Settings): shrink it to fit, keeping its shape.
            let scale = (w as f32 / pw as f32).min(h as f32 / ph as f32);
            let (dw, dh) = (((pw as f32 * scale) as i32).max(1), ((ph as f32 * scale) as i32).max(1));
            let (ox, oy) = ((w - dw) / 2, (h - dh) / 2);
            for y in 0..dh {
                let sy = (y * ph / dh).min(ph - 1);
                for x in 0..dw {
                    let sx = (x * pw / dw).min(pw - 1);
                    out[((oy + y) * w + ox + x) as usize] = EGA[self.frame.px[(sy * pw + sx) as usize] as usize];
                }
            }
        }
    }

    fn monitor(&mut self, index: usize, count: usize) {
        // The music goes with the first monitor's picture (the host puts
        // the main screen first). The others keep time but make no sound.
        self.plays = index == 0;
        if !self.plays {
            self.request = None;
        }
        // Start this monitor's show part of the way round, and the monitors
        // then all move on together. Monitor `index` of `count` is that
        // fraction of the whole show's running time ahead of monitor 0:
        // wherever in the show that moment falls, in the middle of a scene
        // as likely as not, is where it starts.
        //
        // Two monitors that far apart are never on the same scene so long
        // as the gap is at least as long as the longest scene. With Music
        // off (every scene the same length, the cards shorter) that holds
        // for up to five monitors. With Music on, a scene is as long as its
        // carol, and the longest carol is 80 seconds of a show of about
        // five minutes: three monitors never agree, and with four, each
        // pair of neighbours shares the cathedral window for a few seconds
        // in every round.
        if count > 1 && index > 0 {
            let n = self.order.len();
            let whole: f32 = (0..n).map(|at| self.length_at(at)).sum();
            let mut into = whole * (index % count) as f32 / count as f32;
            let mut at = self.at;
            while into >= self.length_at(at) {
                into -= self.length_at(at);
                at = (at + 1) % n;
            }
            self.at = at;
            self.age = into;
            let seed = self.seed.wrapping_add(index as u64 * 0x51_7C_C1_B7);
            self.scene = (SCENES[self.order[self.at]].1)(seed, self.snow, self.wide, self.tall);
            self.fresh = self.scene.canvas();
            self.compose();
        }
    }

    fn tune(&mut self) -> Option<crate::Tune> {
        self.request.take()
    }

    fn prefill(&mut self, seconds: f32) {
        // The preview should show a scene, not the opening card filling up:
        // run on into the show, a little at a time so the snow settles.
        let mut left = seconds.min(600.0);
        while left > 0.0 {
            self.step(0.1);
            left -= 0.1;
        }
        // Nothing asked for on the way here is wanted now; and the scene it
        // has stopped in is part of the way through, so its carol is not
        // started in the middle either.
        self.request = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(w: i32, h: i32) -> Xmas {
        Xmas::new(w, h, &Settings::defaults(&DEFS, REGISTRY_KEY), 1)
    }

    #[test]
    fn every_scene_draws_only_the_sixteen_colours() {
        for (name, make) in SCENES {
            let mut scene = make(3, 1.0, W, H);
            let mut c = Canvas::new();
            for _ in 0..40 {
                scene.step(0.25);
                scene.draw(&mut c);
                assert!(c.px.iter().all(|&p| p < 16), "{name}");
            }
        }
    }

    #[test]
    fn every_scene_fills_its_picture() {
        // A scene that left most of the picture black has not been drawn.
        for (name, make) in SCENES {
            let mut scene = make(3, 1.0, W, H);
            scene.step(5.0);
            let mut c = Canvas::new();
            scene.draw(&mut c);
            let lit = c.px.iter().filter(|&&p| p != ega::BLACK).count();
            assert!(lit > (W * H / 5) as usize, "{name}: only {lit} cells are not black");
        }
    }

    #[test]
    fn the_show_goes_through_every_scene_and_round_again() {
        let mut s = show(384, 216);
        let mut seen = vec![s.order[s.at]];
        for _ in 0..(8 * 45 * 10) {
            s.step(0.1);
            if *seen.last().unwrap() != s.order[s.at] {
                seen.push(s.order[s.at]);
            }
        }
        assert!(seen.len() > SCENES.len(), "{seen:?}");
        assert_eq!(&seen[..SCENES.len()], &(0..SCENES.len()).collect::<Vec<_>>()[..]);
        assert_eq!(seen[SCENES.len()], 0, "it starts again with the opening card");
    }

    #[test]
    fn shuffling_keeps_the_cards_at_each_end() {
        let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
        settings.set(cfg::SHUFFLE, 1);
        for seed in 0..50 {
            let s = Xmas::new(384, 216, &settings, seed);
            assert_eq!(s.order[0], 0);
            assert_eq!(*s.order.last().unwrap(), SCENES.len() - 1);
            let mut sorted = s.order.clone();
            sorted.sort();
            assert_eq!(sorted, (0..SCENES.len()).collect::<Vec<_>>());
        }
    }

    #[test]
    fn the_picture_is_centred_on_a_big_screen_and_shrunk_in_the_preview() {
        // 1080p at 5 pixels a cell: 384 x 216. The picture is 384 x 200,
        // with 8 rows to spare above and below.
        let s = show(384, 216);
        let mut out = vec![0xFFFF_FFFFu32; 384 * 216];
        s.render(&mut out);
        assert_eq!(out[3 * 384 + 100], 0, "the spare rows are black");
        assert_eq!(out[(8 + 2) * 384 + 2], 0xFFFFFF, "the title bar starts at the left edge");
        assert_eq!(out[(8 + 2) * 384 + 381], 0xFFFFFF, "and runs to the right edge");
        // The preview pane is far smaller than the picture.
        let s = show(152, 112);
        let mut out = vec![0xFFFF_FFFFu32; 152 * 112];
        s.render(&mut out);
        assert!(out.iter().any(|&p| p == 0xFFFFFF));
        assert!(out.iter().all(|&p| p != 0xFFFF_FFFF), "every cell was written");
    }

    #[test]
    fn a_change_starts_with_the_old_picture_and_ends_with_the_new() {
        for change in CHANGES {
            for w in [W, 384, 732] {
                let (mut none, mut all) = (0, 0);
                for y in 0..H {
                    for x in 0..w {
                        none += revealed(change, 0.0, x, y, w, H) as i32;
                        all += revealed(change, 1.01, x, y, w, H) as i32;
                    }
                }
                assert_eq!(none, 0);
                assert_eq!(all, w * H);
            }
        }
    }

    /// Every cell of a frame that is not black, as a fraction of the cells
    /// in the columns from `x0` up to `x1`.
    fn lit(s: &Xmas, x0: i32, x1: i32) -> f32 {
        let cells = (0..H).flat_map(|y| (x0..x1).map(move |x| (x, y)));
        let lit = cells.filter(|&(x, y)| s.frame.px[(y * s.wide + x) as usize] != ega::BLACK).count();
        lit as f32 / ((x1 - x0) * H) as f32
    }

    #[test]
    fn every_scene_fills_an_ultrawide_screen_from_edge_to_edge() {
        // 5120 x 1440 at 7 pixels a cell is 732 x 206 cells. Go once round
        // the show, looking at each scene after the change into it is over.
        let mut s = show(732, 206);
        for _ in 0..SCENES.len() {
            let name = SCENES[s.order[s.at]].0;
            for _ in 0..40 {
                s.step(0.1);
            }
            assert_eq!(s.fresh.w, 732, "{name} draws the full width");
            // The outermost 60 columns each side hold picture, not black
            // bands. (A dark scene is black in every other cell, since its
            // walls are a colour dithered with black: hence a third, where
            // a band of plain black would score nothing.)
            let (left, middle, right) = (lit(&s, 0, 60), lit(&s, 336, 396), lit(&s, 672, 732));
            assert!(left > 0.33 && right > 0.33, "{name}: left {left}, middle {middle}, right {right}");
            // And the picture reaches the very last column on both sides.
            assert!(lit(&s, 0, 1) > 0.2 && lit(&s, 731, 732) > 0.2, "{name}");
            let at = s.at;
            while s.at == at {
                s.step(0.5);
            }
        }
    }

    #[test]
    fn the_middle_of_every_scene_is_the_same_on_every_screen() {
        // What a 16:10 screen shows is the middle of what an ultrawide
        // shows. Compared with no snow, at the scene's first moment, over
        // the rows (and, for the closing card, the columns) that hold each
        // scene's subject. What is left out, and why:
        //   title, snowman  the sky, compared from the land down only: a
        //                   shooting star and the twinkling are timed by
        //                   which star is which, and a wider sky has more
        //   window          the glass, whose shimmer picks its panes from
        //                   all the panes in the picture
        //   closing         the string of lights, which runs round the edge
        //                   of the screen, wherever that is
        for (name, rows, inset) in [
            ("title", 140..H, 0),
            ("window", 140..H, 0),
            ("tree", ega::TOP..H, 0),
            ("snowman", 125..H, 0),
            ("fireplace", ega::TOP..H, 0),
            ("closing", 30..150, 20),
        ] {
            let narrow = scene_by_name(name, 5, 0.0, W, H).unwrap();
            let wide = scene_by_name(name, 5, 0.0, 732, H).unwrap();
            let (mut a, mut b) = (Canvas::wide(W), Canvas::wide(732));
            narrow.draw(&mut a);
            wide.draw(&mut b);
            for y in rows {
                for x in inset..W - inset {
                    assert_eq!(a.get(x, y), b.get(x, y), "{name} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn the_middle_of_the_street_is_the_same_on_every_screen() {
        // What a 16:10 screen shows is exactly the middle of what an
        // ultrawide shows: the subject is never moved or cut by the width.
        // (The snow, stars and smoke are placed across the whole width, so
        // the comparison is of the buildings: rows of shop fronts. The
        // last two columns are left out: there the old screen's edge cuts
        // a brick short that a wider screen shows whole.)
        let narrow = street::new(5, 0.0, W, H);
        let wide = street::new(5, 0.0, 732, H);
        let (mut a, mut b) = (Canvas::wide(W), Canvas::wide(732));
        narrow.draw(&mut a);
        wide.draw(&mut b);
        for y in 110..150 {
            for x in 0..W - 2 {
                assert_eq!(a.get(x, y), b.get(x, y), "at {x},{y}");
            }
        }
    }

    #[test]
    fn each_monitor_starts_on_a_different_scene_and_they_never_meet() {
        for count in 2..=5usize {
            let mut shows: Vec<Xmas> = (0..count)
                .map(|i| {
                    let mut s = show(384, 216);
                    s.monitor(i, count);
                    s
                })
                .collect();
            // Two full times round the show, in tenth-of-a-second steps.
            for step in 0..(2 * 7 * 45 * 10) {
                for a in 0..count {
                    for b in a + 1..count {
                        assert_ne!(shows[a].at, shows[b].at, "{count} monitors, step {step}: {a} and {b}");
                    }
                }
                for s in &mut shows {
                    s.step(0.1);
                }
            }
        }
    }

    fn musical(w: i32, h: i32, volume: u32) -> Xmas {
        let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
        settings.set(cfg::MUSIC, 1);
        settings.set(cfg::VOLUME, volume);
        Xmas::new(w, h, &settings, 1)
    }

    /// Step a show until the named scene has just come on.
    fn run_to(s: &mut Xmas, name: &str) {
        while SCENES[s.order[s.at]].0 != name {
            s.step(0.1);
        }
    }

    #[test]
    fn with_music_off_nothing_is_ever_asked_of_the_loudspeaker() {
        let mut s = show(384, 216);
        for _ in 0..(8 * 45 * 10) {
            s.step(0.1);
            assert!(s.tune().is_none());
        }
    }

    #[test]
    fn every_scene_plays_its_carol_from_the_moment_it_comes_on_and_lasts_as_long() {
        let mut s = musical(384, 216, 40);
        // Once round the show. Each scene, as it comes on (the opening card
        // included, before its first frame), asks once for its own carol:
        // a WAV file exactly as long as the scene will last.
        let mut lengths = Vec::new();
        for _ in 0..SCENES.len() {
            let name = SCENES[s.order[s.at]].0;
            let Some(crate::Tune::Play(file)) = s.tune() else { panic!("{name} did not ask for its carol") };
            assert_eq!(&file[..4], b"RIFF", "{name}");
            let seconds = (file.len() - 44) as f32 / 2.0 / synth::RATE as f32;
            assert!((seconds - s.length()).abs() < 0.01, "{name}: {seconds} s of sound for a scene of {} s", s.length());
            lengths.push(s.length());
            // Not asked for again while the scene is up.
            let at = s.at;
            loop {
                s.step(0.1);
                if s.at != at {
                    break;
                }
                assert!(s.tune().is_none(), "{name} asked twice");
            }
        }
        // Each is once through its carol at the 45 s setting, whatever the
        // carol's length: none is cut short or padded to fit.
        assert!(lengths.iter().all(|l| (25.0..90.0).contains(l)), "{lengths:?}");
        assert!((lengths[3] - synth::seconds(&carols::O_CHRISTMAS_TREE, 1)).abs() < 0.01);
    }

    #[test]
    fn every_scene_has_a_carol_and_every_carol_is_well_formed() {
        for (name, _) in SCENES {
            let carol = carols::carol_for(name).unwrap_or_else(|| panic!("{name} has no carol"));
            assert!((20_000..100_000).contains(&carol.length_ms), "{name}: {} ms", carol.length_ms);
            for (v, voice) in carol.voices.iter().enumerate() {
                assert!(voice.len() > 20, "{name}: voice {v} has only {} notes", voice.len());
                for pair in voice.windows(2) {
                    // One note at a time, in order.
                    assert!(pair[0].0 + pair[0].1 as u32 <= pair[1].0, "{name}: voice {v} overlaps at {} ms", pair[1].0);
                }
                let last = voice[voice.len() - 1];
                assert!(last.0 + last.1 as u32 <= carol.length_ms, "{name}: voice {v} runs past the end");
            }
            // The tune starts the carol, and stays in a singable range,
            // above the bass.
            let (tune, bass) = (carol.voices[0], carol.voices[2]);
            assert_eq!(tune[0].0, 0, "{name}: the tune does not start at once");
            assert!(tune.iter().all(|n| (55..=84).contains(&n.2)), "{name}: the tune wanders");
            assert!(bass.iter().all(|n| n.2 <= 64), "{name}: the bass is too high");
            // All three voices together never overflow, at full volume.
            let loudest = synth::render(carol, 1, 100).iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!((8_000..32_767).contains(&loudest), "{name}: loudest sample {loudest}");
        }
    }

    #[test]
    fn a_show_can_be_started_at_a_named_scene_and_plays_its_carol_at_once() {
        let mut s = musical(384, 216, 40);
        s.start_with("tree");
        assert_eq!(SCENES[s.order[s.at]].0, "tree");
        assert!(matches!(s.tune(), Some(crate::Tune::Play(_))), "the carol is asked for before the first frame");
        // The rest follow in their usual order, and round to the tree again.
        let mut seen = vec!["tree"];
        while seen.len() < 8 {
            s.step(0.1);
            let name = SCENES[s.order[s.at]].0;
            if *seen.last().unwrap() != name {
                seen.push(name);
            }
        }
        assert_eq!(seen, ["tree", "snowman", "fireplace", "closing", "title", "street", "window", "tree"]);
        // A name that is no scene's leaves the show as it was.
        let mut s = musical(384, 216, 40);
        s.start_with("no such scene");
        assert_eq!(SCENES[s.order[s.at]].0, "title");
    }

    #[test]
    fn a_longer_scene_length_plays_the_carol_more_times_through() {
        let mut settings = Settings::defaults(&DEFS, REGISTRY_KEY);
        settings.set(cfg::MUSIC, 1);
        settings.set(cfg::SCENE_SECONDS, 90);
        let mut s = Xmas::new(384, 216, &settings, 1);
        run_to(&mut s, "tree");
        let once = synth::seconds(&carols::O_CHRISTMAS_TREE, 1);
        assert!((s.length() - 2.0 * once).abs() < 0.01, "45 s of carol twice is nearest to 90");
        // A carol longer than that is still played once, whole.
        run_to(&mut s, "window");
        assert!((s.length() - synth::seconds(&carols::HARK_THE_HERALD, 1)).abs() < 0.01);
        // And with Music off the setting is the length, as before.
        settings.set(cfg::MUSIC, 0);
        let mut s = Xmas::new(384, 216, &settings, 1);
        run_to(&mut s, "tree");
        assert_eq!(s.length(), 90.0);
    }

    #[test]
    fn muted_the_tree_keeps_the_carols_time_but_makes_no_sound() {
        let mut s = musical(384, 216, 0);
        run_to(&mut s, "tree");
        assert!(matches!(s.tune(), Some(crate::Tune::Stop)));
        assert!((s.length() - synth::seconds(&carols::O_CHRISTMAS_TREE, 1)).abs() < 0.01);
    }

    #[test]
    fn only_the_first_monitor_makes_the_sound_and_all_keep_the_same_time() {
        let mut shows: Vec<Xmas> = (0..3)
            .map(|i| {
                let mut s = musical(384, 216, 40);
                s.monitor(i, 3);
                s
            })
            .collect();
        let mut asked = [0; 3];
        for _ in 0..(2 * 8 * 45 * 10) {
            for (s, n) in shows.iter_mut().zip(&mut asked) {
                s.step(0.1);
                *n += s.tune().is_some() as i32;
            }
            // Still never two on the same scene, though the tree's scene is
            // now as long as its carol and not the 45 seconds set.
            assert!(shows[0].at != shows[1].at && shows[1].at != shows[2].at && shows[0].at != shows[2].at);
        }
        assert!(asked[0] > 7, "the first monitor asked {} times", asked[0]);
        assert_eq!(asked[1..], [0, 0]);
    }

    #[test]
    fn the_picture_is_sized_to_the_shape_of_the_screen() {
        assert_eq!(picture_size(384, 216), (384, H), "16:9: as wide as the screen");
        assert_eq!(picture_size(732, 206), (732, H), "32:9");
        assert_eq!(picture_size(216, 384), (216, 384), "a monitor on its side: the whole screen");
        assert_eq!(picture_size(456, 336), (456, H), "the preview pane, three times over");
        assert_eq!(picture_size(152, 112), (W, H), "too small for anything: the old picture, shrunk");
        assert_eq!(picture_size(120, 400), (W, H), "too narrow even for a portrait one");
    }

    /// Every cell of a frame that is not black, as a fraction of the cells
    /// in the rows from `y0` up to `y1`.
    fn lit_rows(s: &Xmas, y0: i32, y1: i32) -> f32 {
        let cells = (y0..y1).flat_map(|y| (0..s.wide).map(move |x| (x, y)));
        let lit = cells.filter(|&(x, y)| s.frame.px[(y * s.wide + x) as usize] != ega::BLACK).count();
        lit as f32 / ((y1 - y0) * s.wide) as f32
    }

    #[test]
    fn every_scene_fills_a_portrait_screen_from_top_to_bottom() {
        // 1080 x 1920 at 5 pixels a cell is 216 x 384 cells. Go once round
        // the show, looking at each scene after the change into it is over.
        let mut s = show(216, 384);
        assert_eq!((s.wide, s.tall), (216, 384));
        for _ in 0..SCENES.len() {
            let name = SCENES[s.order[s.at]].0;
            for _ in 0..40 {
                s.step(0.1);
            }
            assert_eq!((s.fresh.w, s.fresh.h), (216, 384), "{name} draws the whole screen");
            // The 40 rows under the title bar and the bottom 40 hold
            // picture, not black bands. At the top of the two outdoor
            // scenes that picture is the night sky at its darkest, which is
            // black but for its stars and a sprinkling of blue: so the test
            // there is that it is not EMPTY, and that every one of those
            // rows has something in it.
            let (top, middle, bottom) = (lit_rows(&s, 12, 52), lit_rows(&s, 172, 212), lit_rows(&s, 344, 384));
            assert!(top > 0.02 && bottom > 0.33, "{name}: top {top}, middle {middle}, bottom {bottom}");
            let empty = (12..52).filter(|&y| lit_rows(&s, y, y + 1) == 0.0).count();
            assert!(empty <= 20, "{name}: {empty} of the top 40 rows have nothing in them");
            let at = s.at;
            while s.at == at {
                s.step(0.5);
            }
        }
        // And what reaches the screen is that picture cell for cell, with
        // the title bar across its very top.
        let mut out = vec![0u32; 216 * 384];
        s.render(&mut out);
        assert_eq!(out[2 * 216 + 3], 0xFFFFFF);
        assert_eq!(out[2 * 216 + 212], 0xFFFFFF);
    }

    #[test]
    fn the_subject_of_every_scene_is_the_same_on_a_portrait_screen() {
        // Whatever part of the old picture a portrait screen shows, it
        // shows as it was: the same cells in the same places. (Rows and
        // scenes are left out for the reasons given in the test of the
        // wide screen above; the two cards are composed afresh for a
        // portrait screen, the words being too wide otherwise.)
        // (The tree is compared down to the skirting board only: on a tall
        // screen the train and the blocks are moved off the floor there.)
        for (name, rows) in [("street", 110..150), ("window", 140..H), ("tree", 40..140), ("snowman", 125..H), ("fireplace", 100..H)] {
            let old = scene_by_name(name, 5, 0.0, W, H).unwrap();
            let tall = scene_by_name(name, 5, 0.0, 216, 384).unwrap();
            let (mut a, mut b) = (old.canvas(), tall.canvas());
            assert_eq!((b.w, b.h), (216, 384), "{name}");
            old.draw(&mut a);
            tall.draw(&mut b);
            let mut same = 0;
            for y in rows.clone() {
                for x in b.left()..=b.right() {
                    same += (a.get(x, y) == b.get(x, y)) as i32;
                }
            }
            let all = rows.len() as i32 * 216;
            // Nearly all: a scene may leave out or move a thing that the
            // narrower screen would have cut in half.
            assert!(same * 100 >= all * 90, "{name}: only {same} of {all} cells agree");
        }
    }

}
