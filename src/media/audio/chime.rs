//! The soft chime at the end of a Pomodoro period (WS4): two sine tones that fade, written
//! once as a WAV file beside the media and played in the app on Windows. Elsewhere the caller
//! rings the system bell instead (opening a player for a chime would be rude).

use std::path::Path;

const SAMPLE_RATE: u32 = 22_050;
const BITS: u16 = 16;
const CHANNELS: u16 = 1;
/// Two notes, a fifth apart, each with its length in milliseconds.
const NOTES: [(f32, u32); 2] = [(660.0, 220), (990.0, 520)];
/// Loudness, as a share of the full range: quiet on purpose.
const VOLUME: f32 = 0.22;
/// How fast a note fades.
const FADE: f32 = 4.0;
const FILE: &str = "chime-v1.wav";
/// A WAV header's size, and the size of its format block.
const HEADER_BYTES: u32 = 36;
const FORMAT_BYTES: u32 = 16;
const PCM: u16 = 1;

/// One note's samples: a sine that fades to nothing.
fn note((hertz, millis): (f32, u32)) -> impl Iterator<Item = i16> {
    let count = SAMPLE_RATE * millis / 1_000;
    (0..count).map(move |i| {
        let time = i as f32 / SAMPLE_RATE as f32;
        let fade = (-FADE * i as f32 / count as f32).exp() * (1.0 - i as f32 / count as f32);
        ((time * hertz * std::f32::consts::TAU).sin() * fade * VOLUME * f32::from(i16::MAX)) as i16
    })
}

/// The chime as a WAV file.
pub fn chime_wav() -> Vec<u8> {
    let data: Vec<u8> = NOTES.into_iter().flat_map(note).flat_map(i16::to_le_bytes).collect();
    let block = CHANNELS * BITS / 8;
    let mut wav = Vec::with_capacity(data.len() + HEADER_BYTES as usize + 8);
    wav.extend(b"RIFF");
    wav.extend((HEADER_BYTES + data.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(FORMAT_BYTES.to_le_bytes());
    wav.extend(PCM.to_le_bytes());
    wav.extend(CHANNELS.to_le_bytes());
    wav.extend(SAMPLE_RATE.to_le_bytes());
    wav.extend((SAMPLE_RATE * u32::from(block)).to_le_bytes());
    wav.extend(block.to_le_bytes());
    wav.extend(BITS.to_le_bytes());
    wav.extend(b"data");
    wav.extend((data.len() as u32).to_le_bytes());
    wav.extend(data);
    wav
}

/// Rings the chime; whether it could (never outside Windows).
pub fn ring(media_dir: &Path) -> bool {
    if !cfg!(target_os = "windows") {
        return false;
    }
    let path = media_dir.join(FILE);
    let written = path.exists() || (std::fs::create_dir_all(media_dir).is_ok() && std::fs::write(&path, chime_wav()).is_ok());
    written && super::play::play_in_app(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chime_is_a_short_quiet_wav() {
        let wav = chime_wav();
        assert_eq!((&wav[..4], &wav[8..16]), (&b"RIFF"[..], &b"WAVEfmt "[..]));
        assert_eq!(crate::domain::post::voice::wav_duration_ms(&wav), Some(740));
        let samples: Vec<i16> = wav[44..].as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
        assert!(samples.iter().all(|s| s.unsigned_abs() < 9_000), "never loud");
        assert_eq!(samples.last().copied().map(i16::unsigned_abs).unwrap_or_default() / 100, 0, "it ends in silence");
    }
}
