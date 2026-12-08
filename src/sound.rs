//! PC-speaker style beeps, synthesized as square waves at startup.

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};

const RATE: u32 = 22050;

pub struct Sounds {
    pub step: Sound,
    pub push: Sound,
    pub tick: Sound,
    pub solved: Sound,
}

/// `(frequency in Hz, seconds)`; a frequency of 0 is silence.
fn square(notes: &[(f32, f32)], volume: f32) -> Vec<i16> {
    let mut out = Vec::new();
    for &(freq, secs) in notes {
        let n = (secs * RATE as f32) as usize;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let high = freq > 0.0 && (t * freq).fract() < 0.5;
            let v = if freq <= 0.0 { 0.0 } else if high { volume } else { -volume };
            out.push((v * i16::MAX as f32) as i16);
        }
    }
    out
}

fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes()); // byte rate
    b.extend_from_slice(&2u16.to_le_bytes()); // block align
    b.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    b
}

async fn load(notes: &[(f32, f32)], volume: f32) -> Option<Sound> {
    load_sound_from_bytes(&wav(&square(notes, volume))).await.ok()
}

impl Sounds {
    /// Returns `None` when no audio device is available.
    pub async fn new() -> Option<Sounds> {
        Some(Sounds {
            step: load(&[(1400.0, 0.008)], 0.12).await?,
            push: load(&[(260.0, 0.025), (200.0, 0.025)], 0.18).await?,
            tick: load(&[(2400.0, 0.004)], 0.06).await?,
            solved: load(
                &[(523.0, 0.08), (659.0, 0.08), (784.0, 0.08), (1047.0, 0.16)],
                0.18,
            )
            .await?,
        })
    }
}

pub fn play(sound: &Sound) {
    play_sound(sound, PlaySoundParams { looped: false, volume: 1.0 });
}
