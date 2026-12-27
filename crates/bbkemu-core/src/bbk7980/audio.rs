//! Programmable sound generator of the BBK 7980.
//!
//! Two square-wave channels are driven from the on-chip I/O registers:
//!
//! ```text
//! 0x10/0x11  channel 0 preload (low byte, high nibble)
//! 0x12/0x13  channel 1 preload
//! 0x14       unused by the tone generator
//! 0x16       control: bit 0 master mute, bits 1-2 channel enable,
//!            bit 3 channel 1 noise mode (silences its tone),
//!            bits 4-6 clock select
//! 0x17       volume: low nibble channel 0, high nibble channel 1
//! ```
//!
//! A channel toggles every half period of `2 * (4096 - preload)` input
//! clocks, where the input clock is 32.768 kHz for select 7, `CPU_HZ >> (select
//! + 1)` for select 0-3 and `CPU_HZ` otherwise. Each channel contributes
//! `+/-volume * 900` to a signed 16-bit mix.

use crate::audio::AUDIO_SAMPLE_RATE;
use crate::bbk7980::bus::{register, CPU_HZ, IO_SIZE};

/// Mixing weight of one volume step, matching the 16-bit board output.
const AMPLITUDE: i32 = 900;

/// One second of generated audio, the most a frontend can fall behind.
const MAX_QUEUED: usize = AUDIO_SAMPLE_RATE as usize;

/// Tone generator state.
pub struct Psg {
    phase: [u64; 2],
    /// Samples generated since reset, used to pace generation against cycles.
    samples: u64,
    buffer: Vec<f32>,
}

impl Default for Psg {
    fn default() -> Self {
        Self::new()
    }
}

