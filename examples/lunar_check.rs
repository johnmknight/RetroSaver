//! Check Lunar Orbit without opening a window: draw the same instant on the
//! processor and on the graphics card, compare them, and time a frame.
//!
//! The two are not expected to match to the last bit. The processor works
//! out each contour's width from the exact slope of the surface; the
//! graphics card estimates it by comparing neighbouring pixels (`fwidth`),
//! which is what the reference did. They are expected to be the same
//! PICTURE: the report is how many pixels differ by more than a few steps
//! of brightness, and by how much at worst.
//!
//! Usage:
//!   cargo run --release --example lunar_check -- <out-prefix> [width] [height] [direction] [zoom-tenths] [pixels-per-point] [seconds]
//!
//! `seconds` is how far into the timed crossfade (hold contours 40 s, fade
//! 10 s, hold photo 40 s, fade back 10 s at the defaults): 0 is contours
//! alone, 45 half way through the fade, 50 to 90 the photo alone. The
//! lander flies from 0 s to 50 s.
//!
//! Writes <out-prefix>-processor.bmp, <out-prefix>-card.bmp and
//! <out-prefix>-difference.bmp (the difference made 16 times brighter),
//! then times 120 frames on the graphics card and one on the processor.
//! Defaults: 5120 x 1440, ground moving down, zoom 1.9, 1.25 pixels a point
//! (John's main screen), 0 seconds.

use std::io::Write;

use retrosaver::savers::lunar::{self, cfg};
use retrosaver::settings::Settings;

/// Write 0x00RRGGBB pixels as a 32-bit BMP (see examples/snapshot.rs).
fn write_bmp(path: &str, w: i32, h: i32, pixels: &[u32]) -> std::io::Result<()> {
    let data_size = (w * h * 4) as u32;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    file.write_all(b"BM")?;
    file.write_all(&(54 + data_size).to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&54u32.to_le_bytes())?;
    file.write_all(&40u32.to_le_bytes())?;
    file.write_all(&w.to_le_bytes())?;
    file.write_all(&(-h).to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&32u16.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&data_size.to_le_bytes())?;
    file.write_all(&[0u8; 16])?;
    for pixel in pixels {
        file.write_all(&pixel.to_le_bytes())?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(prefix) = args.first() else {
        eprintln!("usage: lunar_check <out-prefix> [width] [height] [direction 0-3] [zoom-tenths] [pixels-per-point] [seconds]");
        std::process::exit(2);
    };
    let number = |i: usize, default: f32| args.get(i).map_or(default, |a| a.parse().expect("a number"));
    let (w, h) = (number(1, 5120.0) as i32, number(2, 1440.0) as i32);
    let spec = &lunar::SPEC;
    let mut settings = Settings::defaults(spec.defs, spec.registry_key);
    settings.set(cfg::DIRECTION, number(3, 0.0) as u32);
    settings.set(cfg::ZOOM, number(4, 19.0) as u32);
    let pixels_per_point = number(5, 1.25);
    let seconds = number(6, 0.0);
    // The repository's copy of the data: this runs from target\, where the
    // saver's own search (beside the program, then ProgramData) finds none.
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets\\lunar");
    lunar::use_data_folder(&data);
    // The lander too: it flies from the start for 50 s, so a time under 50
    // has it on screen (at 45, high up and half way through the crossfade).
    lunar::lander::use_file(&data.join(lunar::lander::LANDER_FILE));
    // And its live 3D model, which the graphics card draws (turning) while
    // the photographs show; the processor always draws the still frame.
    // At 380 s a flyover is part way through its turn in the photo view.
    lunar::lander::use_mesh_file(&data.join(lunar::lander::MESH_FILE));

    // A fixed stretch of ground, so the same command gives the same picture.
    let (cpu, card, mix) = match lunar::both_ways(w, h, &settings, 1234.5, seconds, pixels_per_point) {
        Ok(pair) => pair,
        Err(why) => {
            eprintln!("could not draw both ways: {why}");
            std::process::exit(1);
        }
    };

    let channel = |p: u32, s: u32| ((p >> s) & 0xFF) as i32;
    let mut worst = 0;
    let mut over = [0usize; 3]; // pixels differing by more than 2, 8, 24 steps
    let mut difference = vec![0u32; cpu.len()];
    for (i, (&a, &b)) in cpu.iter().zip(&card).enumerate() {
        let d = [0, 8, 16].iter().map(|&s| (channel(a, s) - channel(b, s)).abs()).max().unwrap();
        worst = worst.max(d);
        for (k, limit) in [2, 8, 24].iter().enumerate() {
            if d > *limit {
                over[k] += 1;
            }
        }
        let shown = (d as u32 * 16).min(255);
        difference[i] = (shown << 16) | (shown << 8) | shown;
    }
    let total = cpu.len() as f64;
    println!(
        "{w}x{h}, direction {}, zoom setting {:.1}, {pixels_per_point} pixels a point, {seconds} s into the crossfade (mix {mix:.2})",
        settings.get(cfg::DIRECTION),
        settings.get(cfg::ZOOM) as f32 / 10.0
    );
    println!(
        "processor vs graphics card: worst difference {worst} steps of 255; over 2: {:.3}%, over 8: {:.3}%, over 24: {:.4}%",
        over[0] as f64 * 100.0 / total,
        over[1] as f64 * 100.0 / total,
        over[2] as f64 * 100.0 / total
    );
    write_bmp(&format!("{prefix}-processor.bmp"), w, h, &cpu).expect("write");
    write_bmp(&format!("{prefix}-card.bmp"), w, h, &card).expect("write");
    write_bmp(&format!("{prefix}-difference.bmp"), w, h, &difference).expect("write");

    match lunar::frame_ms(w, h, &settings, 120, seconds, pixels_per_point) {
        Ok((card_ms, cpu_ms)) => {
            println!("one frame on the graphics card: {card_ms:.2} ms (average of 120, including the read-back of the last)");
            println!("one frame on the processor, all cores: {cpu_ms:.1} ms");
        }
        Err(why) => println!("could not time it: {why}"),
    }
}
