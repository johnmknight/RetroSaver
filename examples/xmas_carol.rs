//! Write one Retro PC Christmas carol to a WAV file, exactly as the
//! screensaver's synthesiser plays it: the way to hear a carol without
//! running the screensaver.
//!
//! Usage:
//!   cargo run --example xmas_carol -- <scene> <out.wav> [times] [volume]
//!
//!   scene    the scene whose carol it is: title | street | window | tree |
//!            snowman | fireplace | closing
//!   out.wav  where to write it
//!   times    how many times through (default 1)
//!   volume   0 to 100 (default 40, the screensaver's own default)

use retrosaver::savers::xmas::carols::carol_for;
use retrosaver::savers::xmas::synth;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: xmas_carol <scene> <out.wav> [times] [volume]");
        std::process::exit(2);
    }
    let Some(carol) = carol_for(&args[0]) else {
        eprintln!("the scene '{}' has no carol", args[0]);
        std::process::exit(2);
    };
    let times: u32 = args.get(2).map(|s| s.parse().expect("times")).unwrap_or(1);
    let volume: u32 = args.get(3).map(|s| s.parse().expect("volume")).unwrap_or(40);
    let samples = synth::render(carol, times, volume);
    std::fs::write(&args[1], synth::wav(&samples)).expect("write");
    println!(
        "wrote {}: {}, {:.1} s, {} + {} + {} notes",
        args[1],
        carol.title,
        synth::seconds(carol, times),
        carol.voices[0].len(),
        carol.voices[1].len(),
        carol.voices[2].len()
    );
}
