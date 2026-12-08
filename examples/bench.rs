//! Time how long one frame of a saver takes to simulate and draw, without
//! opening a window.
//!
//! The savers draw on the processor, not the graphics card, so the cost of
//! a frame grows with the number of cells. This answers "can it afford
//! smaller cells?": a frame has to fit comfortably inside 33 milliseconds
//! to run at 30 frames a second, and with several monitors each one runs
//! its own scene.
//!
//! Usage:
//!   cargo run --release --example bench -- <width> <height> [frames]

use std::time::Instant;

use retrosaver::savers::gotham;
use retrosaver::settings::Settings;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |index: usize, default: i32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h, frames) = (number(0, 1920), number(1, 1080), number(2, 60));

    let spec = &gotham::SPEC;
    let settings = Settings::defaults(spec.defs, spec.registry_key);

    let started = Instant::now();
    let mut city = (spec.create)(w, h, &settings, 1);
    let created = started.elapsed();

    let started = Instant::now();
    city.prefill(0.0);
    let built = started.elapsed();

    let mut frame = vec![0u32; (w * h) as usize];
    let (mut stepping, mut drawing) = (0.0, 0.0);
    for _ in 0..frames {
        let started = Instant::now();
        city.step(1.0 / 30.0);
        stepping += started.elapsed().as_secs_f64();
        let started = Instant::now();
        city.render(&mut frame);
        drawing += started.elapsed().as_secs_f64();
    }
    println!("{w}x{h}: create {:.0} ms, build whole city {:.0} ms", created.as_secs_f64() * 1e3, built.as_secs_f64() * 1e3);
    println!(
        "per frame on the processor: step {:.2} ms, draw {:.2} ms",
        stepping * 1e3 / frames as f64,
        drawing * 1e3 / frames as f64
    );
    // The same, with the graphics card doing the sky, water and smoke.
    // (Step and draw together; this includes reading one picture back.)
    match gotham::card_frame_ms(w, h, 1, frames as u32) {
        Ok(ms) => println!("per frame on the graphics card: {ms:.2} ms"),
        Err(why) => println!("the graphics card could not draw it: {why}"),
    }
}
