//! Build script: embed the Windows application manifest.
//!
//! The manifest is a small XML blob inside the .exe that Windows reads before
//! the program starts. Two things in it matter here:
//!
//!   - DPI awareness. Without it, Windows assumes the program knows nothing
//!     about high-DPI displays, renders it at a low resolution and blurs it
//!     up - fatal for a picture made of deliberately crisp single pixels.
//!   - Common Controls version 6. Without it the settings dialog's sliders
//!     and buttons are drawn in the flat grey Windows 95 style.
//!
//! The embed-manifest crate writes the resource directly, so no Windows SDK
//! resource compiler (rc.exe) is needed. Its default manifest already turns
//! on both of the above.

use embed_manifest::{embed_manifest, new_manifest};

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest(new_manifest("RetroSaver.Skyline")).expect("unable to embed manifest");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
