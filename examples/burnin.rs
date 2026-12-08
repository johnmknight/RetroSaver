//! BURN-IN HEAT MAP for Gotham Skyline: which parts of the screen would
//! never change if the city were never rebuilt and its towers were
//! replaced one at a time instead. (See `gotham::burn_in_map` for exactly
//! what is replaced and what is kept.)
//!
//! Usage:
//!   cargo run --release --example burnin -- <out-prefix> [width] [height] [seed] [samples] [swap-share] [seconds-apart]
//!
//! Writes:
//!   <out-prefix>-heat.bmp     how much each cell changed: red never, then
//!                             orange, yellow, green, blue, to black for a
//!                             cell that changed a great deal;
//!   <out-prefix>-overlay.bmp  the city, darkened, with the cells that
//!                             (nearly) never changed painted red - bright
//!                             red where they are also bright on screen,
//!                             which is where burn-in would show first;
//! and prints a breakdown by what each cell shows.

use std::io::Write;

use retrosaver::savers::gotham::{self, BURN_IN_KINDS};

/// Brightness ranges below this count as "never changed": a few steps is
/// grain and rounding, nothing an eye or a panel would register.
const STILL: u8 = 4;
/// Below this, "barely changed".
const LITTLE: u8 = 16;
/// Average brightness above this counts as "bright" for burn-in purposes:
/// a dark pixel that never changes wears a screen far less than a lit one.
const BRIGHT: u8 = 40;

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

fn rgb(r: f32, g: f32, b: f32) -> u32 {
    ((r.clamp(0.0, 255.0) as u32) << 16) | ((g.clamp(0.0, 255.0) as u32) << 8) | b.clamp(0.0, 255.0) as u32
}

/// The heat colour for a brightness range: red (none) through orange,
/// yellow, green and blue to black (a great deal).
fn heat(range: u8) -> u32 {
    const STOPS: [(f32, [f32; 3]); 6] = [
        (0.0, [255.0, 0.0, 0.0]),
        (8.0, [255.0, 140.0, 0.0]),
        (20.0, [240.0, 230.0, 0.0]),
        (45.0, [0.0, 190.0, 60.0]),
        (90.0, [30.0, 60.0, 200.0]),
        (160.0, [0.0, 0.0, 0.0]),
    ];
    let r = range as f32;
    for pair in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (pair[0], pair[1]);
        if r <= b {
            let t = (r - a) / (b - a);
            return rgb(ca[0] + (cb[0] - ca[0]) * t, ca[1] + (cb[1] - ca[1]) * t, ca[2] + (cb[2] - ca[2]) * t);
        }
    }
    0
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let prefix = args.first().expect("usage: burnin <out-prefix> [width] [height] [seed] [samples] [swap-share] [seconds-apart]");
    let number = |index: usize, default: f32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h, seed) = (number(1, 1280.0) as i32, number(2, 720.0) as i32, number(3, 1.0) as u64);
    let (samples, share, apart) = (number(4, 120.0) as u32, number(5, 0.15), number(6, 30.0));

    let map = gotham::burn_in_map(w, h, seed, samples, share, apart);
    let (w, h) = (map.w, map.h);
    let cells = map.range.len();

    let heat_map: Vec<u32> = map.range.iter().map(|&r| heat(r)).collect();
    write_bmp(&format!("{prefix}-heat.bmp"), w, h, &heat_map).expect("write");
    let overlay: Vec<u32> = (0..cells)
        .map(|i| {
            let p = map.first[i];
            let grey = (0.299 * ((p >> 16) & 0xFF) as f32 + 0.587 * ((p >> 8) & 0xFF) as f32 + 0.114 * (p & 0xFF) as f32) * 0.45;
            if map.range[i] < STILL {
                if map.mean[i] >= BRIGHT { rgb(255.0, 30.0, 30.0) } else { rgb(110.0 + grey, 0.0, 0.0) }
            } else if map.range[i] < LITTLE {
                rgb(grey + 60.0, grey + 40.0, grey)
            } else {
                rgb(grey, grey, grey)
            }
        })
        .collect();
    write_bmp(&format!("{prefix}-overlay.bmp"), w, h, &overlay).expect("write");

    let percent = |n: usize, of: usize| if of == 0 { 0.0 } else { n as f64 * 100.0 / of as f64 };
    let still = map.range.iter().filter(|&&r| r < STILL).count();
    let little = map.range.iter().filter(|&&r| r < LITTLE).count();
    let bright_still = (0..cells).filter(|&i| map.range[i] < STILL && map.mean[i] >= BRIGHT).count();
    println!("{w}x{h}, seed {seed}: {samples} samples {apart} s apart, {:.0}% of towers replaced each time", share * 100.0);
    println!("whole screen: never changed {:.1}%, barely changed {:.1}%, never changed AND bright {:.2}%", percent(still, cells), percent(little, cells), percent(bright_still, cells));
    println!();
    println!("{:<18} {:>9} {:>14} {:>15} {:>22}", "what it shows", "of screen", "never changed", "barely changed", "never changed & bright");
    for (k, name) in BURN_IN_KINDS.iter().enumerate() {
        let of: Vec<usize> = (0..cells).filter(|&i| map.kind[i] as usize == k).collect();
        let still = of.iter().filter(|&&i| map.range[i] < STILL).count();
        let little = of.iter().filter(|&&i| map.range[i] < LITTLE).count();
        let bright = of.iter().filter(|&&i| map.range[i] < STILL && map.mean[i] >= BRIGHT).count();
        println!(
            "{:<18} {:>8.1}% {:>13.1}% {:>14.1}% {:>21.2}%",
            name,
            percent(of.len(), cells),
            percent(still, of.len()),
            percent(little, of.len()),
            percent(bright, of.len())
        );
    }
}