impl Psg {
    pub fn new() -> Self {
        Self {
            phase: [0; 2],
            samples: 0,
            buffer: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.phase = [0; 2];
        self.samples = 0;
        self.buffer.clear();
    }

    /// Reset a channel's phase when its enable bit turns on, as the hardware
    /// restarts the divider on the enable edge.
    pub fn enable_changed(&mut self, old: u8, new: u8) {
        for (channel, phase) in self.phase.iter_mut().enumerate() {
            let mask = 2 << channel;
            if new & mask != 0 && old & mask == 0 {
                *phase = 0;
            }
        }
    }

    /// Generate every sample due up to `clocks`.
    pub fn sync(&mut self, clocks: u64, io: &[u8; IO_SIZE]) {
        let due = clocks.saturating_mul(u64::from(AUDIO_SAMPLE_RATE)) / u64::from(CPU_HZ);
        while self.samples < due {
            self.samples += 1;
            let sample = self.next_sample(io);
            self.buffer.push(sample);
        }
        if self.buffer.len() > MAX_QUEUED {
            let excess = self.buffer.len() - MAX_QUEUED;
            self.buffer.drain(..excess);
        }
    }

    fn next_sample(&mut self, io: &[u8; IO_SIZE]) -> f32 {
        let control = io[register::TONE_CONTROL as usize];
        if control & 1 != 0 {
            return 0.0;
        }
        let select = (control >> 4) & 7;
        let hz = u64::from(CPU_HZ);
        let psg_clock = match select {
            7 => 32_768,
            s if s < 4 => hz >> (s + 1),
            _ => hz,
        };
        let rate = u64::from(AUDIO_SAMPLE_RATE);
        let volume = io[register::TONE_VOLUME as usize];
        let mut mixed = 0i32;
        for (channel, phase) in self.phase.iter_mut().enumerate() {
            if control & (2 << channel) == 0 || (channel == 1 && control & 8 != 0) {
                continue;
            }
            let base = register::TONE_CHANNEL as usize + channel * 2;
            let preload = u64::from(io[base]) | (u64::from(io[base + 1] & 15) << 8);
            let period = (4096 - preload) * 2 * rate;
            *phase = (*phase + psg_clock) % period;
            let level = i32::from((volume >> (channel * 4)) & 15);
            let sign = if *phase < period / 2 { 1 } else { -1 };
            mixed += sign * level * AMPLITUDE;
        }
        mixed as f32 / 32768.0
    }

    /// Drain queued samples into `out`, padding with silence when empty.
    pub fn mix(&mut self, out: &mut [f32]) {
        let take = out.len().min(self.buffer.len());
        out[..take].copy_from_slice(&self.buffer[..take]);
        out[take..].fill(0.0);
        self.buffer.drain(..take);
    }

    /// Samples waiting to be played.
    pub fn queued_frames(&self) -> usize {
        self.buffer.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bbk7980::bus::Memory7980;

    fn enable(channel: u8, preload: u16, volume: u8, clock_select: u8) -> [u8; IO_SIZE] {
        let mut io = [0u8; IO_SIZE];
        let base = register::TONE_CHANNEL as usize + usize::from(channel) * 2;
        io[base] = preload as u8;
        io[base + 1] = (preload >> 8) as u8;
        io[register::TONE_CONTROL as usize] = (2 << channel) | (clock_select << 4);
        io[register::TONE_VOLUME as usize] = volume << (channel * 4);
        io
    }

    /// A 10 kHz tone at select 0: preload 3996 gives a half period of
    /// 2 * (4096 - 3996) = 200 clocks at 2 MHz, i.e. 10 kHz.
    #[test]
    fn generates_a_square_wave_at_the_programmed_pitch() {
        let mut psg = Psg::new();
        let io = enable(0, 3996, 15, 0);
        let clocks = u64::from(CPU_HZ) / 10; // 0.1 s
        psg.sync(clocks, &io);
        let mut out = vec![0.0f32; 4410];
        psg.mix(&mut out);
        let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!((peak - 15.0 * 900.0 / 32768.0).abs() < 1e-3, "peak {peak}");
        // 10 kHz over 0.1 s is 1000 periods, 2000 level changes.
        let changes = out
            .windows(2)
            .filter(|w| (w[0] > 0.0) != (w[1] > 0.0))
            .count();
        assert!((1990..=2010).contains(&changes), "changes {changes}");
    }

    /// Master mute and a zero volume both silence the output.
    #[test]
    fn mute_and_volume_silence_the_output() {
        let mut psg = Psg::new();
        let mut io = enable(0, 3996, 15, 0);
        io[register::TONE_CONTROL as usize] |= 1;
        psg.sync(u64::from(CPU_HZ) / 100, &io);
        let mut out = vec![0.0f32; 441];
        psg.mix(&mut out);
        assert!(out.iter().all(|&s| s == 0.0));

        let mut psg = Psg::new();
        let io = enable(0, 3996, 0, 0);
        psg.sync(u64::from(CPU_HZ) / 100, &io);
        psg.mix(&mut out);
        assert!(out.iter().all(|&s| s == 0.0));
    }

    /// Both channels mix independently and channel 1's noise bit mutes only
    /// that channel's tone.
    #[test]
    fn channels_mix_and_noise_bit_silences_channel_one() {
        let mut psg = Psg::new();
        let mut io = enable(0, 3996, 15, 0);
        let base = register::TONE_CHANNEL as usize + 2;
        io[base] = 3000u16 as u8;
        io[base + 1] = (3000u16 >> 8) as u8;
        io[register::TONE_CONTROL as usize] |= 4;
        io[register::TONE_VOLUME as usize] |= 8 << 4;
        psg.sync(u64::from(CPU_HZ) / 100, &io);
        let mut out = vec![0.0f32; 441];
        psg.mix(&mut out);
        let both = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(both > 15.0 * 900.0 / 32768.0);

        // Noise mode on channel 1 leaves only channel 0's level.
        let mut psg = Psg::new();
        io[register::TONE_CONTROL as usize] |= 8;
        psg.sync(u64::from(CPU_HZ) / 100, &io);
        psg.mix(&mut out);
        let only_one = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!((only_one - 15.0 * 900.0 / 32768.0).abs() < 1e-3);
    }

    /// The stock firmware programs both channels on boot and plays a tone.
    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 7980 firmware"]
    fn plays_the_boot_tone() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let loaded = crate::firmware::load_7980(&root).unwrap();
        let mut board = crate::bbk7980::Bbk7980::new(&loaded.nor, loaded.nand.as_deref());
        let mut peak = 0.0f32;
        for _ in 0..300 {
            board.run_frame();
            let mut block = [0.0f32; 735];
            board.mix_audio(&mut block);
            for sample in block {
                peak = peak.max(sample.abs());
            }
        }
        assert!(peak > 0.01, "no tone output (peak {peak})");
    }

    /// Writing the tone registers advances the generator and the enable edge
    /// resets the channel phase.
    #[test]
    fn register_writes_pace_generation_and_reset_phase() {
        let mut board = Memory7980::new(&[], None);
        board.write(register::TONE_VOLUME, 15);
        board.write(register::TONE_CHANNEL, 3996u16 as u8);
        board.write(register::TONE_CHANNEL + 1, (3996u16 >> 8) as u8);
        board.write(register::TONE_CONTROL, 0x02);
        board.clocks = u64::from(CPU_HZ) / 100;
        board.tick();
        let mut out = vec![0.0f32; 441];
        board.mix_audio(&mut out);
        assert!(out.iter().any(|&s| s != 0.0));
        // Disable and re-enable the channel: phase restarts at zero.
        board.write(register::TONE_CONTROL, 0x00);
        board.write(register::TONE_CONTROL, 0x02);
        board.clocks += 200;
        board.tick();
        let mut first = vec![0.0f32; 4];
        board.mix_audio(&mut first);
        assert!(first[0] > 0.0, "phase did not restart: {}", first[0]);
    }
}
