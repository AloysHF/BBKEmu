//! Streaming stereo resampler for the point-reading boards' captured PCM.
//!
//! The board produces 16-bit PCM at its codec rate (mono or stereo), which is
//! queued here and pulled at the rate the frontend expects, using linear
//! interpolation between neighbouring source frames.

use std::collections::VecDeque;

pub struct PcmResampler {
    frames: VecDeque<[f32; 2]>,
    source_rate: u32,
    source_channels: u8,
    /// Read position of the next output frame, in source frames from the front
    /// of the queue.
    position: f64,
}

impl Default for PcmResampler {
    fn default() -> Self {
        Self::new()
    }
}

impl PcmResampler {
    pub fn new() -> Self {
        Self {
            frames: VecDeque::new(),
            source_rate: 0,
            source_channels: 0,
            position: 0.0,
        }
    }

    /// Queue one chunk of interleaved 16-bit PCM. A change of rate or channel
    /// count starts a fresh stream so stale frames are not reinterpreted.
    pub fn push(&mut self, samples: &[i16], rate: u32, channels: u8) {
        if rate == 0 || channels == 0 || samples.is_empty() {
            return;
        }
        if self.source_rate != rate || self.source_channels != channels {
            self.frames.clear();
            self.position = 0.0;
            self.source_rate = rate;
            self.source_channels = channels;
        }
        for frame in samples.chunks(channels as usize) {
            let left = frame[0] as f32 / 32768.0;
            let right = if channels >= 2 {
                frame[1] as f32 / 32768.0
            } else {
                left
            };
            self.frames.push_back([left, right]);
        }
        // Bound the queue at about two seconds of audio.
        let limit = rate as usize * 2;
        while self.frames.len() > limit {
            self.frames.pop_front();
        }
    }

    /// Pull `out.len()` stereo frames at `out_rate` Hz.
    pub fn pull(&mut self, out_rate: u32, out: &mut [[f32; 2]]) {
        if self.source_rate == 0 || out_rate == 0 {
            out.fill([0.0, 0.0]);
            return;
        }
        let ratio = self.source_rate as f64 / out_rate as f64;
        for slot in out.iter_mut() {
            while self.position >= 1.0 && self.frames.len() >= 2 {
                self.frames.pop_front();
                self.position -= 1.0;
            }
            *slot = if self.frames.is_empty() {
                self.position = 0.0;
                [0.0, 0.0]
            } else {
                if self.position > 1.0 {
                    // Not enough look-ahead yet: hold the last frame.
                    self.position = 1.0;
                }
                let a = self.frames[0];
                let b = self.frames.get(1).copied().unwrap_or(a);
                let t = self.position as f32;
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
            };
            self.position += ratio;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A constant signal stays constant at any ratio, and the queue drains at
    /// the requested output rate.
    #[test]
    fn resamples_a_steady_signal_without_changing_its_level() {
        let mut resampler = PcmResampler::new();
        // One second of 8 kHz mono at +0.5.
        let input = vec![16384i16; 8000];
        resampler.push(&input, 8000, 1);
        let mut out = [[0.0f32; 2]; 4410];
        resampler.pull(44100, &mut out);
        for frame in out {
            assert!((frame[0] - 0.5).abs() < 0.01, "left {}", frame[0]);
            assert!((frame[1] - 0.5).abs() < 0.01, "right {}", frame[1]);
        }
        // 8000 source frames cover 44100 output frames; half a second is 22050.
        let mut half = [[0.0f32; 2]; 22050];
        resampler.pull(44100, &mut half);
        assert!((half[22049][0] - 0.5).abs() < 0.02);
    }

    /// Linear interpolation lands between two neighbouring samples.
    #[test]
    fn interpolates_between_source_frames() {
        let mut resampler = PcmResampler::new();
        // 16 kHz source: 0.0 then 0.5; at 32 kHz the middle output sample is
        // halfway between them.
        resampler.push(&[0, 16384], 16000, 1);
        let mut out = [[0.0f32; 2]; 2];
        resampler.pull(32000, &mut out);
        assert!(out[0][0].abs() < 1e-4);
        assert!((out[1][0] - 0.25).abs() < 1e-3, "got {}", out[1][0]);
    }

    /// Stereo channels stay separate and a format change drops stale frames.
    #[test]
    fn keeps_channels_and_resets_on_format_change() {
        let mut resampler = PcmResampler::new();
        resampler.push(&[16384, -16384], 44100, 2);
        let mut out = [[0.0f32; 2]; 1];
        resampler.pull(44100, &mut out);
        assert!((out[0][0] - 0.5).abs() < 1e-3);
        assert!((out[0][1] + 0.5).abs() < 1e-3);

        // Switch to mono: the queued stereo frame must not leak through.
        resampler.push(&[-16384], 44100, 1);
        resampler.pull(44100, &mut out);
        assert!((out[0][0] + 0.5).abs() < 1e-3, "got {}", out[0][0]);
        assert!((out[0][1] + 0.5).abs() < 1e-3, "got {}", out[0][1]);
    }

    /// With nothing queued the output is silence, not noise.
    #[test]
    fn silence_when_empty() {
        let mut resampler = PcmResampler::new();
        let mut out = [[0.5f32; 2]; 8];
        resampler.pull(44100, &mut out);
        assert!(out.iter().all(|frame| *frame == [0.0, 0.0]));
    }
}
