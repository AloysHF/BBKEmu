//! Ingenic JZ4740 AC97/I2S controller and internal codec (playback path).
//!
//! The 9588/9688 use the internal codec and the 9388 uses an external codec.
//! Firmware streams PCM through the DMA controller's AIC TX request (DRT 24). This
//! model keeps the software-visible register block, the 32-entry TX FIFO,
//! the internal codec mute/volume controls and the FIFO sample clock. Output
//! is queued downstream of the FIFO clock so a slow or missing host backend
//! cannot stall the guest's DMA engine.

use crate::audio::PcmResampler;
use crate::bbk9588::soc::tcu::PCLK_HZ;

/// TX FIFO depth, in samples.
pub const FIFO_DEPTH: usize = 32;

/// Register offsets inside the AIC window.
pub mod reg {
    pub const AICFR: u32 = 0x00;
    pub const AICCR: u32 = 0x04;
    pub const ACCR1: u32 = 0x08;
    pub const ACCR2: u32 = 0x0c;
    pub const I2SCR: u32 = 0x10;
    pub const AICSR: u32 = 0x14;
    pub const ACSR: u32 = 0x18;
    pub const I2SSR: u32 = 0x1c;
    pub const ACCAR: u32 = 0x20;
    pub const ACCDR: u32 = 0x24;
    pub const ACSAR: u32 = 0x28;
    pub const ACSDR: u32 = 0x2c;
    pub const I2SDIV: u32 = 0x30;
    pub const AICDR: u32 = 0x34;
    pub const CDCCR1: u32 = 0x80;
    pub const CDCCR2: u32 = 0x84;
}

const AICFR_RESET: u32 = 0x0000_7800;
const AICFR_RW_MASK: u32 = 0x0000_ff7f;
const AICFR_LSMP: u32 = 1 << 6;
const AICFR_ICDC: u32 = 1 << 5;
const AICFR_RST: u32 = 1 << 3;
const AICFR_ENB: u32 = 1 << 0;

const AICCR_RW_MASK: u32 = 0x003f_cf7f;
const AICCR_TDMS: u32 = 1 << 14;
const AICCR_M2S: u32 = 1 << 11;
const AICCR_ENDSW: u32 = 1 << 10;
const AICCR_ASVTSU: u32 = 1 << 9;
const AICCR_FLUSH: u32 = 1 << 8;
const AICCR_EROR: u32 = 1 << 6;
const AICCR_ETUR: u32 = 1 << 5;
const AICCR_ERFS: u32 = 1 << 4;
const AICCR_ETFS: u32 = 1 << 3;
const AICCR_ENLBF: u32 = 1 << 2;
const AICCR_ERPL: u32 = 1 << 1;

const ACCR1_RW_MASK: u32 = 0x03ff_03ff;
const ACCR2_RW_MASK: u32 = 0x0007_000f;
const I2SCR_RW_MASK: u32 = 0x0000_1011;

const AICSR_TFS: u32 = 1 << 3;
const AICSR_RFS: u32 = 1 << 4;
const AICSR_TUR: u32 = 1 << 5;
const AICSR_ROR: u32 = 1 << 6;
const AICSR_W0C_MASK: u32 = AICSR_ROR | AICSR_TUR;

const I2SSR_BSY: u32 = 1 << 2;
const I2SDIV_RESET: u32 = 0x0000_0003;

const CDCCR1_RESET: u32 = 0x021b_2302;
const CDCCR1_RW_MASK: u32 = 0x3f1f_7f03;
const CDCCR1_SW2ON: u32 = 1 << 25;
const CDCCR1_EDAC: u32 = 1 << 24;
const CDCCR1_HPMUTE: u32 = 1 << 14;
const CDCCR1_SUSPD: u32 = 1 << 1;
const CDCCR1_RST: u32 = 1 << 0;

const CDCCR2_RESET: u32 = 0x0017_0803;
const CDCCR2_RW_MASK: u32 = 0x001f_0f33;
const CDCCR2_SMPR_SHIFT: u32 = 8;
const CDCCR2_SMPR_MASK: u32 = 0x0f;
const CDCCR2_HPVOL_MASK: u32 = 0x03;

