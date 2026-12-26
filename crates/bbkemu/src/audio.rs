//! Host audio output for the point-reading boards.
//!
//! The board hands over interleaved 16-bit PCM at the codec rate it was
//! programmed for (8 to 44.1 kHz, mono or stereo). This module queues that
//! stream and resamples it to whatever the default output device wants.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, Error, FromSample, OutputCallbackInfo, Sample, SampleFormat, SizedSample, Stream,
    StreamConfig,
};

/// Queue shared between the emulation thread (producer) and the audio callback
/// (consumer). Frames are stored as stereo pairs at the board's own rate.
struct Shared {
    frames: VecDeque<[f32; 2]>,
    source_rate: u32,
    source_channels: u8,
    /// Read position of the next output frame, in source frames from the front
    /// of the queue.
    position: f64,
}

impl Shared {
    fn reset(&mut self, rate: u32, channels: u8) {
        self.frames.clear();
        self.source_rate = rate;
        self.source_channels = channels;
        self.position = 0.0;
    }
}

/// A running output stream; dropping it stops playback.
pub struct AudioOutput {
    _stream: Stream,
    shared: Arc<Mutex<Shared>>,
}

impl AudioOutput {
    /// Open the default output device. Errors are reported as text so the
    /// caller can fall back to running silently.
    pub fn start() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "no output device".to_owned())?;
        let supported = device
            .default_output_config()
            .map_err(|error| error.to_string())?;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let shared = Arc::new(Mutex::new(Shared {
            frames: VecDeque::new(),
            source_rate: config.sample_rate,
            source_channels: 2,
            position: 0.0,
        }));
        let stream = match sample_format {
            SampleFormat::F32 => build::<f32>(&device, config, shared.clone())?,
            SampleFormat::F64 => build::<f64>(&device, config, shared.clone())?,
            SampleFormat::I16 => build::<i16>(&device, config, shared.clone())?,
            SampleFormat::I32 => build::<i32>(&device, config, shared.clone())?,
            SampleFormat::I8 => build::<i8>(&device, config, shared.clone())?,
            SampleFormat::U8 => build::<u8>(&device, config, shared.clone())?,
            SampleFormat::U16 => build::<u16>(&device, config, shared.clone())?,
            other => return Err(format!("unsupported sample format {other:?}")),
        };
        stream.play().map_err(|error| error.to_string())?;
        Ok(Self {
            _stream: stream,
            shared,
        })
    }

    /// Queue one chunk of interleaved 16-bit PCM at `rate` Hz with `channels`
    /// channels (1 = mono, 2 = stereo).
    pub fn push(&self, samples: &[i16], rate: u32, channels: u8) {
        if channels == 0 || samples.is_empty() || rate == 0 {
            return;
        }
        let Ok(mut shared) = self.shared.lock() else {
            return;
        };
        if shared.source_rate != rate || shared.source_channels != channels {
            shared.reset(rate, channels);
        }
        // Never queue more than about two seconds: if the device stops
        // draining, the emulator must not grow memory without bound.
        let limit = rate as usize * 2;
        for frame in samples.chunks(channels as usize) {
            if shared.frames.len() >= limit {
                break;
            }
            let left = frame[0] as f32 / 32768.0;
            let right = if channels >= 2 {
                frame[1] as f32 / 32768.0
            } else {
                left
            };
            shared.frames.push_back([left, right]);
        }
    }
}

fn build<T>(
    device: &Device,
    config: StreamConfig,
    shared: Arc<Mutex<Shared>>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let out_rate = config.sample_rate;
    let out_channels = config.channels as usize;
    let error_callback = |error: Error| log::warn!("Audio output error: {error}");
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &OutputCallbackInfo| {
                fill(data, out_channels, out_rate, &shared);
            },
            error_callback,
            None,
        )
        .map_err(|error| error.to_string())
}

/// Fill one device buffer with linearly interpolated samples from the queue.
fn fill<T>(data: &mut [T], out_channels: usize, out_rate: u32, shared: &Arc<Mutex<Shared>>)
where
    T: Sample + FromSample<f32>,
{
    let Ok(mut shared) = shared.try_lock() else {
        // The producer holds the lock for a very short time; dropping this
        // buffer to silence beats blocking the audio thread.
        for sample in data.iter_mut() {
            *sample = T::from_sample(0.0f32);
        }
        return;
    };
    let ratio = shared.source_rate as f64 / out_rate as f64;
    for frame in data.chunks_mut(out_channels) {
        while shared.position >= 1.0 && shared.frames.len() >= 2 {
            shared.frames.pop_front();
            shared.position -= 1.0;
        }
        let (left, right) = if shared.frames.is_empty() {
            shared.position = 0.0;
            (0.0f32, 0.0f32)
        } else {
            if shared.position > 1.0 {
                // Not enough look-ahead yet: hold the last frame.
                shared.position = 1.0;
            }
            let a = shared.frames[0];
            let b = shared.frames.get(1).copied().unwrap_or(a);
            let t = shared.position as f32;
            (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        };
        shared.position += ratio;
        for (index, sample) in frame.iter_mut().enumerate() {
            let value = match index {
                0 => left,
                1 => right,
                _ => 0.0,
            };
            *sample = T::from_sample(value.clamp(-1.0, 1.0));
        }
    }
}
