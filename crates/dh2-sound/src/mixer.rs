//! Adds up what is playing. It stands in for DirectSound: loudness and balance are in its
//! hundredths of a decibel. It only fills memory; handing that to a sound card is up to the caller.

use crate::wav::Clip;
use std::sync::Arc;

/// As quiet as DirectSound goes, which is silent.
pub const SILENT: i32 = -10000;

pub struct Voice {
    clip: Arc<Clip>,
    at: f64,
    pub looped: bool,
    pub playing: bool,
    /// 0 is the file as it is, [`SILENT`] nothing.
    pub volume: i32,
    /// Below 0 the right side gets quieter, above 0 the left.
    pub pan: i32,
}

/// How much is left of a sound at so many hundredths of a decibel.
pub fn gain(volume: i32) -> f32 {
    if volume <= SILENT { 0.0 } else { 10f32.powf(volume.min(0) as f32 / 2000.0) }
}

impl Voice {
    pub fn new(clip: Arc<Clip>) -> Voice {
        Voice { clip, at: 0.0, looped: false, playing: false, volume: 0, pan: 0 }
    }

    pub fn rewind(&mut self) {
        self.at = 0.0;
    }

    /// Adds this voice to left and right samples taken `rate` times a second.
    pub fn mix(&mut self, out: &mut [[f32; 2]], rate: u32) {
        let samples = &self.clip.samples;
        if samples.is_empty() {
            self.playing = false;
        }
        let step = self.clip.rate as f64 / rate as f64;
        let left = gain(self.volume - self.pan.max(0));
        let right = gain(self.volume + self.pan.min(0));
        for o in out {
            if !self.playing {
                return;
            }
            let i = self.at as usize;
            let next = match samples.get(i + 1) {
                Some(&s) => s,
                None if self.looped => samples[0],
                None => 0,
            };
            let f = self.at.fract() as f32;
            let s = samples[i] as f32 * (1.0 - f) + next as f32 * f;
            o[0] += s * left;
            o[1] += s * right;
            self.at += step;
            if self.at >= samples.len() as f64 {
                self.at = if self.looped { self.at % samples.len() as f64 } else { 0.0 };
                self.playing = self.looped;
            }
        }
    }
}

/// To 16 bits, cutting off what is too loud.
pub fn finish(mix: &[[f32; 2]]) -> Vec<i16> {
    mix.iter().flatten().map(|&s| s.round() as i16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(rate: u32, samples: &[i16]) -> Voice {
        let mut v = Voice::new(Arc::new(Clip { rate, samples: samples.to_vec() }));
        v.playing = true;
        v
    }

    #[test]
    fn plays_to_the_end_once_or_for_ever() {
        let mut out = [[0.0; 2]; 6];
        let mut v = voice(100, &[10, 20]);
        v.mix(&mut out, 100);
        assert_eq!(out.map(|o| o[0]), [10.0, 20.0, 0.0, 0.0, 0.0, 0.0]);
        assert!(!v.playing);
        let mut out = [[0.0; 2]; 6];
        let mut v = voice(50, &[10, 20]);
        v.looped = true;
        v.mix(&mut out, 100);
        assert_eq!(out.map(|o| o[1]), [10.0, 15.0, 20.0, 15.0, 10.0, 15.0]);
    }

    #[test]
    fn loudness_balance_and_limits() {
        assert_eq!((gain(0), gain(SILENT)), (1.0, 0.0));
        assert!((gain(-2000) - 0.1).abs() < 1e-6);
        let mut out = [[0.0; 2]];
        let mut v = voice(100, &[1000]);
        v.pan = -2000;
        v.mix(&mut out, 100);
        assert_eq!(finish(&out), [1000, 100]);
        assert_eq!(finish(&[[40000.0, -40000.0]]), [i16::MAX, i16::MIN]);
    }
}
