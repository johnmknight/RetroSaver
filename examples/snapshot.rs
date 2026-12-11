//! Render a screensaver to image files without opening a window.
//!
//! The savers only fill a buffer of pixels, so they can be run and looked at
//! with no screen involved at all. This is the way to check what one draws
//! without blacking out the monitors - and the only practical way to catch a
//! brief event such as a lightning flash, since it can simply pick the
//! brightest frame out of a long run.
//!
//! Usage:
//!   cargo run --release --example snapshot -- <saver> <width> <height> <seconds> <out-prefix> [index=value ...]
//!
//!   saver        skyline | orions | storm | gotham | lunar | xmas
//!   width,height picture size in cells
//!   seconds      how long to simulate
//!   out-prefix   writes <prefix>-last.bmp (the final frame),
//!                <prefix>-brightest.bmp (the most light overall) and
//!                <prefix>-whitest.bmp (the most near-white cells, which
//!                is what picks out a lightning bolt)
//!   index=value  optional setting overrides, by position in the saver's
//!                options table, e.g. 2=300 for the third setting
//!
//! Output is BMP because that needs no image library: a 54-byte header and
//! the pixels as they already are. Convert with any image tool.

use std::io::Write;

use retrosaver::savers::{gotham, lunar, orions, skyline, storm, xmas};
use retrosaver::settings::Settings;

/// Write 0x00RRGGBB pixels as a 32-bit BMP.
fn write_bmp(path: &str, w: i32, h: i32, pixels: &[u32]) -> std::io::Result<()> {
    let data_size = (w * h * 4) as u32;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    // File header: "BM", total size, two reserved words, offset to pixels.
    file.write_all(b"BM")?;
    file.write_all(&(54 + data_size).to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&54u32.to_le_bytes())?;
    // Info header. A negative height means rows run top to bottom, which is
    // how the savers store them.
    file.write_all(&40u32.to_le_bytes())?;
    file.write_all(&w.to_le_bytes())?;
    file.write_all(&(-h).to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?; // planes
    file.write_all(&32u16.to_le_bytes())?; // bits per pixel
    file.write_all(&0u32.to_le_bytes())?; // no compression
    file.write_all(&data_size.to_le_bytes())?;
    file.write_all(&[0u8; 16])?; // resolution and palette fields, unused
    for pixel in pixels {
        file.write_all(&pixel.to_le_bytes())?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 5 {
        eprintln!("usage: snapshot <saver> <width> <height> <seconds> <out-prefix> [index=value ...]");
        std::process::exit(2);
    }
    let spec = match args[0].as_str() {
        "skyline" => &skyline::SPEC,
        "orions" => &orions::SPEC,
        "storm" => &storm::SPEC,
        "gotham" => &gotham::SPEC,
        "lunar" => &lunar::SPEC,
        "xmas" => &xmas::SPEC,
        other => {
            eprintln!("unknown saver '{other}'");
            std::process::exit(2);
        }
    };
    let width: i32 = args[1].parse().expect("width");
    let height: i32 = args[2].parse().expect("height");
    let seconds: f32 = args[3].parse().expect("seconds");
    let prefix = &args[4];

    let mut settings = Settings::defaults(spec.defs, spec.registry_key);
    for pair in &args[5..] {
        let (index, value) = pair.split_once('=').expect("override must be index=value");
        settings.set(index.parse().expect("index"), value.parse().expect("value"));
    }

    // A fixed seed, so the same command always produces the same pictures.
    let mut saver = (spec.create)(width, height, &settings, 20_261_127);
    let mut frame = vec![0u32; (saver.width() * saver.height()) as usize];
    let mut brightest = frame.clone();
    let mut brightest_sum = 0u64;
    let mut brightest_at = 0.0;
    let mut whitest = frame.clone();
    let mut whitest_count = 0usize;

    let dt = 0.04; // the host's frame time
    let mut t = 0.0;
    while t < seconds {
        saver.step(dt);
        saver.render(&mut frame);
        t += dt;
        let sum: u64 = frame
            .iter()
            .map(|p| ((p >> 16 & 0xFF) + (p >> 8 & 0xFF) + (p & 0xFF)) as u64)
            .sum();
        if sum > brightest_sum {
            brightest_sum = sum;
            brightest_at = t;
            brightest.copy_from_slice(&frame);
        }
        let white = frame.iter().filter(|&&p| p & 0x00F0_F0F0 == 0x00F0_F0F0).count();
        if white > whitest_count {
            whitest_count = white;
            whitest.copy_from_slice(&frame);
        }
    }

    let (w, h) = (saver.width(), saver.height());
    write_bmp(&format!("{prefix}-last.bmp"), w, h, &frame).expect("write last frame");
    write_bmp(&format!("{prefix}-brightest.bmp"), w, h, &brightest).expect("write brightest frame");
    write_bmp(&format!("{prefix}-whitest.bmp"), w, h, &whitest).expect("write whitest frame");
    println!("{w}x{h}, {seconds}s simulated; brightest frame at {brightest_at:.2}s");
}
