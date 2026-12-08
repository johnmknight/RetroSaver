//! Write several frames of a FINISHED Gotham city, a set time apart, to
//! see how the moving parts move (smoke, clouds, airships, water) without
//! opening a window.
//!
//! Usage:
//!   cargo run --release --example frames -- <out-prefix> [width] [height] [count] [seconds-apart] [seed]
//!
//! Writes <out-prefix>-0.bmp, <out-prefix>-1.bmp, ...

use std::io::Write;

use retrosaver::savers::gotham;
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
    let prefix = args.first().expect("usage: frames <out-prefix> [width] [height] [count] [seconds-apart] [seed]");
    let number = |index: usize, default: f32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h, count) = (number(1, 1920.0) as i32, number(2, 1080.0) as i32, number(3, 3.0) as i32);
    let (apart, seed) = (number(4, 2.0), number(5, 1.0) as u64);

    let spec = &gotham::SPEC;
    let settings = Settings::defaults(spec.defs, spec.registry_key);
    let mut city = (spec.create)(w, h, &settings, seed);
    city.prefill(0.0);
    let mut frame = vec![0u32; (w * h) as usize];
    for n in 0..count {
        // Small steps, as the real program takes them.
        let steps = if n == 0 { 100 } else { (apart * 25.0) as i32 };
        for _ in 0..steps {
            city.step(0.04);
        }
        city.render(&mut frame);
        let path = format!("{prefix}-{n}.bmp");
        write_bmp(&path, w, h, &frame).expect("write frame");
        println!("{path}");
    }
}
