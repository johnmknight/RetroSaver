//! Optional sound for a screensaver: a looping background track, and short
//! one-shot effects.
//!
//! A saver that wants sound names audio files in its `Spec`. The files are
//! NOT compiled into the .scr - a five-minute MP3 is far bigger than the
//! program - they live on disk, either beside the running .scr or in
//! %ProgramData%\RetroSaver (see `locate`).
//!
//! HOW IT IS PLAYED
//! ----------------
//! Through MCI, the "Media Control Interface" that has been in Windows since
//! 3.1 and still ships in every version. It is driven by plain-text
//! commands, e.g.
//!
//! ```text
//! open "C:\path\city.mp3" type mpegvideo alias retrosaver
//! setaudio retrosaver volume to 400
//! play retrosaver repeat
//! close retrosaver
//! ```
//!
//! Windows does the MP3 decoding and the looping, so this needs no audio
//! library and no thread of our own. The one requirement is that the thread
//! that issued the commands keeps pumping window messages - which a
//! screensaver's main loop does anyway.

use windows_sys::Win32::Media::Multimedia::{mciGetErrorStringW, mciSendStringW};
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;

use crate::settings::Settings;
use crate::wide;

/// One of a saver's sounds: which file, and how the user's settings control
/// it. Used both for the background track and for the effect.
pub struct Sound {
    /// File name only; `locate` decides which folders to look in.
    pub file: &'static str,
    /// Has the user switched this sound on?
    pub enabled: fn(&Settings) -> bool,
    /// Volume, 0 to 100.
    pub volume: fn(&Settings) -> u32,
}

/// Send one MCI command; on failure return Windows' description of why.
fn command(text: &str) -> Result<(), String> {
    let text = wide(text);
    // SAFETY: `text` is a live null-terminated buffer; no reply is requested.
    let code = unsafe { mciSendStringW(text.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut()) };
    if code == 0 {
        return Ok(());
    }
    let mut buffer = [0u16; 256];
    // SAFETY: the buffer length passed matches the buffer.
    unsafe { mciGetErrorStringW(code, buffer.as_mut_ptr(), buffer.len() as u32) };
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Err(String::from_utf16_lossy(&buffer[..end]))
}

/// Send an MCI command that answers with text, and return the answer.
fn query(text: &str) -> Option<String> {
    let text = wide(text);
    let mut buffer = [0u16; 64];
    // SAFETY: both buffers are live and the length passed matches the reply
    // buffer.
    let code = unsafe {
        mciSendStringW(text.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32, std::ptr::null_mut())
    };
    if code != 0 {
        return None;
    }
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..end]))
}

/// The folder the running .scr is in.
fn program_folder() -> Option<std::path::PathBuf> {
    let mut buffer = [0u16; 1024];
    // SAFETY: the length passed matches the buffer. A null module handle
    // means "the program itself".
    let length = unsafe { GetModuleFileNameW(std::ptr::null_mut(), buffer.as_mut_ptr(), buffer.len() as u32) };
    if length == 0 {
        return None;
    }
    let path = std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..length as usize]));
    path.parent().map(|p| p.to_path_buf())
}

/// Find a sound file on disk. Three places are tried, in order:
///
///   1. beside the .scr - the simple case, and how it runs from dist\;
///   2. %ProgramData%\RetroSaver (normally C:\ProgramData\RetroSaver) - where
///      the install script puts audio. Used when the .scr itself is
///      installed in C:\Windows\System32 (the only place Windows lists
///      screensavers from), where dropping audio files would be poor manners;
///   3. %LOCALAPPDATA%\RetroSaver - where earlier versions installed audio.
///
/// WHY ProgramData AND NOT LOCALAPPDATA: a program installed from the
/// Microsoft Store (or any "packaged" app) has its writes to AppData quietly
/// redirected into a private folder that only that app can see. An installer
/// run from inside such an app - a packaged terminal or editor, say - then
/// believes it has written C:\Users\<you>\AppData\Local\RetroSaver, while
/// for every other program, the real screensaver included, that folder does
/// not exist. ProgramData is not redirected, so everyone sees the same files.
///
/// Not only for sound: any file a saver loads at run time (Lunar Orbit's
/// elevation data) is found the same way, so it installs the same way.
pub(crate) fn locate(file: &str) -> Result<std::path::PathBuf, String> {
    let folder_from = |variable: &str| {
        std::env::var_os(variable).map(|base| std::path::PathBuf::from(base).join("RetroSaver"))
    };
    let candidates = [program_folder(), folder_from("ProgramData"), folder_from("LOCALAPPDATA")];
    candidates
        .into_iter()
        .flatten()
        .map(|folder| folder.join(file))
        .find(|path| path.exists())
        .ok_or_else(|| format!("{file} not found"))
}

