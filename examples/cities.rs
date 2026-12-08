//! Render many FINISHED Gotham cities side by side, without opening a
//! window and without waiting for any of them to build.
//!
//! One city tells you little about a generator: any single result can be
//! lucky or unlucky. This asks each of several seeds for a city, jumps it
//! straight to completion (the same shortcut the Screen Saver Settings
//! preview uses), and tiles the results into one picture, so that what the
//! rules ALWAYS do, and what they only sometimes do, can be seen at a glance.
//!
//! It also prints, for each city, how much of the picture above the horizon
//! is covered by buildings, and how high the skyline reaches at ten places
//! across the width.
//!
//! Usage:
//!   cargo run --release --example cities -- <out.bmp> [columns] [rows] [width] [height] [first-seed]
//!
//!   out.bmp      the sheet to write
//!   columns,rows how many cities across and down (default 2 x 4)
//!   width,height size of each city in cells (default 480 x 270)
//!   first-seed   seeds run from here upward (default 1)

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
    let out = args.first().expect("usage: cities <out.bmp> [columns] [rows] [width] [height] [first-seed]");
    let number = |index: usize, default: i32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (columns, rows) = (number(1, 2), number(2, 4));
    let (w, h) = (number(3, 480), number(4, 270));
    let first_seed = number(5, 1) as u64;

    // No airships and no crossing ships: they hide the skyline and the
    // waterfront we are here to look at. (16 is "Liner and freighter".)
    let spec = &gotham::SPEC;
    let mut settings = Settings::defaults(spec.defs, spec.registry_key);
    settings.set(3, 0);
    settings.set(16, 0);

    let mut sheet = vec![0u32; (columns * w * rows * h) as usize];
    let mut frame = vec![0u32; (w * h) as usize];
    for n in 0..(columns * rows) {
        let seed = first_seed + n as u64;
        let mut city = (spec.create)(w, h, &settings, seed);
        city.prefill(0.0);
        // One step, so the picture is past its fade-in.
        city.step(0.04);
        city.render(&mut frame);

        // Which cells are building? Ask the same seed for a second city and
        // leave it EMPTY: same sky, same clouds, nothing built. Every cell
        // that differs between the two has something standing in it. (This
        // catches the far towers, which are too dark and too red to tell
        // from sky by colour.)
        let mut empty = (spec.create)(w, h, &settings, seed);
        empty.step(0.04);
        // Past the fade-in, without letting anything be built: the intro
        // lasts three seconds, and only the fade depends on the time.
        for _ in 0..70 {
            empty.step(0.04);
            city.step(0.04);
        }
        city.render(&mut frame);
        let mut bare = vec![0u32; (w * h) as usize];
        empty.render(&mut bare);
        let differs: Vec<bool> = frame.iter().zip(&bare).map(|(a, b)| a != b).collect();
        let built = |i: usize| differs[i];
        let horizon = (h as f32 * 0.70) as i32;
        let covered = (0..horizon * w).filter(|&i| built(i as usize)).count();
        // The skyline: in each of ten strips, the highest row with building
        // in at least a third of the strip, as a share of the height.
        let mut line = String::new();
        for strip in 0..10 {
            let (x0, x1) = (strip * w / 10, (strip + 1) * w / 10);
            let top = (0..horizon)
                .find(|&y| (x0..x1).filter(|&x| built((y * w + x) as usize)).count() as i32 * 3 > x1 - x0)
                .unwrap_or(horizon);
            line.push_str(&format!(" {:.2}", top as f32 / h as f32));
        }
        println!(
            "seed {seed:>3}: {:>2}% of the sky area built on; skyline at{line}",
            covered * 100 / (horizon * w) as usize
        );

        let (ox, oy) = ((n % columns) * w, (n / columns) * h);
        for y in 0..h {
            let from = (y * w) as usize;
            let to = ((oy + y) * columns * w + ox) as usize;
            sheet[to..to + w as usize].copy_from_slice(&frame[from..from + w as usize]);
        }
    }
    write_bmp(out, columns * w, rows * h, &sheet).expect("write sheet");
    println!("{} cities of {w}x{h} written to {out}", columns * rows);
}
