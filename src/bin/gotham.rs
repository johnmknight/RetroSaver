//! RetroSaverGothamSkyline.scr - the art-deco city under a red sky.

// Without this Windows would open a console window behind the screensaver.
#![windows_subsystem = "windows"]

fn main() {
    retrosaver::app::run(&retrosaver::savers::gotham::SPEC);
}