/// Open a file under an MCI alias and set its volume.
fn open(path: &std::path::Path, alias: &str, volume_percent: u32) -> Result<(), String> {
    // "mpegvideo" is MCI's (misleadingly named) driver for compressed media,
    // MP3 included. It is the one that supports `repeat` and `setaudio`.
    command(&format!("open \"{}\" type mpegvideo alias {alias}", path.display()))?;
    // MCI volume runs 0 to 1000.
    let volume = volume_percent.min(100) * 10;
    if let Err(reason) = command(&format!("setaudio {alias} volume to {volume}")) {
        let _ = command(&format!("close {alias}"));
        return Err(reason);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Background track
// ---------------------------------------------------------------------------

/// MCI's name for the background track.
const TRACK: &str = "retrosaver";

/// A background track that is playing. Dropping it stops playback and
/// releases the file.
pub struct Player;

impl Player {
    /// How far through the track playback is, in seconds. Wraps back to
    /// zero each time the track loops.
    pub fn position(&self) -> Option<f32> {
        let milliseconds: f32 = query(&format!("status {TRACK} position"))?.trim().parse().ok()?;
        Some(milliseconds / 1000.0)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = command(&format!("close {TRACK}"));
    }
}

/// Start looping a saver's background track, if it has one and the user has
/// it on.
///
/// Returns:
///   Ok(None)          no sound wanted - the normal, silent case
///   Ok(Some(player))  playing; keep the Player alive for as long as it
///                     should continue
///   Err(reason)       sound was wanted but could not start. Callers treat
///                     this as non-fatal: a screensaver with a missing audio
///                     file should still be a screensaver.
pub fn start(sound: Option<&Sound>, settings: &Settings) -> Result<Option<Player>, String> {
    let Some(sound) = sound else { return Ok(None) };
    if !(sound.enabled)(settings) {
        return Ok(None);
    }
    open(&locate(sound.file)?, TRACK, (sound.volume)(settings))?;
    // The file is open from here on, so make the Player first: if `play`
    // fails, dropping it closes the file again.
    let player = Player;
    // Positions are reported in whatever unit the device is set to; ask for
    // milliseconds explicitly rather than rely on the default.
    command(&format!("set {TRACK} time format milliseconds"))?;
    command(&format!("play {TRACK} repeat"))?;
    Ok(Some(player))
}

// ---------------------------------------------------------------------------
// Tunes a saver makes itself
// ---------------------------------------------------------------------------

thread_local! {
    /// The tune that is playing: a whole WAV file in memory. Windows plays
    /// it from here and does not take a copy, so it must stay put, and stay
    /// alive, until the tune is stopped or replaced.
    static TUNE: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Do what a saver asked about its own music (see `Saver::tune`).
///
/// A tune is played with `PlaySound`, the oldest and plainest way Windows
/// has of playing a WAV: given the file in memory, it plays it once in the
/// background and needs no audio library and no thread of ours. It plays one
/// sound at a time for the whole program, which is exactly what is wanted:
/// a new tune takes over from the old. (The looping track and the effects
/// above go through MCI and are not disturbed.)
pub fn tune(request: crate::Tune) {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
    TUNE.with(|slot| {
        // Stop first, always: Windows must have let go of the old tune
        // before its memory is given back.
        // SAFETY: a null sound means "stop whatever is playing".
        unsafe { PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0) };
        let mut held = slot.borrow_mut();
        *held = match request {
            crate::Tune::Play(file) => file,
            crate::Tune::Stop => Vec::new(),
        };
        if !held.is_empty() {
            // SAFETY: with SND_MEMORY the "name" is a pointer to the file's
            // bytes. They live in `TUNE` until the next call here stops the
            // sound before replacing them. SND_NODEFAULT: if it cannot be
            // played, stay silent, do not play the system beep.
            unsafe { PlaySoundW(held.as_ptr() as *const u16, std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
        }
    });
}

/// Stop any tune and give its memory back. Called when the program ends.
pub fn stop_tune() {
    tune(crate::Tune::Stop);
}

// ---------------------------------------------------------------------------
// One-shot effects
// ---------------------------------------------------------------------------

/// How many copies of the effect can be sounding at once.
///
/// An MCI device plays one thing at a time: telling it to play again while
/// it is still playing restarts it, cutting the first sound off. So the same
/// file is opened several times under different aliases ("voices") and each
/// request goes to the next voice in turn. Four is plenty for a short hiss.
const VOICES: usize = 4;

/// A loaded sound effect, ready to be triggered. Dropping it releases the
/// file.
pub struct Effect {
    next: usize,
}

fn voice(index: usize) -> String {
    format!("retrosaverfx{index}")
}

impl Effect {
    /// Play the effect once, from the start.
    pub fn play(&mut self) {
        // "from 0" rewinds first: a voice that has played before is sitting
        // at the end of the file, and would otherwise play nothing.
        let _ = command(&format!("play {} from 0", voice(self.next)));
        self.next = (self.next + 1) % VOICES;
    }
}

impl Drop for Effect {
    fn drop(&mut self) {
        for index in 0..VOICES {
            let _ = command(&format!("close {}", voice(index)));
        }
    }
}

/// Load a saver's sound effect, if it has one and the user has it on.
/// Returns the same three cases as `start`.
pub fn load_effect(sound: Option<&Sound>, settings: &Settings) -> Result<Option<Effect>, String> {
    let Some(sound) = sound else { return Ok(None) };
    if !(sound.enabled)(settings) {
        return Ok(None);
    }
    let path = locate(sound.file)?;
    // Build the Effect before opening anything, so that if a later voice
    // fails to open, dropping it closes the ones that did.
    let effect = Effect { next: 0 };
    for index in 0..VOICES {
        open(&path, &voice(index), (sound.volume)(settings))?;
    }
    Ok(Some(effect))
}
