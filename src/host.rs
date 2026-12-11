//! The Windows side of the screensaver: windows, timing, drawing and exit.
//!
//! This file knows how to be a screensaver but nothing about what is drawn.
//! It owns one `Saver` per window, asks it to advance and to render into a pixel
//! buffer, and puts that buffer on screen.
//!
//! DRAWING
//! -------
//! The scene is a small buffer of 32-bit pixels ("cells"). Each frame it is
//! blown up onto the window with GDI's StretchDIBits using nearest-neighbour
//! scaling, so every cell becomes a crisp square block of screen pixels.
//! There is no GPU code: nothing to initialise, nothing driver-dependent,
//! and the first frame is on screen within milliseconds of launch.

use std::ffi::c_void;
use std::cell::{Cell, RefCell};
use std::time::Instant;

use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, EnumDisplayMonitors, GetStockObject, InvalidateRect, SetStretchBltMode, ValidateRect,
    StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLACK_BRUSH, COLORONCOLOR, DIB_RGB_COLORS,
    HDC, HMONITOR, PAINTSTRUCT, SRCCOPY,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::rng::Rng;
use crate::settings::Settings;
use crate::{sound, wide, Saver, Spec};

const CLASS_NAME: &str = "RetroSaverWindow";
const TIMER_ID: usize = 1;
// The WM_SYSCOMMAND code for "start the screensaver" (winuser.h).
const SC_SCREENSAVE: u32 = 0xF140;
/// 25 frames a second: smooth enough for a shooting star, and far more than
/// the slowly accumulating lights need.
const FRAME_MS: u32 = 40;
/// Longest time step handed to the simulation. If the machine stalls for a
/// few seconds the scene should carry on, not lurch forward.
const MAX_DT: f32 = 0.1;

/// Ignore input for this long after starting. Launching a screensaver
/// itself generates a stray mouse-move message or two, and without a grace
/// period the screensaver would dismiss itself instantly.
const SETTLE_SECONDS: f32 = 0.5;
/// Mouse movement, in pixels, that counts as "the user is back". A small
/// tolerance stops a vibrating desk or optical-mouse jitter from waking it.
const MOUSE_TOLERANCE: i32 = 5;

/// Helper for a saver's `pixel_size`: the whole number of screen pixels per
/// cell that makes the screen's shorter side come out nearest to
/// `target_cells` cells. Savers use it for their "Auto" pixel size, so the
/// picture looks the same size on a 1080p monitor and a 4K one.
pub fn auto_pixel(short_side: i32, target_cells: f32) -> i32 {
    ((short_side as f32 / target_cells).round() as i32).max(1)
}
/// The preview pane is tiny (about 150 pixels wide). Simulating a picture
/// this many times larger and shrinking it makes the preview a miniature of
/// the real thing, rather than two enormous buildings.
const PREVIEW_SHRINK: i32 = 3;
/// Seconds of simulation to run up front where a formed city is wanted.
const PREFILL_SECONDS: f32 = 480.0;

thread_local! {
    /// The saver's loaded sound effect, if it has one and it is switched on.
    /// It belongs to the program rather than to any one window (with several
    /// monitors, every window's scene triggers the same effect), and window
    /// procedures are plain callbacks with nowhere to be handed it - hence a
    /// thread-local. Empty in the preview pane, which is always silent.
    static EFFECT: RefCell<Option<sound::Effect>> = const { RefCell::new(None) };

    /// The saver's looping background track while it is playing. Kept here
    /// for the same reason, and so that every window can ask how far through
    /// the recording playback has got.
    static TRACK: RefCell<Option<sound::Player>> = const { RefCell::new(None) };

    /// The last playback position read from Windows, and when it was read.
    /// With several monitors each window asks every frame; one real query
    /// per frame is enough for all of them.
    static TRACK_TIME: Cell<Option<(Instant, f32)>> = const { Cell::new(None) };
}

/// How far through the background track playback is, in seconds - or `None`
/// if no track is playing. Savers use this to keep the picture in step with
/// the sound.
fn track_time() -> Option<f32> {
    // Reuse a recent reading rather than asking Windows again, adding on the
    // time that has passed since it was taken.
    if let Some((read_at, position)) = TRACK_TIME.get() {
        let age = read_at.elapsed().as_secs_f32();
        if age < FRAME_MS as f32 / 1000.0 {
            return Some(position + age);
        }
    }
    let position = TRACK.with(|track| track.borrow().as_ref().and_then(|t| t.position()));
    TRACK_TIME.set(position.map(|p| (Instant::now(), p)));
    position
}

