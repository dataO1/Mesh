//! Spectrum of the audio before and after an effect, for the editor

use std::collections::VecDeque;
use std::sync::Arc;

use realfft::{RealFftPlanner, RealToComplex};

use super::dsp::{db, RATE};
use super::picture::frequencies;

const FFT: usize = 4096;
/// Level of silence in dB
const FLOOR: f32 = -90.0;
/// Fall of the curves in dB per second
const FALL: f32 = 45.0;

pub struct Spectrum {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    /// Newest input and output
    audio: VecDeque<[f32; 2]>,
    /// (Hz, dB before, dB after)
    levels: Vec<(f32, f32, f32)>,
}

impl Spectrum {
    pub fn new(points: usize) -> Self {
        let window = (0..FFT).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / FFT as f32).cos()).collect();
        Self {
            fft: RealFftPlanner::new().plan_fft_forward(FFT),
            window,
            audio: VecDeque::from(vec![[0.0; 2]; FFT]),
            levels: frequencies(points).map(|f| (f, FLOOR, FLOOR)).collect(),
        }
    }

    pub fn clear(&mut self) {
        self.audio.iter_mut().for_each(|a| *a = [0.0; 2]);
        self.levels.iter_mut().for_each(|l| (l.1, l.2) = (FLOOR, FLOOR));
    }

    /// Add new audio. `seconds` have passed since the last call.
    pub fn push(&mut self, new: &[[f32; 2]], seconds: f32) {
        if new.is_empty() {
            // Nothing plays
            self.audio.iter_mut().for_each(|a| *a = [0.0; 2]);
        }
        self.audio.extend(new);
        self.audio.drain(..self.audio.len() - FFT);
        let now = [self.bands(0), self.bands(1)];
        for (i, l) in self.levels.iter_mut().enumerate() {
            l.1 = now[0][i].max(l.1 - FALL * seconds).max(FLOOR);
            l.2 = now[1][i].max(l.2 - FALL * seconds).max(FLOOR);
        }
    }

    pub fn levels(&self) -> &[(f32, f32, f32)] {
        &self.levels
    }

    /// Level around each point, tilted so that music looks level
    fn bands(&self, side: usize) -> Vec<f32> {
        let mut time: Vec<f32> = self.audio.iter().zip(&self.window).map(|(a, w)| a[side] * w).collect();
        let mut bins = self.fft.make_output_vec();
        if self.fft.process(&mut time, &mut bins).is_err() {
            return vec![FLOOR; self.levels.len()];
        }
        let width = (self.levels[1].0 / self.levels[0].0).sqrt();
        let bin = |hz: f32| hz * FFT as f32 / RATE;
        self.levels
            .iter()
            .map(|(hz, ..)| {
                let (from, to) = (bin(hz / width), bin(hz * width));
                let level = if to - from < 1.0 {
                    let (i, t) = (bin(*hz) as usize, bin(*hz).fract());
                    bins[i].norm() * (1.0 - t) + bins[(i + 1).min(FFT / 2)].norm() * t
                } else {
                    bins[from as usize..=(to as usize).min(FFT / 2)].iter().map(|b| b.norm()).fold(0.0, f32::max)
                };
                // A full-scale sine has 0 dB at 1 kHz
                db(level * 4.0 / FFT as f32) + 4.0 * (hz / 1_000.0).log2()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sine_shows_up_in_its_place() {
        let mut s = Spectrum::new(120);
        let audio: Vec<[f32; 2]> = (0..FFT).map(|i| (std::f32::consts::TAU * 1_000.0 * i as f32 / RATE).sin()).map(|x| [x, 0.1 * x]).collect();
        s.push(&audio, 0.03);
        let top = s.levels().iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert!((top.0 / 1_000.0 - 1.0).abs() < 0.06 && top.1.abs() < 1.5, "{top:?}");
        assert!((top.1 - top.2 - 20.0).abs() < 0.5);
        s.push(&[], 10.0);
        assert!(s.levels().iter().all(|l| l.1 == FLOOR));
    }
}
