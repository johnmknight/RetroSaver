//! Draw Gotham Skyline at moments chosen for its elevated railway: a train
//! half-way over the river, and a train standing at the terminal by the
//! harbour. The cars on the skyway are in both.
//!
//! Usage:
//!   cargo run --release --example traffic -- <out-prefix> [width] [height] [seed] [nofog]
//!
//! With "nofog" the harbour fog is off, to see the waterfront plainly.
//! Writes <out-prefix>-river.bmp and <out-prefix>-terminal.bmp.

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
    let prefix = args.first().expect("usage: traffic <out-prefix> [width] [height] [seed]");
    let number = |index: usize, default: f32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h, seed) = (number(1, 1920.0) as i32, number(2, 1080.0) as i32, number(3, 1.0) as u64);
    let fog = args.get(4).map_or(true, |a| a != "nofog");
    for (which, name) in [(0, "river"), (1, "terminal")] {
        match gotham::traffic_snapshot(w, h, seed, which, fog) {
            Some((w, h, pixels)) => {
                let path = format!("{prefix}-{name}.bmp");
                write_bmp(&path, w, h, &pixels).expect("write");
                println!("{path}");
            }
            None => println!("{name}: no such moment within an hour"),
        }
    }
}
