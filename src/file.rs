use crate::detector::AudioSource;

pub struct WavFileSource {
    samples: Vec<f32>,
    pos: usize,
    sample_rate: u32,
}

impl WavFileSource {
    pub fn open(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut reader = hound::WavReader::open(path)?;
        let spec = reader.spec();
        let raw: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Int => reader
                .samples::<i16>()
                .map(|s| s.map(|v| v as f32 / i16::MAX as f32))
                .collect::<Result<_, _>>()?,
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .collect::<Result<_, _>>()?,
        };
        let mono = if spec.channels == 2 {
            raw.chunks(2).map(|c| (c[0] + c[1]) / 2.0).collect()
        } else {
            raw
        };
        Ok(Self { samples: mono, pos: 0, sample_rate: spec.sample_rate })
    }
}

impl AudioSource for WavFileSource {
    fn sample_rate(&self) -> u32 { self.sample_rate }

    fn next_chunk(&mut self, size: usize) -> Option<Vec<f32>> {
        if self.pos >= self.samples.len() {
            return None;
        }
        let end = (self.pos + size).min(self.samples.len());
        let chunk = self.samples[self.pos..end].to_vec();
        self.pos = end;
        Some(chunk)
    }
}
