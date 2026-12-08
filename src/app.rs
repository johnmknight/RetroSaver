//! Deciding what a launch is asking for.
//!
//! WHAT MAKES A PROGRAM A SCREENSAVER
//! ----------------------------------
//! A .scr file is a normal .exe with a different extension. Windows runs it
//! with one of three command-line switches and expects it to behave
//! accordingly:
//!
//!   /s            Show the screensaver, full screen, until the user moves.
//!   /p <hwnd>     Preview: draw inside the given window - the little
//!                 monitor picture in the Screen Saver Settings dialog.
//!   /c[:<hwnd>]   Configure: show the settings dialog. Also what happens
//!                 with no switch at all, e.g. on a double-click.
//!
//! Two extra switches exist for development and are never used by Windows:
//!
//!   /w            Run in an ordinary resizable window.
//!   /wf           The same, with the scene already established.

use crate::{config, host, Spec};

#[derive(Debug, PartialEq)]
enum Mode {
    Screensaver,
    /// Parent window handle to draw inside.
    Preview(isize),
    /// Owner window handle, or 0 for none.
    Configure(isize),
    Windowed { prefill: bool },
}

/// Work out the mode from the command line (program name already removed).
///
/// Windows is inconsistent about the exact form, so this accepts all of:
/// upper or lower case, `/` or `-`, and the handle either after a colon
/// (`/c:1234`) or as the next argument (`/p 1234`).
fn parse_mode(args: &[String]) -> Mode {
    let Some(first) = args.first() else {
        return Mode::Configure(0);
    };
    let switch = first.trim_start_matches(['/', '-']).to_ascii_lowercase();

    // A handle is a decimal number, either glued on after ':' or separate.
    let handle = switch
        .split_once(':')
        .map(|(_, h)| h.to_string())
        .or_else(|| args.get(1).cloned())
        .and_then(|h| h.trim().parse::<isize>().ok())
        .unwrap_or(0);

    match switch.chars().next() {
        Some('s') => Mode::Screensaver,
        Some('p') if handle != 0 => Mode::Preview(handle),
        Some('w') => Mode::Windowed { prefill: switch.contains('f') },
        // /c, a preview request with no usable window, or anything
        // unrecognised: showing settings is the harmless choice.
        _ => Mode::Configure(handle),
    }
}

/// The whole program for one screensaver: read the command line and do what
/// it asks. Each binary's `main` is a single call to this.
pub fn run(spec: &'static Spec) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_mode(&args) {
        Mode::Screensaver => host::run_screensaver(spec),
        Mode::Preview(parent) => host::run_preview(spec, parent),
        Mode::Windowed { prefill } => host::run_windowed(spec, prefill),
        Mode::Configure(owner) => config::run(spec, owner),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(args: &[&str]) -> Mode {
        parse_mode(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn no_arguments_means_configure() {
        assert_eq!(mode(&[]), Mode::Configure(0));
    }

    #[test]
    fn run_switch_in_any_form() {
        assert_eq!(mode(&["/s"]), Mode::Screensaver);
        assert_eq!(mode(&["/S"]), Mode::Screensaver);
        assert_eq!(mode(&["-s"]), Mode::Screensaver);
    }

    #[test]
    fn preview_takes_its_window_from_the_next_argument_or_a_colon() {
        assert_eq!(mode(&["/p", "66052"]), Mode::Preview(66052));
        assert_eq!(mode(&["/P:66052"]), Mode::Preview(66052));
    }

    #[test]
    fn preview_without_a_window_falls_back_to_configure() {
        assert_eq!(mode(&["/p"]), Mode::Configure(0));
    }

    #[test]
    fn configure_with_and_without_an_owner() {
        assert_eq!(mode(&["/c"]), Mode::Configure(0));
        assert_eq!(mode(&["/c:1234"]), Mode::Configure(1234));
    }

    #[test]
    fn development_switches() {
        assert_eq!(mode(&["/w"]), Mode::Windowed { prefill: false });
        assert_eq!(mode(&["/wf"]), Mode::Windowed { prefill: true });
    }
}