const SAMPLE_RATES: [u32; 9] = [8000, 11025, 12000, 16000, 22050, 24000, 32000, 44100, 48000];

const SAMPLE_BITS: [u32; 5] = [8, 16, 18, 20, 24];

/// Frames accumulated before a batch is handed to the resampler.
const BATCH_FRAMES: usize = 64;

/// The AIC and internal codec.
pub struct Aic {
    external_rate: Option<u32>,
    aicfr: u32,
    aiccr: u32,
    accr1: u32,
    accr2: u32,
    i2scr: u32,
    status_flags: u32,
    acsr: u32,
    accar: u32,
    accdr: u32,
    acsar: u32,
    acsdr: u32,
    i2sdiv: u32,
    cdccr1: u32,
    cdccr2: u32,
    tx_fifo: [u32; FIFO_DEPTH],
    tx_head: usize,
    tx_count: usize,
    last_tx_sample: [u32; 2],
    /// Fractional sample accumulator, in PCLK cycles * codec rate.
    frame_accum: u64,
    batch: Vec<i16>,
    pcm: PcmResampler,
    /// Mono frames produced since reset.
    output_frames: u64,
    /// Samples pushed into the TX FIFO by DMA since reset.
    tx_dma_samples: u64,
    /// Frames popped from an empty FIFO since reset.
    underruns: u64,
}

impl Default for Aic {
    fn default() -> Self {
        Self::new()
    }
}

impl Aic {
    pub fn new() -> Self {
        Self {
            external_rate: None,
            aicfr: AICFR_RESET,
            aiccr: 0,
            accr1: 0,
            accr2: 0,
            i2scr: 0,
            status_flags: 0,
            acsr: 0,
            accar: 0,
            accdr: 0,
            acsar: 0,
            acsdr: 0,
            i2sdiv: I2SDIV_RESET,
            cdccr1: CDCCR1_RESET,
            cdccr2: CDCCR2_RESET,
            tx_fifo: [0; FIFO_DEPTH],
            tx_head: 0,
            tx_count: 0,
            last_tx_sample: [0; 2],
            frame_accum: 0,
            batch: Vec::with_capacity(BATCH_FRAMES),
            pcm: PcmResampler::new(),
            output_frames: 0,
            tx_dma_samples: 0,
            underruns: 0,
        }
    }

    /// Hardware reset: control registers return to their reset values and
    /// the FIFO, output queue and counters are cleared.
    pub fn reset(&mut self) {
        self.external_rate = None;
        self.aicfr = AICFR_RESET;
        self.i2sdiv = I2SDIV_RESET;
        self.cdccr1 = CDCCR1_RESET;
        self.cdccr2 = CDCCR2_RESET;
        self.soft_reset();
        self.output_frames = 0;
        self.tx_dma_samples = 0;
        self.underruns = 0;
        self.last_tx_sample = [0; 2];
        self.frame_accum = 0;
        self.batch.clear();
        self.pcm.clear();
    }

    fn soft_reset(&mut self) {
        self.aiccr = 0;
        self.accr1 = 0;
        self.accr2 = 0;
        self.i2scr = 0;
        self.status_flags = 0;
        self.acsr = 0;
        self.accar = 0;
        self.accdr = 0;
        self.acsar = 0;
        self.acsdr = 0;
        self.fifo_clear();
        self.frame_accum = 0;
        self.batch.clear();
        self.pcm.clear();
    }

    fn fifo_clear(&mut self) {
        self.tx_head = 0;
        self.tx_count = 0;
        self.tx_fifo = [0; FIFO_DEPTH];
    }

    /// True while the AIC is clocking samples out of the TX FIFO.
    pub fn playing(&self) -> bool {
        self.aicfr & AICFR_ENB != 0 && self.aiccr & AICCR_ERPL != 0 && self.aiccr & AICCR_ENLBF == 0
    }

