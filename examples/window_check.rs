//! Check that Gotham Skyline can put frames on a WINDOW with the graphics
//! card, without anything appearing on screen.
//!
//! `gpu_check` proves the picture is right, by drawing into a hidden
//! picture. That leaves one part untried: the chain of screen pictures
//! Windows gives a window (the "swap chain"), which is what the real
//! screensaver draws into. This makes a window, never shows it, and asks
//! the saver to present frames to it exactly as the host does. Windows
//! accepts frames for a hidden window; they are simply never displayed.
//!
//! Usage:
//!   cargo run --release --example window_check -- [width] [height] [pixel] [frames]

use retrosaver::savers::gotham;
use retrosaver::settings::Settings;
use retrosaver::wide;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |index: usize, default: i32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h, pixel, frames) = (number(0, 1280), number(1, 720), number(2, 1), number(3, 60));

    // A plain window of the built-in "STATIC" kind, with no WS_VISIBLE:
    // it exists, it has a size, and it is never drawn on the screen.
    let class = wide("STATIC");
    let title = wide("RetroSaver window check");
    let window = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            w,
            h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    };
    if window.is_null() {
        println!("could not make a window");
        std::process::exit(1);
    }

    let spec = &gotham::SPEC;
    let settings = Settings::defaults(spec.defs, spec.registry_key);
    let mut saver = (spec.create)(w / pixel, h / pixel, &settings, 1);
    saver.prefill(0.0);
    let started = std::time::Instant::now();
    let mut presented = 0;
    for _ in 0..frames {
        saver.step(1.0 / 30.0);
        if saver.present(window as isize, pixel) {
            presented += 1;
        }
    }
    let each = started.elapsed().as_secs_f64() * 1e3 / frames.max(1) as f64;
    println!("{presented} of {frames} frames presented to a hidden {w}x{h} window, {each:.2} ms each");
    if presented != frames {
        println!("the reason is in C:\\ProgramData\\RetroSaver\\gotham-gpu.log");
    }
    drop(saver);
    unsafe { DestroyWindow(window) };
    std::process::exit(if presented == frames { 0 } else { 1 });
}
