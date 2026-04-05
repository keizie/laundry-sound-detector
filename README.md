# laundry-sound-detector

Real-time sound event detector for LG washing machine completion chime, running on Ubuntu.

## Approach

Audio fingerprinting (Dejavu-style): fingerprint a reference chime once, then continuously match against live microphone input.

```
[Setup - once]
reference_melody.wav → fingerprint → dejavu.db

[Detection - always-on]
Microphone → sliding window → match → on_detected()
```

## Usage

```bash
# Step 1: fingerprint the reference chime (once)
python setup.py

# Step 2: run the detector
python detect.py
```

## Constraints

- Ubuntu only
- No heavy ML/AI — pure signal processing
- < 100 lines of application code
- Notification out of scope for now (prints to stdout)

## Dependencies

- `numpy`, `scipy` — signal processing
- `pyaudio` — microphone input
- `yt-dlp` + `ffmpeg` — reference audio acquisition