    // The 9388 firmware selects its external stereo codec through I2SDIV
    // and the clock prescaler. Both 8 and 16 kHz use divider 0x52.
    pub(super) fn select_external_rate(&mut self, divider: u32, half_clock: bool) {
        self.external_rate = Some(match divider {
            0x52 if half_clock => 8000,
            0x52 => 16000,
            0x77 => 11025,
            0x6d => 12000,
            0x3c => 22050,
            0x37 => 24000,
            0x29 => 32000,
            0x1e => 44100,
            _ => 48000,
        });
    }

    fn codec_muted(&self) -> bool {
        let required = CDCCR1_SW2ON | CDCCR1_EDAC;
        self.cdccr1 & required != required
            || self.cdccr1 & (CDCCR1_HPMUTE | CDCCR1_SUSPD | CDCCR1_RST) != 0
    }

    /// Codec sample rate selected by `CDCCR2.SMPR`.
    pub fn sample_rate(&self) -> u32 {
        if let Some(rate) = self.external_rate {
            return rate;
        }
        let index = ((self.cdccr2 >> CDCCR2_SMPR_SHIFT) & CDCCR2_SMPR_MASK) as usize;
        SAMPLE_RATES.get(index).copied().unwrap_or(48000)
    }

    fn output_bits(&self) -> u32 {
        if self.external_rate.is_some() {
            return 16;
        }
        let field = ((self.aiccr >> 19) & 7) as usize;
        SAMPLE_BITS.get(field).copied().unwrap_or(16)
    }

    fn tx_threshold(&self) -> usize {
        (((self.aicfr >> 8) & 0x0f) * 2) as usize
    }

    /// DMA request 24: TX FIFO at or below its threshold while TX DMA is on.
    pub fn tx_dma_requested(&self) -> bool {
        self.aiccr & AICCR_TDMS != 0 && self.tx_count <= self.tx_threshold()
    }

    /// Free entries in the TX FIFO.
    pub fn tx_free_slots(&self) -> usize {
        FIFO_DEPTH - self.tx_count
    }

    /// Status word as read from `AICSR`.
    pub fn status(&self) -> u32 {
        let mut status = self.status_flags;
        status |= (self.tx_count as u32) << 8;
        if self.tx_count <= self.tx_threshold() {
            status |= AICSR_TFS;
        }
        // The recording path is not modelled, so the RX FIFO stays empty and
        // never reaches its threshold; RFS therefore stays clear.
        status
    }

    /// Whether the AIC should assert interrupt 18.
    pub fn irq_level(&self) -> bool {
        let status = self.status();
        (status & AICSR_ROR != 0 && self.aiccr & AICCR_EROR != 0)
            || (status & AICSR_TUR != 0 && self.aiccr & AICCR_ETUR != 0)
            || (status & AICSR_RFS != 0 && self.aiccr & AICCR_ERFS != 0)
            || (status & AICSR_TFS != 0 && self.aiccr & AICCR_ETFS != 0)
    }

    /// Push one sample into the TX FIFO; returns false when it is full.
    fn tx_push(&mut self, sample: u32) -> bool {
        if self.tx_count >= FIFO_DEPTH {
            return false;
        }
        let tail = (self.tx_head + self.tx_count) % FIFO_DEPTH;
        self.tx_fifo[tail] = sample & 0x00ff_ffff;
        self.tx_count += 1;
        true
    }

    fn tx_pop(&mut self) -> Option<u32> {
        if self.tx_count == 0 {
            self.status_flags |= AICSR_TUR;
            self.underruns += 1;
            return None;
        }
        let sample = self.tx_fifo[self.tx_head];
        self.tx_head = (self.tx_head + 1) % FIFO_DEPTH;
        self.tx_count -= 1;
        Some(sample)
    }

    /// Bytes a DMA transfer may still push before the FIFO is full.
    pub fn tx_dma_capacity_bytes(&self, sample_bytes: usize) -> usize {
        self.tx_free_slots() * sample_bytes
    }

