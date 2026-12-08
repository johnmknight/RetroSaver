//! Draw Lunar Orbit's "file missing" screens without opening a window, in
//! the language in use (set `RETROSAVER_LANGUAGE`, e.g. `de`, to choose
//! one), to see the notes in every language without hiding the data files.
//!
//! Usage:
//!   cargo run --release --example lunar_note -- <out-prefix> [width] [height]
//!
//! Writes <out-prefix>-noheights.bmp (no heights: the grid and the note)
//! and <out-prefix>-nophoto.bmp (no photographs: the contours and the
//! note). Defaults: 1280 x 400, the size of John's smallest monitor, where
//! a long translation is likeliest not to fit.

use std::io::Write;

use retrosaver::savers::lunar::{self, Data, Lunar};
use retrosaver::settings::Settings;
use retrosaver::Saver;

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
        eprintln!("usage: lunar_note <out-prefix> [width] [height]");
        std::process::exit(2);
    };
    let number = |i: usize, default: i32| args.get(i).map_or(default, |a| a.parse().expect("a number"));
    let (w, h) = (number(1, 1280), number(2, 400));
    lunar::use_data_folder(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets\\lunar"));
    let heights = lunar::heights().expect("the repository's heights");
    let settings = Settings::defaults(lunar::SPEC.defs, lunar::SPEC.registry_key);
    let cases = [
        ("noheights", Data { heights_missing: Some("lola_strip_2240x5760_i16.bin not found"), ..Data::default() }),
        ("nophoto", Data { heights: Some(heights), photo_missing: Some("wac_strip_2240x5760_u8.bin not found"), ..Data::default() }),
    ];
    for (name, data) in cases {
        let mut saver = Lunar::with_data(w, h, &settings, 7, data);
        // A moment where the wandering note is clear of the edges.
        saver.step(20.0);
        let mut out = vec![0u32; (w * h) as usize];
        saver.render(&mut out);
        write_bmp(&format!("{prefix}-{name}.bmp"), w, h, &out).expect("write");
    }
    println!("{w}x{h}, language {}", retrosaver::i18n::code());
}
