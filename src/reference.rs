use std::path::Path;

pub struct Reference {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

pub fn load_reference(path: impl AsRef<Path>) -> Result<Reference, Box<dyn std::error::Error>> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    let samples = match spec.sample_format {
        hound::SampleFormat::Int => reader
            .samples::<i16>()
            .map(|s| s.map(|v| v as f32 / i16::MAX as f32))
            .collect::<Result<Vec<_>, _>>()?,
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<Vec<_>, _>>()?,
    };
    let mono = if spec.channels == 2 {
        samples.chunks(2).map(|c| (c[0] + c[1]) / 2.0).collect()
    } else {
        samples
    };
    Ok(Reference { samples: mono, sample_rate: spec.sample_rate })
}