/// Start whatever sound the saver has, parking the looping track in `TRACK`
/// and the effect in `EFFECT`. The string describes what happened, for the
/// development window's title.
fn start_sound(spec: &'static Spec) -> String {
    let settings = Settings::load(spec.defs, spec.registry_key);
    let describe = |what: &str, outcome: Result<bool, String>| match outcome {
        Ok(true) => format!("{what} on"),
        Ok(false) => format!("{what} off"),
        Err(reason) => format!("{what} failed: {reason}"),
    };

    let track = sound::start(spec.sound.as_ref(), &settings);
    let track_status = describe("sound", track.as_ref().map(|t| t.is_some()).map_err(|e| e.clone()));

    let effect = sound::load_effect(spec.effect.as_ref(), &settings);
    let effect_status = describe("effects", effect.as_ref().map(|e| e.is_some()).map_err(|e| e.clone()));
    EFFECT.with(|slot| *slot.borrow_mut() = effect.ok().flatten());

    TRACK.with(|slot| *slot.borrow_mut() = track.ok().flatten());

    format!("{track_status}, {effect_status}")
}

/// Stop the track and release the effect. Called when the message loop ends.
fn stop_sound() {
    sound::stop_tune();
    EFFECT.with(|slot| *slot.borrow_mut() = None);
    TRACK.with(|slot| *slot.borrow_mut() = None);
    TRACK_TIME.set(None);
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Full screen; any input ends it.
    Screensaver,
    /// Child of the Screen Saver Settings preview pane.
    Preview,
    /// Development window.
    Windowed { prefill: bool },
}

/// Everything one window needs. A pointer to this is stored in the window
/// itself (GWLP_USERDATA) so the window procedure can find it again.
struct Win {
    spec: &'static Spec,
    kind: Kind,
    settings: Settings,
    scene: Option<Box<dyn Saver>>,
    /// The picture that is put on screen, `frame_w` x `frame_h` pixels.
    frame: Vec<u32>,
    frame_w: i32,
    frame_h: i32,
    /// Scene-sized scratch buffer, used only when shrinking (Preview).
    full: Vec<u32>,
    /// How many scene cells make one `frame` pixel, each way. 1 = no shrink.
    shrink: i32,
    /// Screen pixels per `frame` pixel when drawing.
    pixel: i32,
    last_tick: Instant,
    born: Instant,
    /// Where the mouse was when first seen, to measure movement against.
    mouse_origin: Option<(i32, i32)>,
    /// The saver put the last frame on the window itself, with the
    /// graphics card (see `Saver::present`), so there is nothing in
    /// `frame` for WM_PAINT to draw.
    on_card: bool,
    /// Which monitor this window covers, and of how many: (0, 1) for the
    /// preview pane and the development window. See `Saver::monitor`.
    monitor: (usize, usize),
}

impl Win {
    /// (Re)create the scene to fit `hwnd`'s client area of `cw` x `ch`
    /// pixels.
    fn fit(&mut self, hwnd: HWND, cw: i32, ch: i32) {
        let seed_salt = hwnd as u64;
        if cw <= 0 || ch <= 0 {
            return;
        }
        let (cells_w, cells_h) = if self.kind == Kind::Preview {
            self.pixel = 1;
            self.shrink = PREVIEW_SHRINK;
            (cw * PREVIEW_SHRINK, ch * PREVIEW_SHRINK)
        } else {
            self.shrink = 1;
            self.pixel = (self.spec.pixel_size)(&self.settings, cw.min(ch)).max(1);
            // Round up, so a leftover strip narrower than one cell is still
            // covered; the overhang is simply clipped by the window edge.
            ((cw + self.pixel - 1) / self.pixel, (ch + self.pixel - 1) / self.pixel)
        };

        let mut scene =
            (self.spec.create)(cells_w, cells_h, &self.settings, Rng::seed_from_clock(seed_salt));
        if self.kind != Kind::Preview {
            // The window is DPI-aware per monitor (see build.rs), so this
            // is the scaling of the monitor it is actually on. 96 dots an
            // inch is Windows' definition of 100%.
            let dpi = unsafe { GetDpiForWindow(hwnd) };
            if dpi > 0 {
                scene.screen_scale(dpi as f32 / 96.0);
            }
        }
        if self.kind == Kind::Screensaver {
            scene.monitor(self.monitor.0, self.monitor.1);
        }
        if matches!(self.kind, Kind::Preview | Kind::Windowed { prefill: true }) {
            scene.prefill(PREFILL_SECONDS);
        }
        self.frame_w = scene.width() / self.shrink;
        self.frame_h = scene.height() / self.shrink;
        self.frame = vec![0; (self.frame_w * self.frame_h) as usize];
        self.full = if self.shrink > 1 {
            vec![0; (scene.width() * scene.height()) as usize]
        } else {
            Vec::new()
        };
        self.scene = Some(scene);
        self.draw();
        self.last_tick = Instant::now();
    }

