//! The synthesiser: turns a carol's notes (see carols.rs) into sound.
//!
//! It is modelled on the sound chip of a 1980s home computer, the kind the
//! PCjr and the Tandy 1000 had and the first of the Christmas cards played
//! on: THREE voices, each able to sound one note at a time, and each making
//! the plainest sound there is, a SQUARE WAVE (the loudspeaker pushed fully
//! out for half of each cycle and fully in for the other half). That
//! hollow, buzzy tone is the sound of the period.
//!
//! Nothing here plays anything. `render` works out the whole carol as a
//! list of loudspeaker positions ("samples"), 22,050 of them for every
//! second, and `wav` wraps those in the header that makes them a WAV file.
//! The show hands that to the host, which is the part that knows how to
//! make Windows play it (see `Saver::tune`).

use super::carols::Carol;

/// Samples per second. Half the rate of a CD: ample for square waves, and
/// 45 seconds of carol comes to about 2 MB while it plays.
pub const RATE: u32 = 22_050;

/// The pause between one time through a carol and the next, in milliseconds.
const GAP_MS: u32 = 700;

/// How loud each voice is against the others: melody, middle, bass.
const GAINS: [f32; 3] = [0.30, 0.15, 0.22];

/// How long `repeats` times through a carol lasts, in seconds, counting the
/// pause after each.
pub fn seconds(carol: &Carol, repeats: u32) -> f32 {
    ((carol.length_ms + GAP_MS) * repeats) as f32 / 1000.0
}

/// How many notes of the melody have been struck, `at` seconds into
/// `repeats` times through a carol. Scenes step their animation by this,
/// so that things move on the notes of the tune.
pub fn melody_notes_by(carol: &Carol, repeats: u32, at: f32) -> i32 {
    let ms = (at.max(0.0) * 1000.0) as u32;
    let round = (ms / (carol.length_ms + GAP_MS)).min(repeats.saturating_sub(1));
    let within = ms - round * (carol.length_ms + GAP_MS);
    let melody = carol.voices[0];
    (round as usize * melody.len() + melody.partition_point(|n| n.0 <= within)) as i32
}