    /// Push `bytes` from RAM into the TX FIFO as `sample_bytes`-wide samples.
    /// Returns the number of bytes consumed.
    pub fn dma_write_tx(&mut self, bytes: &[u8], sample_bytes: usize) -> usize {
        let mut done = 0;
        while done + sample_bytes <= bytes.len() && self.tx_count < FIFO_DEPTH {
            let sample = match sample_bytes {
                1 => u32::from(bytes[done]),
                2 => u32::from(u16::from_le_bytes([bytes[done], bytes[done + 1]])),
                4 => {
                    u32::from_le_bytes([
                        bytes[done],
                        bytes[done + 1],
                        bytes[done + 2],
                        bytes[done + 3],
                    ]) & 0x00ff_ffff
                }
                _ => break,
            };
            if !self.tx_push(sample) {
                break;
            }
            done += sample_bytes;
        }
        self.tx_dma_samples += (done / sample_bytes) as u64;
        done
    }

    /// Advance the sample clock by `cycles` PCLK cycles. Returns true when
    /// the TX FIFO wants the DMA controller to refill it.
    pub fn advance(&mut self, cycles: u64) -> bool {
        if self.playing() {
            let rate = u64::from(self.sample_rate());
            let total = self.frame_accum + cycles * rate;
            let frames = total / u64::from(PCLK_HZ);
            self.frame_accum = total % u64::from(PCLK_HZ);
            for _ in 0..frames {
                self.produce_frame();
            }
        } else {
            self.frame_accum = 0;
        }
        self.tx_dma_requested()
    }

    /// PCLK cycles until the next sample leaves the FIFO.
    pub fn cycles_to_next_frame(&self) -> Option<u64> {
        if !self.playing() {
            return None;
        }
        let rate = u64::from(self.sample_rate());
        let remaining = u64::from(PCLK_HZ) - self.frame_accum;
        Some(remaining.div_ceil(rate).max(1))
    }

    fn produce_frame(&mut self) {
        let (left, right) = if self.aiccr & AICCR_M2S != 0 {
            let sample = self.next_sample(0);
            (sample, sample)
        } else {
            (self.next_sample(0), self.next_sample(1))
        };
        self.output_frames += 1;
        let mono = (i32::from(left) + i32::from(right)) / 2;
        let volume = 128 + (self.cdccr2 & CDCCR2_HPVOL_MASK) * 42;
        let scaled = if self.external_rate.is_some() {
            mono as i16
        } else if self.codec_muted() {
            0
        } else {
            (mono * volume as i32 / 255) as i16
        };
        self.batch.push(scaled);
        if self.batch.len() >= BATCH_FRAMES {
            self.flush_batch();
        }
    }

    fn next_sample(&mut self, channel: usize) -> i16 {
        if let Some(sample) = self.tx_pop() {
            self.last_tx_sample[channel] = sample;
            return self.to_s16(sample);
        }
        if self.aicfr & AICFR_LSMP != 0 {
            return self.to_s16(self.last_tx_sample[channel]);
        }
        0
    }

    fn to_s16(&self, sample: u32) -> i16 {
        let bits = self.output_bits();
        let mask = (1u32 << bits) - 1;
        let sign = 1u32 << (bits - 1);
        let mut sample = sample & mask;
        if self.aiccr & AICCR_ENDSW != 0 && bits == 16 {
            sample = ((sample & 0xff) << 8) | ((sample >> 8) & 0xff);
        }
        if self.aiccr & AICCR_ASVTSU != 0 {
            sample ^= sign;
        }
        let mut value = (sample ^ sign) as i32 - sign as i32;
        if bits > 16 {
            value >>= bits - 16;
        } else if bits < 16 {
            value <<= 16 - bits;
        }
        value as i16
    }

    fn flush_batch(&mut self) {
        if self.batch.is_empty() {
            return;
        }
        let rate = self.sample_rate();
        self.pcm.push(&self.batch, rate, 1);
        self.batch.clear();
    }

