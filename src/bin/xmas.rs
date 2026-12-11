//! RetroSaverRetroPCChristmas.scr - the Christmas scenes screensaver.

// Without this Windows would open a console window behind the screensaver.
#![windows_subsystem = "windows"]

fn main() {
    retrosaver::app::run(&retrosaver::savers::xmas::SPEC);
}
