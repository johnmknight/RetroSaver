//! Render one Retro PC Christmas scene to a picture file, without opening a
//! window: the way to look at a scene while drawing it.
//!
//! Usage:
//!   cargo run --example xmas_scene -- <scene> <seconds> <out.png> [scale] [frames] [seed] [width] [height]
//!
//!   scene    title | street | window | tree | snowman | fireplace | closing
//!   seconds  how long to run the scene before the (first) picture
//!   out.png  where to write it
//!   scale    screen pixels per cell (default 4)
//!   frames   how many pictures, a third of a second apart, side by side in
//!            one file (default 1). Use 3 or 4 to see what moves.
//!   seed     varies the scene's details (default 1)
//!   width    how many cells wide a screen to draw for (default 320, the
//!            old 4:3 picture; 384 is a 16:9 monitor, 732 a 32:9 one). A
//!            scene that cannot fill a wide screen is drawn 320 wide anyway.
//!   height   how many cells tall (default 200). Give 216 and 384 for a
//!            1080 x 1920 monitor turned on its side.
//!
//! The title bar is drawn too, as the show draws it.
//!
//! The PNG is written by hand, uncompressed, so that no image library is
//! needed: the project's rule is no dependencies it can do without.

use std::io::Write;

use retrosaver::savers::xmas::ega::{self, EGA, H, W};
use retrosaver::savers::xmas::scene_by_name;

/// The checksum PNG puts after every chunk.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

/// Write 0x00RRGGBB pixels as a PNG whose data is "stored": valid, but not
/// compressed.
fn write_png(path: &str, w: usize, h: usize, pixels: &[u32]) -> std::io::Result<()> {
    // Each row is a filter byte (0: none) then its pixels as R, G, B.
    let mut raw = Vec::with_capacity(h * (1 + w * 3));
    for row in pixels.chunks(w) {
        raw.push(0);
        for p in row {
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
    }
    // A zlib stream of stored blocks, each at most 65535 bytes, then the
    // Adler-32 checksum of the data.
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, block) in blocks.iter().enumerate() {
        z.push((i == blocks.len() - 1) as u8);
        z.extend_from_slice(&(block.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(block.len() as u16)).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());

    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut header = Vec::new();
    header.extend_from_slice(&(w as u32).to_be_bytes());
    header.extend_from_slice(&(h as u32).to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]); // 8 bits a channel, RGB
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    std::fs::File::create(path)?.write_all(&out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("usage: xmas_scene <scene> <seconds> <out.png> [scale] [frames] [seed] [width] [height]");
        std::process::exit(2);
    }
    let seconds: f32 = args[1].parse().expect("seconds");
    let scale: usize = args.get(3).map(|s| s.parse().expect("scale")).unwrap_or(4);
    let frames: usize = args.get(4).map(|s| s.parse().expect("frames")).unwrap_or(1);
    let seed: u64 = args.get(5).map(|s| s.parse().expect("seed")).unwrap_or(1);
    let width: i32 = args.get(6).map(|s| s.parse().expect("width")).unwrap_or(W);
    let height: i32 = args.get(7).map(|s| s.parse().expect("height")).unwrap_or(H);
    let Some(mut scene) = scene_by_name(&args[0], seed, 1.0, width, height) else {
        eprintln!("unknown scene '{}'", args[0]);
        std::process::exit(2);
    };

    // Run in small steps, as the screensaver does, so snow and the like end
    // up where they really would.
    let mut left = seconds;
    while left > 0.0 {
        scene.step(left.min(1.0 / 30.0));
        left -= 1.0 / 30.0;
    }

    let mut canvas = scene.canvas();
    let (w, h) = (canvas.w as usize, canvas.h as usize);
    let gap = if frames > 1 { 2 } else { 0 };
    let sheet_w = (w * frames + gap * (frames - 1)) * scale;
    let mut sheet = vec![0x00FF_00FFu32; sheet_w * h * scale];
    for f in 0..frames {
        scene.draw(&mut canvas);
        ega::title_bar(&mut canvas, "Merry Christmas");
        for y in 0..h * scale {
            for x in 0..w * scale {
                let colour = EGA[canvas.px[(y / scale) * w + x / scale] as usize];
                sheet[y * sheet_w + f * (w + gap) * scale + x] = colour;
            }
        }
        for _ in 0..10 {
            scene.step(1.0 / 30.0);
        }
    }
    write_png(&args[2], sheet_w, h * scale, &sheet).expect("write");
    println!("wrote {}", args[2]);
}