    /// Fill `out` with mono output samples at 44.1 kHz.
    pub fn mix(&mut self, out: &mut [f32]) {
        self.flush_batch();
        for sample in out.iter_mut() {
            let [left, right] = self.pcm.next_frame(crate::audio::AUDIO_SAMPLE_RATE);
            *sample = 0.5 * (left + right);
        }
    }

    /// Mono frames produced since reset.
    pub fn output_frames(&self) -> u64 {
        self.output_frames
    }

    /// Samples pushed into the TX FIFO by DMA since reset.
    pub fn tx_dma_samples(&self) -> u64 {
        self.tx_dma_samples
    }

    /// Frames popped from an empty TX FIFO since reset.
    pub fn underruns(&self) -> u64 {
        self.underruns
    }

    fn read_raw(&self, aligned: u32) -> u32 {
        match aligned {
            reg::AICFR => self.aicfr,
            reg::AICCR => self.aiccr,
            reg::ACCR1 => self.accr1,
            reg::ACCR2 => self.accr2,
            reg::I2SCR => self.i2scr,
            reg::AICSR => self.status(),
            reg::ACSR => self.acsr,
            reg::I2SSR => {
                if self.playing() {
                    I2SSR_BSY
                } else {
                    0
                }
            }
            reg::ACCAR => self.accar,
            reg::ACCDR => self.accdr,
            reg::ACSAR => self.acsar,
            reg::ACSDR => self.acsdr,
            reg::I2SDIV => self.i2sdiv,
            reg::CDCCR1 => self.cdccr1,
            reg::CDCCR2 => self.cdccr2,
            _ => 0,
        }
    }

    pub fn read(&mut self, offset: u32, size: u32) -> u32 {
        let aligned = offset & !3;
        let lane = (offset & 3) * 8;
        let raw = if aligned == reg::AICDR {
            // The recording FIFO is not modelled, so AICDR reads as zero.
            0
        } else {
            self.read_raw(aligned)
        };
        (raw >> lane) & super::msc::lane_mask(size)
    }

