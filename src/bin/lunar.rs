//! RetroSaverLunarOrbit.scr - the Moon's real relief passing under an orbit.

// Without this Windows would open a console window behind the screensaver.
#![windows_subsystem = "windows"]

fn main() {
    retrosaver::app::run(&retrosaver::savers::lunar::SPEC);
}
