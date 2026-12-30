//! Audio decoder port of the S1C33 dictionary boards.
//!
//! The 6988, 9288, 9288S and 9288T firmware talks to an external audio
//! decoder through a 16-bit parallel port at `0x003a0000`:
//!
//! ```text
//! +0x00  DATA_IN   SCI read data
//! +0x02  DATA_OUT  SCI command/data or compressed stream byte
//! +0x04  CONTROL
//! +0x08  CONFIG
//! +0x0a  STATUS    bit 2 read ready, bit 4 write ready
//! ```
//!
//! The board latch at `0x00300020` selects the target: bits 0 and 1 are
//! active-low chip selects, so `0x05` (bit 0 high, bit 1 low) reaches the SCI
//! control port and `0x06` (bit 0 low, bit 1 high) reaches the stream port.
//!
//! Before a clip the firmware sends a VS1003-style SCI sequence (volume,
//! mode, clock), then streams a RIFF/WAVE PCM file. The tested 9288 V1.5
//! firmware sends 8 kHz mono 16-bit PCM with zeroed RIFF sizes. The stream
//! is decoded into interleaved PCM and handed to the shared resampler, which
//! paces the guest through the status register and the DREQ line on P0.3.

use crate::audio::PcmResampler;

const DATA_IN: usize = 0x00;
const DATA_IN_HI: usize = 0x01;
const DATA_OUT: usize = 0x02;
const DATA_OUT_HI: usize = 0x03;
const CONTROL: usize = 0x04;
const CONTROL_HI: usize = 0x05;
const CONFIG: usize = 0x08;
const CONFIG_HI: usize = 0x09;
const STATUS: usize = 0x0a;
const STATUS_HI: usize = 0x0b;
const PORT_LAST: usize = 0x0b;

/// STATUS bits the firmware waits for before writing a byte.
const READ_READY: u8 = 0x04;
const WRITE_READY: u8 = 0x10;

const SCI_WRITE: u8 = 0x02;
const SCI_READ: u8 = 0x03;

const SCI_MODE: usize = 0x00;
const SCI_STATUS: usize = 0x01;
const SCI_DECODE_TIME: usize = 0x04;
const SCI_AUDATA: usize = 0x05;
const SCI_VOL: usize = 0x0b;

const SCI_MODE_RESET: u16 = 0x0004;
const SCI_MODE_SDINEW: u16 = 0x0800;
const SCI_AUDATA_DEFAULT: u16 = 0xac45;

/// Source frames kept queued before the port reports busy. A quarter second
/// absorbs the firmware's block writes without adding noticeable latency.
const HIGH_WATER_FRAMES: usize = 2000;

/// Bytes accumulated per PCM sample batch before pushing to the resampler.
const BATCH_SAMPLES: usize = 128;

/// The 16-bit audio decoder port.
pub struct AudioPort {
    regs: [u8; 16],
    control: u16,
    config: u16,
    sci_regs: [u16; 16],
    sci_command: u8,
    sci_register: u8,
    sci_phase: u8,
    sci_read_data: [u8; 2],
    sci_read_pos: u8,
    left_gain: f32,
    right_gain: f32,
    pcm: PcmResampler,
    /// Interleaved 16-bit samples waiting for a batch push.
    batch: Vec<i16>,
    /// Parsed WAV stream state.
    stream: WavStream,
    /// Source frames pushed since the last decoder reset (DECODE_TIME).
    reset_frames: u64,
    /// Source frames pushed since power-on, unaffected by decoder resets.
    total_frames: u64,
    decoded_rate: u32,
}

impl Default for AudioPort {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPort {
    pub fn new() -> Self {
        let mut sci_regs = [0u16; 16];
        sci_regs[SCI_MODE] = SCI_MODE_SDINEW;
        sci_regs[SCI_AUDATA] = SCI_AUDATA_DEFAULT;
        Self {
            regs: [0; 16],
            control: 0,
            config: 0,
            sci_regs,
            sci_command: 0,
            sci_register: 0,
            sci_phase: 0,
            sci_read_data: [0; 2],
            sci_read_pos: 0,
            left_gain: 1.0,
            right_gain: 1.0,
            pcm: PcmResampler::new(),
            batch: Vec::with_capacity(BATCH_SAMPLES * 2),
            stream: WavStream::default(),
            reset_frames: 0,
            total_frames: 0,
            decoded_rate: 0,
        }
    }