    pub fn write(&mut self, offset: u32, size: u32, value: u32) {
        let aligned = offset & !3;
        let lane = (offset & 3) * 8;
        let mask = super::msc::lane_mask(size) << lane;
        let merged = (self.read_raw(aligned) & !mask) | ((value << lane) & mask);
        match aligned {
            reg::AICFR => {
                self.aicfr = merged & AICFR_RW_MASK & !AICFR_RST;
                if merged & AICFR_RST != 0 {
                    self.soft_reset();
                }
            }
            reg::AICCR => {
                self.aiccr = merged & AICCR_RW_MASK & !AICCR_FLUSH;
                if merged & AICCR_FLUSH != 0 {
                    self.fifo_clear();
                }
            }
            reg::ACCR1 => self.accr1 = merged & ACCR1_RW_MASK,
            reg::ACCR2 => self.accr2 = merged & ACCR2_RW_MASK,
            reg::I2SCR => self.i2scr = merged & I2SCR_RW_MASK,
            reg::AICSR => self.status_flags &= merged | !AICSR_W0C_MASK,
            reg::ACSR => self.acsr &= merged,
            reg::ACCAR => self.accar = merged & 0x000f_ffff,
            reg::ACCDR => self.accdr = merged & 0x000f_ffff,
            reg::I2SDIV => self.i2sdiv = (merged & 0x0f) | 1,
            reg::AICDR => {
                self.tx_push(merged);
            }
            reg::CDCCR1 => {
                if self.aicfr & AICFR_ICDC != 0 {
                    self.cdccr1 = merged & CDCCR1_RW_MASK;
                }
            }
            reg::CDCCR2 if self.aicfr & AICFR_ICDC != 0 => {
                self.cdccr2 = merged & CDCCR2_RW_MASK;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start_mono(rate_index: u32) -> Aic {
        let mut aic = Aic::new();
        // Internal codec on, output enabled, 16-bit, mono-to-stereo, TX DMA.
        aic.write(reg::AICFR, 4, AICFR_ENB | AICFR_ICDC | 0x7800);
        // Unmute the headphone output: both codec enables set, no mute bits.
        aic.write(reg::CDCCR1, 4, CDCCR1_SW2ON | CDCCR1_EDAC);
        aic.write(
            reg::AICCR,
            4,
            AICCR_ERPL | AICCR_M2S | AICCR_TDMS | (1 << 19),
        );
        // Headphone volume 3, sample rate index in SMPR.
        aic.write(reg::CDCCR2, 4, (rate_index << 8) | 3);
        aic
    }

    #[test]
    fn playing_needs_enable_and_output_control() {
        let mut aic = Aic::new();
        assert!(!aic.playing());
        aic.write(reg::AICFR, 4, AICFR_ENB);
        assert!(!aic.playing(), "ERPL is clear");
        aic.write(reg::AICCR, 4, AICCR_ERPL);
        assert!(aic.playing());
        aic.write(reg::AICCR, 4, AICCR_ERPL | AICCR_ENLBF);
        assert!(!aic.playing(), "ENLBF mutes the output clock");
    }

    #[test]
    fn fifo_drains_at_the_codec_rate_and_reports_underruns() {
        let mut aic = start_mono(0); // 8000 Hz
        assert_eq!(aic.sample_rate(), 8000);
        for sample in [0x1000u32, 0x2000, 0x3000, 0x4000] {
            aic.write(reg::AICDR, 4, sample);
        }
        assert_eq!(aic.tx_free_slots(), FIFO_DEPTH - 4);
        // 4 samples at 8 kHz: 4 * 84M / 8000 = 42000 cycles.
        aic.advance(42_000);
        assert_eq!(aic.output_frames(), 4);
        assert_eq!(aic.underruns(), 0);
        assert_eq!(aic.tx_free_slots(), FIFO_DEPTH);
        // The next frame pops an empty FIFO and sets TUR.
        aic.advance(10_500);
        assert_eq!(aic.underruns(), 1);
        assert!(aic.status() & AICSR_TUR != 0);
    }

    #[test]
    fn dma_request_follows_the_tx_threshold() {
        let mut aic = start_mono(0);
        // AICFR reset value has TFTH = 8, threshold 16 samples.
        assert!(aic.tx_dma_requested(), "empty FIFO requests DMA");
        for _ in 0..FIFO_DEPTH {
            aic.write(reg::AICDR, 4, 0);
        }
        assert!(!aic.tx_dma_requested(), "full FIFO drops the request");
        assert_eq!(aic.tx_free_slots(), 0);
        // Drain below the threshold: 16 samples at 8 kHz.
        aic.advance(16 * 10_500);
        assert!(aic.tx_dma_requested());
    }

    #[test]
    fn dma_write_fills_the_fifo_with_16_bit_samples() {
        let mut aic = start_mono(0);
        let bytes: Vec<u8> = [0x3412u16, 0x7856, 0xbc9a, 0xf0de]
            .into_iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        let done = aic.dma_write_tx(&bytes, 2);
        assert_eq!(done, bytes.len());
        assert_eq!(aic.tx_free_slots(), FIFO_DEPTH - 4);
        assert_eq!(aic.tx_dma_samples(), 4);
    }

    #[test]
    fn output_matches_the_fifo_samples_and_respects_codec_mute() {
        let mut aic = start_mono(8); // 48000 Hz for a short test
        for sample in [0x4000u16, 0x4000, 0x4000, 0x4000] {
            aic.write(reg::AICDR, 4, u32::from(sample));
        }
        // 4 frames at 48 kHz = 7000 cycles.
        aic.advance(7000);
        assert_eq!(aic.output_frames(), 4);
        let mut out = [0.0f32; 256];
        aic.mix(&mut out);
        let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.01, "expected audible output, peak {peak}");
        // Codec mute (clear SW2ON) silences new frames.
        aic.write(reg::CDCCR1, 4, 0);
        for _ in 0..4 {
            aic.write(reg::AICDR, 4, 0x4000);
        }
        aic.advance(7000);
        let mut out = [0.0f32; 256];
        aic.mix(&mut out);
        assert!(out.iter().all(|&s| s == 0.0));
    }
}
