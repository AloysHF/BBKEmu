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
    pub fn start(t900: bool) -> Result<Self, String> {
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
            SampleFormat::F32 => build::<f32>(&device, config, receiver, t900)?,
            SampleFormat::F64 => build::<f64>(&device, config, receiver, t900)?,
            SampleFormat::I16 => build::<i16>(&device, config, receiver, t900)?,
            SampleFormat::I32 => build::<i32>(&device, config, receiver, t900)?,
            SampleFormat::I8 => build::<i8>(&device, config, receiver, t900)?,
            SampleFormat::U8 => build::<u8>(&device, config, receiver, t900)?,
            SampleFormat::U16 => build::<u16>(&device, config, receiver, t900)?,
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

fn queue_output(player: &mut PcmResampler, t900: bool, samples: &[i16], rate: u32, channels: u8) {
    // T900 lesson speech arrives in small mono blocks. Stereo animation
    // and video batches need more headroom for uneven decode times.
    let delay = if t900 && (rate, channels) == (22050, 1) {
        40
    } else {
        120
    };
    player.set_start_delay(delay);
    player.push(samples, rate, channels);
}

fn build<T>(
    device: &Device,
    config: StreamConfig,
    receiver: Receiver<Chunk>,
    t900: bool,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let out_rate = config.sample_rate;
    let out_channels = config.channels as usize;
    let mut player = PcmResampler::new();
    let error_callback = |error: Error| log::warn!("Audio output error: {error}");
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &OutputCallbackInfo| {
                while let Ok((samples, rate, channels)) = receiver.try_recv() {
                    queue_output(&mut player, t900, &samples, rate, channels);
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

/// Opt-in capture, open only during guest recording.
pub struct Microphone {
    _stream: Stream,
    receiver: Receiver<Vec<i16>>,
    rate: u32,
}

impl Microphone {
    pub fn start() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("no microphone")?;
        let supported = device.default_input_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let rate = config.sample_rate;
        let (tx, receiver) = sync_channel(8);
        let stream = match format {
            SampleFormat::F32 => capture::<f32>(&device, config, tx),
            SampleFormat::F64 => capture::<f64>(&device, config, tx),
            SampleFormat::I16 => capture::<i16>(&device, config, tx),
            SampleFormat::I32 => capture::<i32>(&device, config, tx),
            SampleFormat::U16 => capture::<u16>(&device, config, tx),
            SampleFormat::U8 => capture::<u8>(&device, config, tx),
            _ => return Err(format!("unsupported microphone format {format:?}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            _stream: stream,
            receiver,
            rate,
        })
    }

    pub fn drain(&self, machine: &mut bbkemu_core::Machine) {
        for chunk in self.receiver.try_iter() {
            machine.push_microphone(&chunk, self.rate);
        }
    }
}

fn capture<T: SizedSample>(
    device: &Device,
    config: StreamConfig,
    tx: SyncSender<Vec<i16>>,
) -> Result<Stream, cpal::Error>
where
    i16: FromSample<T>,
{
    let channels = config.channels as usize;
    device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let mono = data
                .chunks_exact(channels)
                .map(|frame| {
                    let sum: i32 = frame.iter().map(|&v| i32::from(i16::from_sample(v))).sum();
                    (sum / channels as i32) as i16
                })
                .collect();
            let _ = tx.try_send(mono);
        },
        |error| log::warn!("Microphone error: {error}"),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_starts_early_and_keeps_playing_across_dma_blocks() {
        for (t900, rate, channels, ms) in [
            (true, 22050, 1, 40),
            (true, 22050, 2, 120),
            (true, 44100, 2, 120),
            (false, 22050, 1, 120),
        ] {
            let mut player = PcmResampler::new();
            for tick in 0..ms / 10 + 10 {
                if tick % 2 == 0 {
                    queue_output(
                        &mut player,
                        t900,
                        &vec![8192; rate as usize / 50 * channels as usize],
                        rate,
                        channels,
                    );
                }
                let mut frames = [[0.; 2]; 480];
                player.pull(48000, &mut frames);
                if tick * 10 < ms {
                    assert!(frames.iter().all(|p| p[0] == 0.));
                } else {
                    assert!(frames[1..].iter().all(|p| p[0] == 0.25));
                }
            }
        }
    }
}