    /// Render the scene into `frame`, shrinking it first if this is a
    /// preview.
    fn draw(&mut self) {
        let Some(scene) = &self.scene else { return };
        if self.shrink == 1 {
            scene.render(&mut self.frame);
            return;
        }

        // Shrink by taking the BRIGHTEST cell in each block, per colour
        // channel, rather than the average. The picture is single bright
        // cells on black; averaging a 3x3 block containing one light would
        // dim it to a ninth and the preview would be nearly black.
        scene.render(&mut self.full);
        let n = self.shrink;
        let scene_w = scene.width();
        for fy in 0..self.frame_h {
            for fx in 0..self.frame_w {
                let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
                for sy in 0..n {
                    let row = ((fy * n + sy) * scene_w + fx * n) as usize;
                    for &p in &self.full[row..row + n as usize] {
                        r = r.max(p & 0x00FF_0000);
                        g = g.max(p & 0x0000_FF00);
                        b = b.max(p & 0x0000_00FF);
                    }
                }
                self.frame[(fy * self.frame_w + fx) as usize] = r | g | b;
            }
        }
    }

    fn settled(&self) -> bool {
        self.born.elapsed().as_secs_f32() > SETTLE_SECONDS
    }
}

/// Fetch the `Win` belonging to a window, if it has one yet.
unsafe fn state<'a>(hwnd: HWND) -> Option<&'a mut Win> {
    (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win).as_mut()
}