    /// True while the output queue can take another block from the guest.
    pub fn ready(&self) -> bool {
        self.buffered_frames() < HIGH_WATER_FRAMES
    }

    /// Source frames queued in the resampler plus the partial batch.
    fn buffered_frames(&self) -> usize {
        let channels = self.stream.format().channels.max(1) as usize;
        self.pcm.queued_frames() + self.batch.len() / channels
    }

    /// Chip select from the board latch: `0x05` reaches SCI, `0x06` the
    /// stream port, and `0x07` neither.
    fn select_kind(select: u8) -> Select {
        if select & 0x01 == 0 && select & 0x02 != 0 {
            Select::Stream
        } else if select & 0x01 != 0 && select & 0x02 == 0 {
            Select::Sci
        } else {
            Select::None
        }
    }

    /// Drop a partial SCI transaction when the control chip select changes.
    pub fn select_changed(&mut self, old: u8, new: u8) {
        if matches!(Self::select_kind(old), Select::Sci)
            != matches!(Self::select_kind(new), Select::Sci)
        {
            self.sci_command = 0;
            self.sci_register = 0;
            self.sci_phase = 0;
            self.sci_read_pos = 0;
        }
    }

    /// Byte written to DATA_OUT while `select` names the active target.
    pub fn write_data_out(&mut self, select: u8, value: u8) {
        match Self::select_kind(select) {
            Select::Sci => self.sci_write(value),
            Select::Stream => self.stream_byte(value),
            Select::None => {}
        }
    }

    /// Read a byte from the 16-bit register window (`0x3a0000..=0x3a000b`).
    pub fn read(&mut self, offset: usize) -> u8 {
        match offset {
            DATA_IN => {
                if self.sci_command == SCI_READ && self.sci_read_pos < 2 {
                    let value = self.sci_read_data[self.sci_read_pos as usize];
                    self.sci_read_pos += 1;
                    value
                } else {
                    0xff
                }
            }
            DATA_IN_HI => {
                if self.sci_command == SCI_READ {
                    self.sci_read_data[1]
                } else {
                    0xff
                }
            }
            DATA_OUT => self.regs[DATA_OUT],
            DATA_OUT_HI => self.regs[DATA_OUT_HI],
            CONTROL => self.control as u8,
            CONTROL_HI => (self.control >> 8) as u8,
            CONFIG => self.config as u8,
            CONFIG_HI => (self.config >> 8) as u8,
            STATUS => {
                if self.ready() {
                    READ_READY | WRITE_READY
                } else {
                    0
                }
            }
            STATUS_HI => 0,
            other if other <= PORT_LAST => self.regs[other],
            _ => 0,
        }
    }

    /// Write a byte to the 16-bit register window.
    pub fn write(&mut self, offset: usize, value: u8) {
        match offset {
            DATA_IN | DATA_IN_HI => {}
            DATA_OUT => self.regs[DATA_OUT] = value,
            DATA_OUT_HI => self.regs[DATA_OUT_HI] = value,
            CONTROL => self.control = (self.control & 0xff00) | u16::from(value),
            CONTROL_HI => self.control = (self.control & 0x00ff) | (u16::from(value) << 8),
            CONFIG => self.config = (self.config & 0xff00) | u16::from(value),
            CONFIG_HI => self.config = (self.config & 0x00ff) | (u16::from(value) << 8),
            STATUS => {}
            other if other <= PORT_LAST => self.regs[other] = value,
            _ => {}
        }
    }

    /// Fill `out` with mono output samples at [`crate::audio::AUDIO_SAMPLE_RATE`].
    pub fn mix(&mut self, out: &mut [f32]) {
        self.flush_batch();
        for sample in out.iter_mut() {
            let [left, right] = self.pcm.next_frame(crate::audio::AUDIO_SAMPLE_RATE);
            *sample = 0.5 * (left + right);
        }
    }

    /// Number of source frames decoded since power-on.
    pub fn decoded_frames(&self) -> u64 {
        self.total_frames
    }

