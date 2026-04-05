use crate::detector::AudioSource;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
    Arc,
};
use std::time::Duration;

pub struct MicSource {
    receiver: Receiver<Vec<f32>>,
    sample_rate: u32,
    running: Arc<AtomicBool>,
    _stream: Stream,
}

impl MicSource {
    pub fn open(running: Arc<AtomicBool>) -> Result<Self, Box<dyn std::error::Error>> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or("no default input device found")?;

        let supported = device.default_input_config()?;
        let sample_rate = supported.sample_rate().0;
        let channels = supported.channels() as usize;
        let config: cpal::StreamConfig = supported.clone().into();

        let (tx, rx) = mpsc::channel::<Vec<f32>>();

        let stream = match supported.sample_format() {
            SampleFormat::F32 => device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    let _ = tx.send(to_mono(data, channels));
                },
                audio_err,
                None,
            )?,
            SampleFormat::I16 => {
                device.build_input_stream(
                    &config,
                    move |data: &[i16], _| {
                        let f: Vec<f32> =
                            data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                        let _ = tx.send(to_mono(&f, channels));
                    },
                    audio_err,
                    None,
                )?
            }
            fmt => return Err(format!("unsupported sample format: {fmt:?}").into()),
        };

        stream.play()?;
        Ok(Self { receiver: rx, sample_rate, running, _stream: stream })
    }
}

impl AudioSource for MicSource {
    fn sample_rate(&self) -> u32 { self.sample_rate }

    fn next_chunk(&mut self, _size: usize) -> Option<Vec<f32>> {
        loop {
            if !self.running.load(Ordering::SeqCst) {
                return None;
            }
            match self.receiver.recv_timeout(Duration::from_millis(200)) {
                Ok(chunk) => return Some(chunk),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => return None,
            }
        }
    }
}

fn to_mono(data: &[f32], channels: usize) -> Vec<f32> {
    if channels == 1 {
        data.to_vec()
    } else {
        data.chunks(channels)
            .map(|c| c.iter().sum::<f32>() / channels as f32)
            .collect()
    }
}

fn audio_err(e: cpal::StreamError) {
    eprintln!("audio stream error: {e}");
}
