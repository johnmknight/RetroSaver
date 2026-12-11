//! The screensavers themselves. One file each, none of them containing any
//! Windows code - they only fill a buffer of pixels - which is what lets
//! `cargo test` exercise them without opening a window.

pub mod gotham;
pub mod lunar;
pub mod orions;
pub mod skyline;
pub mod storm;
pub mod xmas;