    fn sci_write(&mut self, value: u8) {
        match self.sci_phase {
            0 => {
                if value == SCI_WRITE || value == SCI_READ {
                    self.sci_command = value;
                    self.sci_phase = 1;
                }
            }
            1 => {
                self.sci_register = value & 0x0f;
                if self.sci_command == SCI_READ {
                    let reg = self.sci_read_register(self.sci_register);
                    self.sci_read_data = [(reg >> 8) as u8, reg as u8];
                    self.sci_read_pos = 0;
                    self.sci_phase = 0;
                } else {
                    self.sci_phase = 2;
                }
            }
            2 => {
                self.sci_read_data[0] = value;
                self.sci_phase = 3;
            }
            3 => {
                let reg = (u16::from(self.sci_read_data[0]) << 8) | u16::from(value);
                self.sci_write_register(self.sci_register, reg);
                self.sci_phase = 0;
            }
            _ => {}
        }
    }

    fn sci_read_register(&self, reg: u8) -> u16 {
        match usize::from(reg & 0x0f) {
            // SS_VER is read-only. The 6988 polls for VS1003 before streaming.
            SCI_STATUS => (self.sci_regs[SCI_STATUS] & !0x70) | 0x30,
            SCI_DECODE_TIME => {
                if self.decoded_rate == 0 {
                    0
                } else {
                    (self.reset_frames / u64::from(self.decoded_rate)).min(u64::from(u16::MAX))
                        as u16
                }
            }
            SCI_AUDATA => {
                if self.sci_regs[SCI_AUDATA] == 0 {
                    SCI_AUDATA_DEFAULT
                } else {
                    self.sci_regs[SCI_AUDATA]
                }
            }
            _ => self.sci_regs[usize::from(reg & 0x0f)],
        }
    }

    fn sci_write_register(&mut self, reg: u8, value: u16) {
        let reg = usize::from(reg & 0x0f);
        match reg {
            SCI_MODE => {
                if value & SCI_MODE_RESET != 0 {
                    self.reset_decoder();
                }
                self.sci_regs[reg] = value & !SCI_MODE_RESET;
            }
            SCI_VOL => {
                self.sci_regs[reg] = value;
                self.left_gain = volume_gain((value >> 8) as u8);
                self.right_gain = volume_gain(value as u8);
            }
            _ => self.sci_regs[reg] = value,
        }
    }

    fn reset_decoder(&mut self) {
        self.batch.clear();
        self.pcm.clear();
        self.stream.reset();
        self.reset_frames = 0;
        self.decoded_rate = 0;
    }

    fn stream_byte(&mut self, value: u8) {
        if self.stream.push(value).is_some() {
            self.decoded_rate = self.stream.format().sample_rate;
        }
        if let Some(frame) = self.stream.take_sample() {
            let format = self.stream.format();
            self.batch.push(self.scale(frame[0], self.left_gain));
            if format.channels >= 2 {
                self.batch.push(self.scale(frame[1], self.right_gain));
            }
            if self.batch.len() >= BATCH_SAMPLES * format.channels as usize {
                self.flush_batch();
            }
        }
    }

    fn scale(&self, sample: i16, gain: f32) -> i16 {
        if gain >= 1.0 {
            sample
        } else {
            (f32::from(sample) * gain) as i16
        }
    }

    fn flush_batch(&mut self) {
        let format = self.stream.format();
        if format.sample_rate == 0 || format.channels == 0 || self.batch.is_empty() {
            self.batch.clear();
            return;
        }
        let frames = (self.batch.len() / format.channels as usize) as u64;
        self.reset_frames += frames;
        self.total_frames += frames;
        self.pcm
            .push(&self.batch, format.sample_rate, format.channels);
        self.batch.clear();
    }
}

fn volume_gain(volume: u8) -> f32 {
    // VS1003 volume steps are 0.5 dB, with 0xFE the quietest setting and
    // 0xFF mute.
    if volume >= 0xfe {
        0.0
    } else {
        10f32.powf(-(f32::from(volume) * 0.5) / 20.0)
    }
}

enum Select {
    None,
    Sci,
    Stream,
}

/// Decoded PCM format from a RIFF/WAVE header.
#[derive(Clone, Copy, Default, Debug)]
pub struct PcmFormat {
    pub channels: u8,
    pub sample_rate: u32,
    pub bits: u8,
}

/// Streaming RIFF/WAVE parser that turns PCM bytes into samples.
#[derive(Default)]
struct WavStream {
    state: WavState,
    format: PcmFormat,
    /// Unconsumed bytes of the current chunk header or header search.
    buf: Vec<u8>,
    /// Bytes remaining in the current data chunk (`usize::MAX` for streaming).
    data_remaining: usize,
    /// Partial PCM frame bytes.
    frame_bytes: Vec<u8>,
    /// Ready samples, interleaved.
    samples: Vec<i16>,
    /// Index of the next unconsumed sample.
    sample_head: usize,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum WavState {
    #[default]
    Search,
    Header,
    Chunks,
    Data,
    Unsupported,
}

impl WavStream {
    fn reset(&mut self) {
        self.state = WavState::Search;
        self.format = PcmFormat::default();
        self.buf.clear();
        self.data_remaining = 0;
        self.frame_bytes.clear();
        self.samples.clear();
        self.sample_head = 0;
    }

