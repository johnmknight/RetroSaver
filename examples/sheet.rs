//! Write a contact sheet of every kind of building Gotham Skyline can make:
//! the ordinary towers by the crown they wear, the bridges and pier, and
//! the eight landmarks, each alone in its own labelled tile.
//!
//! In a finished city most of any one building is hidden behind others and
//! the far ones are tiny, which makes the designs hard to judge. Here each
//! is brought as close as will fit its tile. (So they are not to scale with
//! one another; see `gotham::contact_sheet`.)
//!
//! Usage:
//!   cargo run --release --example sheet -- <out.bmp> [tile-width] [tile-height] [seed]
//!
//!   out.bmp     the sheet to write (four tiles across)
//!   tile size   in cells (default 480 x 270)
//!   seed        which random towers to draw (default 1)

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
    let out = args.first().expect("usage: sheet <out.bmp> [tile-width] [tile-height] [seed]");
    let number = |index: usize, default: u64| args.get(index).map_or(default, |a| a.parse().expect("a number"));
    let (tile_w, tile_h, seed) = (number(1, 480) as i32, number(2, 270) as i32, number(3, 1));

    let (w, h, pixels) = gotham::contact_sheet(tile_w, tile_h, seed);
    write_bmp(out, w, h, &pixels).expect("write sheet");
    println!("{w}x{h} contact sheet written to {out}");
}