/// The pitch of a MIDI note number in cycles a second: 69 is the A above
/// middle C, 440 a second, and every 12 numbers up doubles it.
fn pitch(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

/// The whole carol, `repeats` times through, as samples. `volume` is 0 to
/// 100.
pub fn render(carol: &Carol, repeats: u32, volume: u32) -> Vec<i16> {
    let rate = RATE as f32;
    let per_ms = rate / 1000.0;
    let once = ((carol.length_ms + GAP_MS) as f32 * per_ms) as usize;
    let mut mix = vec![0f32; once * repeats as usize];

    for (voice, gain) in carol.voices.iter().zip(GAINS) {
        for &(start, length, note) in voice.iter() {
            // Stop a little short of the next note, so that two notes of
            // the same pitch in a row are heard as two.
            let sounding = ((length as f32 - 14.0).max(30.0) * per_ms) as usize;
            let first = (start as f32 * per_ms) as usize;
            let step = pitch(note) / rate; // cycles per sample
            for k in 0..sounding {
                let t = k as f32 / rate;
                // The square wave itself: +1 for the first half of each
                // cycle, -1 for the second.
                let wave = if (k as f32 * step).fract() < 0.5 { 1.0 } else { -1.0 };
                // Its loudness over the life of the note. It comes up over
                // 3 ms and dies away over the last 10 (a note switched
                // straight on or off makes a click), and in between falls
                // from full to about two thirds, like a struck string, which
                // keeps long notes from droning.
                let rise = (t / 0.003).min(1.0);
                let fall = ((sounding - k) as f32 / rate / 0.010).min(1.0);
                let ring = 0.65 + 0.35 * (-t * 4.0).exp();
                let sample = wave * gain * rise * fall * ring;
                for round in 0..repeats as usize {
                    if let Some(cell) = mix.get_mut(round * once + first + k) {
                        *cell += sample;
                    }
                }
            }
        }
    }

    // Take the edge off. A true square wave has overtones far above what
    // 22,050 samples a second can carry, and they fold back as a harsh
    // whistle; each sample is moved only part of the way to its new value,
    // which rounds the corners of the wave as a small loudspeaker would.
    let level = volume.min(100) as f32 / 100.0 * 32_000.0;
    let mut smooth = 0f32;
    mix.iter()
        .map(|&s| {
            smooth += 0.5 * (s - smooth);
            (smooth * level).clamp(-32_767.0, 32_767.0) as i16
        })
        .collect()
}

/// Samples as a WAV file in memory: a 44-byte header saying "one channel,
/// 16 bits, `RATE` samples a second", then the samples.
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // length of the format block
    out.extend_from_slice(&1u16.to_le_bytes()); // plain samples, not compressed
    out.extend_from_slice(&1u16.to_le_bytes()); // one channel
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes()); // bytes a second
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes a sample
    out.extend_from_slice(&16u16.to_le_bytes()); // bits a sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&bytes.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::carols::O_CHRISTMAS_TREE;
    use super::*;

    #[test]
    fn a_carol_renders_to_sound_of_its_own_length_that_never_clips() {
        let carol = &O_CHRISTMAS_TREE;
        let samples = render(carol, 1, 100);
        let want = seconds(carol, 1) * RATE as f32;
        assert!((samples.len() as f32 - want).abs() < 2.0, "{} samples for {want}", samples.len());
        let loudest = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(loudest > 8_000, "too quiet to hear: {loudest}");
        assert!(loudest < 32_767, "three voices together overflow: {loudest}");
        // It starts with a note and ends with the pause.
        assert!(samples[..2000].iter().any(|&s| s.unsigned_abs() > 2_000));
        assert!(samples[samples.len() - 2000..].iter().all(|&s| s.unsigned_abs() < 50));
        // Muted, it is silence.
        assert!(render(carol, 1, 0).iter().all(|&s| s == 0));
    }

    #[test]
    fn the_first_note_is_at_the_pitch_the_score_gives() {
        // O Christmas Tree in G opens on the D above middle C: 293.7 cycles
        // a second. Count the times the melody's first 250 ms swings from
        // below to above the middle. (Only the melody: the other two voices
        // come in later.)
        let carol = &O_CHRISTMAS_TREE;
        assert_eq!(carol.voices[0][0].2, 62);
        assert!(carol.voices[1][0].0 > 250 && carol.voices[2][0].0 > 250);
        let samples = render(carol, 1, 100);
        let window = &samples[200..200 + (RATE / 4) as usize];
        let swings = window.windows(2).filter(|p| p[0] < 0 && p[1] >= 0).count() as f32;
        let heard = swings * 4.0;
        assert!((heard - 293.7).abs() < 12.0, "heard about {heard} cycles a second");
    }

    #[test]
    fn the_melody_is_counted_note_by_note_and_carries_on_through_a_repeat() {
        let carol = &O_CHRISTMAS_TREE;
        let melody = carol.voices[0].len() as i32;
        assert_eq!(melody_notes_by(carol, 2, 0.0), 1, "the first note is struck at once");
        let mut last = 0;
        for tenth in 0..(seconds(carol, 2) * 10.0) as i32 + 20 {
            let n = melody_notes_by(carol, 2, tenth as f32 / 10.0);
            assert!(n >= last, "the count never goes back");
            last = n;
        }
        assert_eq!(melody_notes_by(carol, 1, 9999.0), melody);
        assert_eq!(last, 2 * melody, "twice through is every note twice");
    }

    #[test]
    fn a_wav_file_says_what_is_in_it() {
        let file = wav(&[0, 1, -1, 32_000]);
        assert_eq!(file.len(), 44 + 8);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(file[4..8].try_into().unwrap()), 36 + 8);
        assert_eq!(u32::from_le_bytes(file[24..28].try_into().unwrap()), RATE);
        assert_eq!(i16::from_le_bytes(file[50..52].try_into().unwrap()), 32_000);
    }
}
