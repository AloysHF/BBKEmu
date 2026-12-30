//! Four-bit speech processor bus and indexed playback of decoded recordings.
use super::{PcmResampler, AUDIO_SAMPLE_RATE};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

pub(crate) struct Bank {
    file: File,
    entries: HashMap<Vec<u8>, (u64, usize)>,
    pcm: PcmResampler,
}

impl Bank {
    // Keep only the compressed lookup keys in RAM. Read PCM on demand.
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let mut input = BufReader::new(File::open(path)?);
        let size = input.get_ref().metadata()?.len();
        let mut header = [0; 12];
        input.read_exact(&mut header)?;
        let count = u32::from_le_bytes(header[8..].try_into().unwrap());
        if &header[..8] != b"BBKPCM01" || count > 150_000 {
            return Err(io::Error::other("invalid speech bank header"));
        }
        let mut entries = HashMap::new();
        let mut end = 0;
        for _ in 0..count {
            let mut fields = [0; 10];
            input.read_exact(&mut fields)?;
            let len = u16::from_le_bytes(fields[..2].try_into().unwrap()) as usize;
            let offset = u64::from(u32::from_le_bytes(fields[2..6].try_into().unwrap()));
            let bytes = u32::from_le_bytes(fields[6..].try_into().unwrap());
            if !(2..=1024).contains(&len)
                || bytes == 0
                || bytes > 176400
                || bytes % 2 != 0
                || offset < end
                || offset + u64::from(bytes) > size
            {
                return Err(io::Error::other("invalid speech record"));
            }
            end = offset + u64::from(bytes);
            let mut key = vec![0; len];
            input.read_exact(&mut key)?;
            entries.insert(key, (offset, bytes as usize));
        }
        let start = input.stream_position()?;
        if entries.values().any(|&(offset, _)| offset < start) {
            return Err(io::Error::other("speech samples overlap index"));
        }
        Ok(Self {
            file: input.into_inner(),
            entries,
            pcm: PcmResampler::new(),
        })
    }

    pub(crate) fn stop(&mut self) {
        self.pcm.clear();
    }

    fn play(&mut self, key: &[u8]) -> io::Result<()> {
        self.pcm.clear();
        if let Some(&(offset, bytes)) = self.entries.get(key) {
            self.file.seek(SeekFrom::Start(offset))?;
            let mut data = vec![0; bytes];
            self.file.read_exact(&mut data)?;
            let samples: Vec<_> = data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&pair| i16::from_le_bytes(pair))
                .collect();
            self.pcm.push(&samples, 11025, 1);
        }
        Ok(())
    }

    pub(crate) fn mix(&mut self, port: &mut SpeechPort, out: &mut [f32]) {
        if let Some(key) = port.take() {
            if let Err(error) = self.play(key) {
                log::warn!("Speech playback failed: {error}");
            }
        }
        for sample in out {
            *sample += self.pcm.next_frame(AUDIO_SAMPLE_RATE)[0];
        }
    }
}

#[derive(Default)]
pub(crate) struct SpeechPort {
    command: Option<u8>,
    parameters: u8,
    active: bool,
    complete: bool,
    high: Option<u8>,
    pending: Option<u8>,
    pub(crate) encoded: Vec<u8>,
}

impl SpeechPort {
    fn take(&mut self) -> Option<&[u8]> {
        std::mem::take(&mut self.complete).then_some(&self.encoded)
    }

    // PB0 is the strobe, PB1 selects reads. PB2 stays high during transfer.
    pub(crate) fn write(&mut self, old: u8, value: u8, data: u8) -> u8 {
        if old & 1 != 0 && value & 3 == 0 {
            self.receive(data & 0x1f);
        }
        (value & !0x14) | (u8::from(self.active) << 2)
    }

    fn receive(&mut self, data: u8) {
        if data & 0x10 == 0 {
            if self.parameters > 0 {
                self.parameters -= 1;
                if self.command.take() == Some(4) && data == 1 {
                    self.encoded.clear();
                    self.complete = false;
                    self.active = true;
                    self.pending = None;
                    self.high = None;
                }
            } else {
                self.command = Some(data);
                self.parameters = if data == 0x0a { 5 } else { 1 };
                // Each payload byte is followed by command A. An FF byte
                // inside the stream is valid and must survive this boundary.
                if data == 0x0a && self.active {
                    if let Some(byte) = self.pending.take() {
                        self.encoded.push(byte);
                    }
                }
            }
        } else if self.active {
            let nibble = data & 15;
            if let Some(high) = self.high.take() {
                let byte = (high << 4) | nibble;
                // The host pads the end with consecutive FF words.
                if (self.pending == Some(0xff) && byte == 0xff)
                    || self.encoded.len() >= u16::MAX as usize
                {
                    self.complete = true;
                    self.active = false;
                    self.pending = None;
                } else {
                    self.pending = Some(byte);
                }
            } else {
                self.high = Some(nibble);
            }
        }
    }
}

#[test]
fn speech_data_is_latched_once_per_write_strobe() {
    let mut port = SpeechPort::default();
    let mut pb = 3;
    for data in [
        4, 1, 0x1f, 0x1f, 10, 0, 0, 0, 0, 0, 0x12, 0x13, 10, 0, 0, 0, 0, 0,
    ] {
        for value in [1, 0, 0, 1, 3] {
            pb = port.write(pb, value, data);
        }
    }
    assert_eq!(pb & 4, 4);
    assert_eq!(port.encoded, [255, 0x23]);
    for _ in 0..4 {
        pb = port.write(pb, 0, 31);
        pb = port.write(pb, 1, 31);
    }
    assert_eq!(pb & 4, 0);
    assert_eq!(port.encoded, [255, 0x23]);
}

#[test]
fn playback_uses_the_complete_encoded_record_and_rejects_truncation() {
    let path = std::env::temp_dir().join(format!("bbkemu-speech-{}.pcm", std::process::id()));
    let mut data = b"BBKPCM01".to_vec();
    data.extend(1u32.to_le_bytes());
    data.extend(3u16.to_le_bytes());
    data.extend(25u32.to_le_bytes());
    data.extend(8u32.to_le_bytes());
    data.extend([1, 2, 3]);
    for sample in [16384i16, -16384, 8192, -8192] {
        data.extend(sample.to_le_bytes());
    }
    std::fs::write(&path, &data).unwrap();
    {
        let mut bank = Bank::open(&path).unwrap();
        let mut port = SpeechPort {
            encoded: vec![1, 2, 3],
            complete: true,
            ..Default::default()
        };
        let mut out = [0.; 8];
        bank.mix(&mut port, &mut out);
        assert_eq!(out[0], 0.5);
        assert_eq!(out[4], -0.5);
        port.encoded[2] = 4;
        port.complete = true;
        out.fill(0.);
        bank.mix(&mut port, &mut out);
        assert_eq!(out, [0.; 8]);
    }
    data.pop();
    std::fs::write(&path, data).unwrap();
    assert!(Bank::open(&path).is_err());
    std::fs::remove_file(path).unwrap();
}
