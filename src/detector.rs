use crate::reference::Reference;
use rustfft::{num_complex::Complex, FftPlanner};

pub trait AudioSource {
    fn sample_rate(&self) -> u32;
    /// Returns next chunk of mono f32 samples, or None if exhausted.
    fn next_chunk(&mut self, size: usize) -> Option<Vec<f32>>;
}

#[derive(Debug, PartialEq)]
pub enum DetectionResult {
    Detected { score: f32 },
    NotDetected,
}

pub struct Detector {
    ref_samples: Vec<f32>,
    ref_energy: f32,
    threshold: f32,
}

impl Detector {
    pub fn new(reference: Reference, threshold: f32) -> Self {
        let ref_energy = energy(&reference.samples);
        Self { ref_samples: reference.samples, ref_energy, threshold }
    }

    /// Single-pass match: collects all audio from source then matches.
    /// Used for file input and tests.
    pub fn run(&self, source: &mut dyn AudioSource) -> DetectionResult {
        let chunk_size = source.sample_rate() as usize;
        let mut input = Vec::new();
        while let Some(chunk) = source.next_chunk(chunk_size) {
            input.extend_from_slice(&chunk);
        }
        self.match_against(&input)
    }

    /// Continuous streaming match with cooldown. Runs until source is exhausted
    /// or `once` triggers an early return after the first detection.
    pub fn run_continuous(
        &self,
        source: &mut dyn AudioSource,
        cooldown_secs: u64,
        on_detected: &dyn Fn(f32),
        once: bool,
    ) {
        let ref_len = self.ref_samples.len();
        let hop = source.sample_rate() as usize / 2; // 0.5s hop
        let mut buf: Vec<f32> = Vec::new();
        let mut last_detected: Option<std::time::Instant> = None;

        while let Some(chunk) = source.next_chunk(hop) {
            if chunk.is_empty() {
                continue;
            }
            buf.extend_from_slice(&chunk);

            if buf.len() < ref_len {
                continue;
            }

            let in_cooldown = last_detected
                .map(|t| t.elapsed().as_secs() < cooldown_secs)
                .unwrap_or(false);

            if !in_cooldown {
                // Check last ref_len + hop samples to catch the chime at any alignment
                let start = buf.len().saturating_sub(ref_len + hop);
                if let DetectionResult::Detected { score } = self.match_against(&buf[start..]) {
                    on_detected(score);
                    last_detected = Some(std::time::Instant::now());
                    if once {
                        return;
                    }
                }
            }

            // Keep buffer bounded: retain last ref_len + hop samples
            let keep = ref_len + hop;
            if buf.len() > keep {
                let trim = buf.len() - keep;
                buf.drain(0..trim);
            }
        }
    }

    fn match_against(&self, input: &[f32]) -> DetectionResult {
        let ref_len = self.ref_samples.len();
        if input.len() < ref_len {
            return DetectionResult::NotDetected;
        }

        let fft_size = next_pow2(input.len() + ref_len);
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);
        let ifft = planner.plan_fft_inverse(fft_size);

        let mut ref_buf = to_complex_padded(&self.ref_samples, fft_size);
        let mut inp_buf = to_complex_padded(input, fft_size);

        fft.process(&mut ref_buf);
        fft.process(&mut inp_buf);

        // Cross-correlation: conj(Ref) * Input
        let mut xcorr: Vec<Complex<f32>> = ref_buf.iter().zip(&inp_buf)
            .map(|(r, w)| r.conj() * w)
            .collect();

        ifft.process(&mut xcorr);

        // Prefix sum of squares for local energy normalization at each lag
        let mut prefix_sq = vec![0.0_f32; input.len() + 1];
        for i in 0..input.len() {
            prefix_sq[i + 1] = prefix_sq[i] + input[i] * input[i];
        }

        let valid_lags = input.len() - ref_len + 1;
        let mut best_score = 0.0_f32;

        for lag in 0..valid_lags {
            let raw = xcorr[lag].re;
            let local_sq = prefix_sq[lag + ref_len] - prefix_sq[lag];
            let local_energy = local_sq.sqrt();
            let norm = self.ref_energy * local_energy * fft_size as f32;
            if norm > 0.0 {
                let score = (raw / norm).abs();
                if score > best_score {
                    best_score = score;
                }
            }
        }

        if best_score >= self.threshold {
            DetectionResult::Detected { score: best_score }
        } else {
            DetectionResult::NotDetected
        }
    }
}

fn energy(samples: &[f32]) -> f32 {
    samples.iter().map(|x| x * x).sum::<f32>().sqrt()
}

fn to_complex_padded(samples: &[f32], size: usize) -> Vec<Complex<f32>> {
    samples
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .chain(std::iter::repeat(Complex::new(0.0, 0.0)))
        .take(size)
        .collect()
}

fn next_pow2(n: usize) -> usize {
    let mut p = 1;
    while p < n {
        p <<= 1;
    }
    p
}