    fn format(&self) -> PcmFormat {
        self.format
    }

    /// Feed one stream byte; returns the active format once a data chunk
    /// starts.
    fn push(&mut self, value: u8) -> Option<PcmFormat> {
        match self.state {
            WavState::Search => {
                self.buf.push(value);
                // Keep only the tail that could still be the start of "RIFF".
                if self.buf.len() > 4 {
                    let drain = self.buf.len() - 4;
                    self.buf.drain(..drain);
                }
                if self.buf.len() == 4 && &self.buf[..] == b"RIFF" {
                    self.buf.clear();
                    self.state = WavState::Header;
                }
                None
            }
            WavState::Header => {
                // Remaining 8 bytes after "RIFF": file size and "WAVE".
                self.buf.push(value);
                if self.buf.len() < 8 {
                    return None;
                }
                if &self.buf[4..8] != b"WAVE" {
                    self.buf.clear();
                    self.state = WavState::Search;
                    return None;
                }
                self.buf.drain(..8);
                self.state = WavState::Chunks;
                self.parse_chunks()
            }
            WavState::Chunks => {
                self.buf.push(value);
                self.parse_chunks()
            }
            WavState::Data => {
                self.feed_pcm(value);
                None
            }
            WavState::Unsupported => None,
        }
    }

    /// Parse the chunks that follow the validated RIFF/WAVE header.
    fn parse_chunks(&mut self) -> Option<PcmFormat> {
        loop {
            if self.buf.len() < 8 {
                return None;
            }
            let id = [self.buf[0], self.buf[1], self.buf[2], self.buf[3]];
            let size =
                u32::from_le_bytes([self.buf[4], self.buf[5], self.buf[6], self.buf[7]]) as usize;
            let padded = size + (size & 1);
            match &id {
                b"fmt " => {
                    if !(16..=4096).contains(&size) {
                        self.state = WavState::Unsupported;
                        self.buf.clear();
                        return None;
                    }
                    if self.buf.len() < 8 + padded {
                        return None;
                    }
                    let body = &self.buf[8..8 + size];
                    let audio_format = u16::from_le_bytes([body[0], body[1]]);
                    let channels = u16::from_le_bytes([body[2], body[3]]);
                    let sample_rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
                    let bits = u16::from_le_bytes([body[14], body[15]]);
                    if audio_format != 1
                        || !(1..=2).contains(&channels)
                        || !(bits == 8 || bits == 16)
                        || sample_rate == 0
                    {
                        self.state = WavState::Unsupported;
                        self.buf.clear();
                        return None;
                    }
                    self.format = PcmFormat {
                        channels: channels as u8,
                        sample_rate,
                        bits: bits as u8,
                    };
                    self.buf.drain(..8 + padded);
                }
                b"data" => {
                    if self.format.channels == 0 {
                        self.state = WavState::Unsupported;
                        self.buf.clear();
                        return None;
                    }
                    self.buf.drain(..8);
                    self.data_remaining = if size == 0 { usize::MAX } else { size };
                    self.state = WavState::Data;
                    return Some(self.format);
                }
                _ => {
                    if size > (1 << 20) {
                        self.state = WavState::Unsupported;
                        self.buf.clear();
                        return None;
                    }
                    if self.buf.len() < 8 + padded {
                        return None;
                    }
                    self.buf.drain(..8 + padded);
                }
            }
        }
    }