/// The window procedure: Windows calls this for every event on a window.
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // WM_NCCREATE is the first message a window receives. The Box<Win>
    // pointer passed to CreateWindowExW arrives here; stash it on the window.
    if msg == WM_NCCREATE {
        let create = lparam as *const CREATESTRUCTW;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*create).lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let Some(win) = state(hwnd) else {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    };

    match msg {
        WM_SIZE => {
            // The low and high 16 bits of lparam are the new client size.
            let cw = (lparam & 0xFFFF) as i32;
            let ch = ((lparam >> 16) & 0xFFFF) as i32;
            win.fit(hwnd, cw, ch);
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }

        WM_TIMER => {
            let now = Instant::now();
            let dt = now.duration_since(win.last_tick).as_secs_f32().min(MAX_DT);
            win.last_tick = now;
            if let Some(scene) = &mut win.scene {
                // Tell the saver where the soundtrack has got to, so it can
                // keep the picture in step with it.
                scene.track_time(track_time());
                scene.step(dt);
                // Play the saver's sound effect for anything that happened
                // in that step. At most one per frame per window: several at
                // the same instant would only sound like one louder one.
                if scene.sound_effects() > 0 {
                    EFFECT.with(|effect| {
                        if let Some(effect) = effect.borrow_mut().as_mut() {
                            effect.play();
                        }
                    });
                }
                // And any music the saver makes itself. (Never in the
                // preview pane, which is always silent.)
                if win.kind != Kind::Preview {
                    if let Some(request) = scene.tune() {
                        sound::tune(request);
                    }
                }
                // First offer the saver the window itself: one that draws
                // with the graphics card puts its frame straight on it.
                // (Not the preview pane: that picture is shrunk here, on
                // the processor, and is tiny anyway.) Any saver that says
                // no gets the ordinary route: render to pixels, repaint.
                win.on_card = win.shrink == 1 && scene.present(hwnd as isize, win.pixel);
                if win.on_card {
                    // Nothing left for WM_PAINT to do.
                    ValidateRect(hwnd, std::ptr::null());
                } else {
                    win.draw();
                    // Ask for a repaint; `0` = do not erase the background
                    // first, which would flash black between frames.
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if win.scene.is_some() && !win.on_card {
                let (w, h) = (win.frame_w, win.frame_h);

                let mut info: BITMAPINFO = std::mem::zeroed();
                info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = w;
                // Negative height = rows run top to bottom, matching the
                // scene. (Positive would be the bottom-up BMP convention.)
                info.bmiHeader.biHeight = -h;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                info.bmiHeader.biCompression = BI_RGB as u32;

                // COLORONCOLOR is nearest-neighbour scaling, which keeps
                // every cell a hard-edged block when enlarged.
                SetStretchBltMode(hdc, COLORONCOLOR);
                StretchDIBits(
                    hdc, 0, 0, w * win.pixel, h * win.pixel, 0, 0, w, h,
                    win.frame.as_ptr() as *const c_void,
                    &info, DIB_RGB_COLORS, SRCCOPY,
                );
            }
            EndPaint(hwnd, &ps);
            0
        }

        // We paint every pixel ourselves; claiming the background is already
        // erased avoids a wasted fill and the flicker it causes.
        WM_ERASEBKGND => 1,

        // ----- exit on input (real screensaver only) -----------------------

        WM_KEYDOWN | WM_SYSKEYDOWN | WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN
            if win.kind == Kind::Screensaver =>
        {
            if win.settled() {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
            0
        }

        WM_MOUSEMOVE if win.kind == Kind::Screensaver => {
            // lparam packs x and y as SIGNED 16-bit values: on a monitor to
            // the left of the primary, coordinates can be negative.
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            match win.mouse_origin {
                None => win.mouse_origin = Some((x, y)),
                Some((ox, oy)) => {
                    let moved = (x - ox).abs() > MOUSE_TOLERANCE || (y - oy).abs() > MOUSE_TOLERANCE;
                    if moved && win.settled() {
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    }
                }
            }
            0
        }

        // Another program came to the front (Alt+Tab, a pop-up, the lock
        // screen). A screensaver left covering it would be a trap.
        WM_ACTIVATEAPP if win.kind == Kind::Screensaver => {
            if wparam == 0 && win.settled() {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
            0
        }

        // Keep the pointer hidden while it is over the screensaver.
        WM_SETCURSOR if win.kind == Kind::Screensaver => {
            SetCursor(std::ptr::null_mut());
            1
        }

        // Windows posts this when the idle timeout fires. We are already
        // running; swallowing it stops a second copy being launched on top.
        WM_SYSCOMMAND if win.kind == Kind::Screensaver && (wparam & 0xFFF0) == SC_SCREENSAVE as usize => 0,

        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            // Ending the message loop ends the program. With several
            // monitors, closing any one window therefore closes them all.
            PostQuitMessage(0);
            0
        }

        WM_NCDESTROY => {
            // Last message a window ever gets: take the Box back so it is
            // freed, and clear the pointer so nothing can use it afterwards.
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(win as *mut Win));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn register_class() {
    let class_name = wide(CLASS_NAME);
    let class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: GetModuleHandleW(std::ptr::null()),
        hIcon: std::ptr::null_mut(),
        hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
        hbrBackground: GetStockObject(BLACK_BRUSH),
        lpszMenuName: std::ptr::null(),
        lpszClassName: class_name.as_ptr(),
    };
    RegisterClassW(&class);
}

/// Create one window and start its frame timer.
unsafe fn create_window(
    spec: &'static Spec,
    kind: Kind,
    ex_style: u32,
    style: u32,
    rect: (i32, i32, i32, i32),
    parent: HWND,
    monitor: (usize, usize),
) -> HWND {
    let win = Box::new(Win {
        spec,
        kind,
        settings: Settings::load(spec.defs, spec.registry_key),
        scene: None,
        frame: Vec::new(),
        frame_w: 0,
        frame_h: 0,
        full: Vec::new(),
        shrink: 1,
        pixel: 1,
        last_tick: Instant::now(),
        born: Instant::now(),
        mouse_origin: None,
        on_card: false,
        monitor,
    });
    let class_name = wide(CLASS_NAME);
    let title = wide(spec.title);
    let (x, y, w, h) = rect;
    let hwnd = CreateWindowExW(
        ex_style,
        class_name.as_ptr(),
        title.as_ptr(),
        style,
        x, y, w, h,
        parent,
        std::ptr::null_mut(),
        GetModuleHandleW(std::ptr::null()),
        // Ownership passes to the window; WM_NCDESTROY frees it.
        Box::into_raw(win) as *const c_void,
    );
    if !hwnd.is_null() {
        SetTimer(hwnd, TIMER_ID, FRAME_MS, None);
    }
    hwnd
}

/// Pump messages until PostQuitMessage is called.
unsafe fn message_loop() {
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

/// Called by Windows once per monitor; collects each monitor's rectangle.
unsafe extern "system" fn collect_monitor(_: HMONITOR, _: HDC, rect: *mut RECT, list: LPARAM) -> BOOL {
    (*(list as *mut Vec<RECT>)).push(*rect);
    1 // keep enumerating
}

/// `/s` - cover every monitor until the user does something.
pub fn run_screensaver(spec: &'static Spec) {
    unsafe {
        register_class();

        // One window per monitor, each with its own city, rather than one
        // window stretched across them all. Monitors differ in size and
        // orientation, and a single picture spanning a landscape and a
        // portrait screen would put the ground off the bottom of one.
        let mut monitors: Vec<RECT> = Vec::new();
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect_monitor),
            &mut monitors as *mut Vec<RECT> as LPARAM,
        );

        // The primary monitor first (it is the one whose top left corner is
        // the desktop's 0, 0), the rest as Windows listed them. A saver
        // that treats monitor 0 specially (playing its music to go with
        // that monitor's picture, say) then does so on the main screen.
        monitors.sort_by_key(|m| !(m.left == 0 && m.top == 0));
        for (index, m) in monitors.iter().enumerate() {
            create_window(
                spec,
                Kind::Screensaver,
                WS_EX_TOPMOST,
                WS_POPUP | WS_VISIBLE,
                (m.left, m.top, m.right - m.left, m.bottom - m.top),
                std::ptr::null_mut(),
                (index, monitors.len()),
            );
        }
        if monitors.is_empty() {
            return;
        }

        // One soundtrack for the whole program, not one per monitor. If it
        // cannot start (file missing, no audio device) carry on silently:
        // there is nowhere to show an error, and the picture still works.
        start_sound(spec);
        message_loop();
        stop_sound();
    }
}

/// `/p <hwnd>` - draw inside the Screen Saver Settings preview pane.
pub fn run_preview(spec: &'static Spec, parent: isize) {
    unsafe {
        let parent = parent as HWND;
        if IsWindow(parent) == 0 {
            return;
        }
        register_class();
        let mut rect: RECT = std::mem::zeroed();
        GetClientRect(parent, &mut rect);
        // As a child window we are destroyed automatically when the dialog
        // closes or the user picks a different screensaver, and WM_DESTROY
        // then ends this process.
        let hwnd = create_window(
            spec,
            Kind::Preview,
            0,
            WS_CHILD | WS_VISIBLE,
            (0, 0, rect.right, rect.bottom),
            parent,
            (0, 1),
        );
        if hwnd.is_null() {
            return;
        }
        message_loop();
    }
}

/// `/w` - an ordinary window, for development.
pub fn run_windowed(spec: &'static Spec, prefill: bool) {
    unsafe {
        register_class();
        let hwnd = create_window(
            spec,
            Kind::Windowed { prefill },
            0,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            (CW_USEDEFAULT, CW_USEDEFAULT, 1280, 760),
            std::ptr::null_mut(),
            (0, 1),
        );
        if hwnd.is_null() {
            return;
        }

        // In the development window, report what the sound did in the title
        // bar, since a screensaver has no other place to say why it is
        // silent. (The preview pane is deliberately always silent.)
        let status = start_sound(spec);
        let title = wide(&format!("{} - {}", spec.title, status));
        SetWindowTextW(hwnd, title.as_ptr());

        message_loop();
        stop_sound();
    }
}
