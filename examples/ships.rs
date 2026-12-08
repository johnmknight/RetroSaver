//! Draw Gotham Skyline at moments when its ships are crossing the harbour:
//! the liner, the freighter, both together, and the freighter tied up at
//! her berth on the harbour wall.
//!
//! Usage:
//!   cargo run --release --example ships -- <out-prefix> [width] [height] [seed]
//!
//! Writes <out-prefix>-liner.bmp, -freighter.bmp, -both.bmp and -docked.bmp.

use std::io::Write;

use retrosaver::savers::gotham;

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
    let prefix = args.first().expect("usage: ships <out-prefix> [width] [height] [seed]");
    let number = |index: usize, default: f32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h, seed) = (number(1, 1920.0) as i32, number(2, 1080.0) as i32, number(3, 1.0) as u64);
    for (which, name) in [(0, "liner"), (1, "freighter"), (2, "both"), (3, "docked")] {
        match gotham::ship_snapshot(w, h, seed, which) {
            Some((w, h, pixels)) => {
                let path = format!("{prefix}-{name}.bmp");
                write_bmp(&path, w, h, &pixels).expect("write");
                println!("{path}");
            }
            None => println!("{name}: no such moment within a day"),
        }
    }
}
