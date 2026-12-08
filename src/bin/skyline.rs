//! RetroSaverSkyline.scr - the city skyline screensaver.

// Without this Windows would open a console window behind the screensaver.
#![windows_subsystem = "windows"]

fn main() {
    retrosaver::app::run(&retrosaver::savers::skyline::SPEC);
}
