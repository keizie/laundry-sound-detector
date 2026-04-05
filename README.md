# laundry-sound-detector

Real-time sound event detector for LG washing machine completion chime, running on Ubuntu.

## Approach

Frequency-domain cross-correlation: load a reference chime once, then continuously match against live microphone input via sliding window.

```
[Detection - always-on]
Microphone → sliding window → cross-correlate(reference) → on_detected()
```

## Usage

```bash
cargo build --release

# Mic mode (always-on daemon)
./target/release/laundry-detector \
  --on-detect "notify-send 'Laundry done'" \
  --cooldown 60

# File mode (for testing)
./target/release/laundry-detector --input tests/test_exact.wav
```

## Options

| Flag | Default | Description |
|------|---------|-------------|
| `--reference` | `reference_melody.wav` | Reference chime WAV |
| `--input` | — | WAV file input instead of microphone |
| `--threshold` | `0.6` | Detection threshold (0.0–1.0) |
| `--cooldown` | `30` | Seconds to suppress re-detection |
| `--on-detect` | — | Shell command to run on detection |
| `--once` | — | Exit after first detection |

## Project Structure

```
laundry-sound-detector/
├── src/
│   ├── main.rs          # CLI entry point (clap)
│   ├── lib.rs           # Public module exports
│   ├── detector.rs      # Cross-correlation engine, AudioSource trait
│   ├── reference.rs     # Reference WAV loader
│   ├── file.rs          # WavFileSource (file-based AudioSource)
│   └── mic.rs           # MicSource (cpal-based AudioSource)
├── tests/
│   ├── detection_tests.rs
│   ├── test_exact.wav           # Reference copy — must detect
│   ├── test_chime_in_noise.wav  # Chime + white noise — must detect
│   ├── test_chime_padded.wav    # Silence + chime + silence — must detect
│   ├── test_silence.wav         # Silence only — must not detect
│   └── test_noise.wav           # White noise only — must not detect
├── reference_melody.wav # LG washing machine chime (reference audio)
├── Cargo.toml
└── AGENTS.md
```

## Constraints

- Ubuntu only
- No heavy ML/AI — pure signal processing
- Notification via `--on-detect` shell hook

## Dependencies

- `cpal` — microphone input
- `rustfft` — FFT computation
- `hound` — WAV file reading
- `clap` — CLI
