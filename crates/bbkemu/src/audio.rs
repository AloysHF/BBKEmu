//! Host audio output for the point-reading boards.
//!
//! The board hands over interleaved 16-bit PCM at the codec rate it was
//! programmed for (8 to 44.1 kHz, mono or stereo). This module queues that
//! stream and resamples it to whatever the default output device wants.

use std::sync::mpsc::{sync_channel, Receiver, SyncSender};

use bbkemu_core::audio::PcmResampler;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, Error, FromSample, OutputCallbackInfo, Sample, SampleFormat, SizedSample, Stream,
    StreamConfig,
};

type Chunk = (Vec<i16>, u32, u8);

/// A running output stream; dropping it stops playback.
pub struct AudioOutput {
    _stream: Stream,
    sender: SyncSender<Chunk>,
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
        // Keep the callback independent of the emulation thread. A producer
        // lock collision must never silence a whole device buffer.
        let (sender, receiver) = sync_channel(8);
        let stream = match sample_format {
            SampleFormat::F32 => build::<f32>(&device, config, receiver)?,
            SampleFormat::F64 => build::<f64>(&device, config, receiver)?,
            SampleFormat::I16 => build::<i16>(&device, config, receiver)?,
            SampleFormat::I32 => build::<i32>(&device, config, receiver)?,
            SampleFormat::I8 => build::<i8>(&device, config, receiver)?,
            SampleFormat::U8 => build::<u8>(&device, config, receiver)?,
            SampleFormat::U16 => build::<u16>(&device, config, receiver)?,
            other => return Err(format!("unsupported sample format {other:?}")),
        };
        stream.play().map_err(|error| error.to_string())?;
        Ok(Self {
            _stream: stream,
            sender,
        })
    }

    /// Queue one chunk of interleaved 16-bit PCM at `rate` Hz with `channels`
    /// channels (1 = mono, 2 = stereo).
    pub fn push(&self, samples: &[i16], rate: u32, channels: u8) {
        if channels == 0 || samples.is_empty() || rate == 0 {
            return;
        }
        let _ = self.sender.try_send((samples.to_vec(), rate, channels));
    }
}

fn build<T>(
    device: &Device,
    config: StreamConfig,
    receiver: Receiver<Chunk>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let out_rate = config.sample_rate;
    let out_channels = config.channels as usize;
    let mut player = PcmResampler::with_delay(120);
    let error_callback = |error: Error| log::warn!("Audio output error: {error}");
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &OutputCallbackInfo| {
                while let Ok((samples, rate, channels)) = receiver.try_recv() {
                    player.push(&samples, rate, channels);
                }
                fill(data, out_channels, out_rate, &mut player);
            },
            error_callback,
            None,
        )
        .map_err(|error| error.to_string())
}

/// Fill one device buffer with linearly interpolated samples from the queue.
fn fill<T>(data: &mut [T], out_channels: usize, out_rate: u32, player: &mut PcmResampler)
where
    T: Sample + FromSample<f32>,
{
    for frame in data.chunks_mut(out_channels) {
        let [left, right] = player.next_frame(out_rate);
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
