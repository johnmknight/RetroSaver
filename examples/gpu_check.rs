//! Check the graphics card's drawing of Gotham Skyline against the
//! processor's, without opening a window.
//!
//! The same instant of the same finished city is drawn both ways (the
//! graphics card draws into a hidden picture and it is read back), and the
//! two are compared cell by cell. They are not expected to be identical to
//! the last bit: the two do their arithmetic in slightly different orders
//! and round differently. They are expected to be the same PICTURE, so the
//! report is how many cells differ by more than a few steps of brightness,
//! and where the worst is.
//!
//! Usage:
//!   cargo run --release --example gpu_check -- <out-prefix> [width] [height] [seed] [seconds]
//!
//! Writes <out-prefix>-processor.bmp, <out-prefix>-card.bmp and
//! <out-prefix>-difference.bmp (the difference made 16 times brighter).

use std::io::Write;

use retrosaver::savers::gotham;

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
    let prefix = args.first().expect("usage: gpu_check <out-prefix> [width] [height] [seed] [seconds]");
    let number = |index: usize, default: f32| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (w, h) = (number(1, 1920.0) as i32, number(2, 1080.0) as i32);
    let (seed, seconds) = (number(3, 1.0) as u64, number(4, 4.0));

    let (w, h, processor, card, smoothed) = match gotham::both_ways(w, h, seed, seconds) {
        Ok((w, h, [processor, card, smoothed])) => (w, h, processor, card, smoothed),
        Err(why) => {
            println!("the graphics card could not draw it: {why}");
            std::process::exit(1);
        }
    };

    // The largest difference in any one colour channel, for each cell.
    let apart = |a: u32, b: u32| {
        (0..3).map(|n| (((a >> (n * 8)) & 0xFF) as i32 - ((b >> (n * 8)) & 0xFF) as i32).abs()).max().unwrap_or(0)
    };
    let differences: Vec<i32> = processor.iter().zip(&card).map(|(&a, &b)| apart(a, b)).collect();
    let cells = differences.len();
    let count = |more_than: i32| differences.iter().filter(|&&d| d > more_than).count();
    let (worst_at, worst) = differences.iter().enumerate().max_by_key(|(_, &d)| d).map(|(i, &d)| (i, d)).unwrap_or((0, 0));
    println!("{w}x{h}, {cells} cells");
    println!("identical:            {:>9} ({:.2}%)", cells - count(0), (cells - count(0)) as f64 * 100.0 / cells as f64);
    println!("differ by more than 2:{:>9} ({:.3}%)", count(2), count(2) as f64 * 100.0 / cells as f64);
    println!("differ by more than 8:{:>9} ({:.3}%)", count(8), count(8) as f64 * 100.0 / cells as f64);
    println!(
        "worst: {worst} at column {}, row {} (processor {:06x}, card {:06x})",
        worst_at as i32 % w,
        worst_at as i32 / w,
        processor[worst_at],
        card[worst_at]
    );

    let shown: Vec<u32> = differences.iter().map(|&d| (d * 16).min(255) as u32 * 0x0001_0101).collect();
    write_bmp(&format!("{prefix}-processor.bmp"), w, h, &processor).expect("write");
    write_bmp(&format!("{prefix}-card.bmp"), w, h, &card).expect("write");
    // The same again with the edges smoothed, which only the graphics
    // card does: not compared, just written out to be looked at.
    let changed = card.iter().zip(&smoothed).filter(|(a, b)| a != b).count();
    println!("smoothing the edges changed {changed} cells ({:.2}%)", changed as f64 * 100.0 / cells as f64);
    write_bmp(&format!("{prefix}-smooth.bmp"), w, h, &smoothed).expect("write");
    write_bmp(&format!("{prefix}-difference.bmp"), w, h, &shown).expect("write");
}