    fn feed_pcm(&mut self, value: u8) {
        self.frame_bytes.push(value);
        let frame_len = self.format.channels as usize * (self.format.bits as usize / 8);
        if self.frame_bytes.len() < frame_len {
            return;
        }
        for chunk in self.frame_bytes.chunks_exact(self.format.bits as usize / 8) {
            let sample = if self.format.bits == 16 {
                i16::from_le_bytes([chunk[0], chunk[1]])
            } else {
                (i16::from(chunk[0]) - 128) << 8
            };
            self.samples.push(sample);
        }
        self.frame_bytes.clear();
        if self.data_remaining != usize::MAX {
            self.data_remaining = self.data_remaining.saturating_sub(frame_len);
            if self.data_remaining == 0 {
                self.state = WavState::Chunks;
            }
        }
    }

    fn take_sample(&mut self) -> Option<[i16; 2]> {
        let channels = self.format.channels as usize;
        if channels == 0 || self.samples.len() - self.sample_head < channels {
            return None;
        }
        let head = self.sample_head;
        let sample = if channels >= 2 {
            [self.samples[head], self.samples[head + 1]]
        } else {
            let mono = self.samples[head];
            [mono, mono]
        };
        self.sample_head += channels;
        if self.sample_head >= 1024 {
            self.samples.drain(..self.sample_head);
            self.sample_head = 0;
        }
        Some(sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav_header(channels: u16, rate: u32, bits: u16, data_size: u32) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        let block = channels * bits / 8;
        out.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
        out.extend_from_slice(&block.to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_size.to_le_bytes());
        out
    }

    #[test]
    fn decodes_a_streamed_wav_with_leading_junk() {
        let mut port = AudioPort::new();
        // The tested firmware sends a few zero bytes before the RIFF header.
        for _ in 0..7 {
            port.write_data_out(0x06, 0);
        }
        for byte in wav_header(1, 8000, 16, 0) {
            port.write_data_out(0x06, byte);
        }
        // Four 8 kHz frames at +0.5.
        for _ in 0..4 {
            for byte in 16384i16.to_le_bytes() {
                port.write_data_out(0x06, byte);
            }
        }
        assert_eq!(port.decoded_frames(), 0);
        let mut out = [0.0f32; 400];
        port.mix(&mut out);
        assert!(out[..20].iter().all(|&s| (s - 0.5).abs() < 0.01));
        assert!(out[40..].iter().all(|&s| s == 0.0));
        assert_eq!(port.decoded_frames(), 4);
    }

    #[test]
    fn sci_status_reports_the_decoder_version() {
        let mut port = AudioPort::new();
        for byte in [SCI_READ, 1] {
            port.write_data_out(0x05, byte);
        }
        assert_eq!(port.read(DATA_IN), 0);
        assert_eq!(port.read(DATA_IN) & 0x70, 0x30);
    }

    #[test]
    fn sci_writes_select_stream_and_set_volume() {
        let mut port = AudioPort::new();
        for byte in [0x02, 0x0b, 0x36, 0x36] {
            port.write_data_out(0x05, byte);
        }
        // 0x36 is -27 dB.
        assert!((port.left_gain - 10f32.powf(-27.0 / 20.0)).abs() < 1e-4);
        // Mute then unmute.
        for byte in [0x02, 0x0b, 0xff, 0xff] {
            port.write_data_out(0x05, byte);
        }
        assert_eq!(port.left_gain, 0.0);
        for byte in [0x02, 0x0b, 0x00, 0x00] {
            port.write_data_out(0x05, byte);
        }
        assert_eq!(port.left_gain, 1.0);
    }

    #[test]
    fn status_reports_ready_until_the_queue_fills() {
        let mut port = AudioPort::new();
        assert_eq!(port.read(STATUS), READ_READY | WRITE_READY);
        for byte in wav_header(1, 8000, 16, 0) {
            port.write_data_out(0x06, byte);
        }
        // Push more than the high-water mark without draining.
        for i in 0..(HIGH_WATER_FRAMES as i32 + 16) {
            for byte in ((i % 1000) as i16).to_le_bytes() {
                port.write_data_out(0x06, byte);
            }
        }
        assert_eq!(port.read(STATUS), 0);
        let mut out = [0.0f32; 4096];
        port.mix(&mut out);
        assert_ne!(port.read(STATUS), 0);
    }

    #[test]
    fn select_change_resets_a_partial_sci_transaction() {
        let mut port = AudioPort::new();
        port.select_changed(0x05, 0x06);
        port.write_data_out(0x05, 0x02);
        port.select_changed(0x05, 0x06);
        port.write_data_out(0x05, 0x0b);
        // The register byte alone must not complete a command.
        assert_eq!(port.sci_phase, 0);
    }
}
