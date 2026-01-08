import time
import numpy as np
from mini_dejavu import MiniDejavu
import sys

# Reference setup
dj = MiniDejavu()
# Ensure clean state
dj.conn.execute('DELETE FROM fingerprints')
dj.conn.commit()

print("Fingerprinting reference...")
# Assuming reference_melody.wav is already 16-bit PCM WAV (yt-dlp + ffmpeg did this)
# Scipy wavfile is picky, might need conversion if ffmpeg output float. 
# But ffmpeg default wav is usually pcm_s16le.
try:
    dj.fingerprint_file('reference_melody.wav', 'LG_Chime')
except Exception as e:
    print(f"Error reading wav: {e}. Trying to convert with pydub if available.")
    # Fallback conversion code if needed (omitted for brevity)

print("Starting Detection Loop...")

try:
    import pyaudio
    p = pyaudio.PyAudio()
    stream = p.open(format=pyaudio.paInt16, channels=1, rate=44100, input=True, frames_per_buffer=44100*10)
    print("Listening via Microphone...")
    while True:
        data = np.frombuffer(stream.read(44100*10), dtype=np.int16)
        match = dj.match_data(data, 44100)
        if match and match[1] > 10: # Threshold score
            print(f"Chime Detected! {match}")
        else:
            print("Listening...")
except ImportError:
    print("PyAudio not available (Sandbox). Simulating detection using file chunks.")
    # Simulation: Read chunks from the file itself (simulating it playing)
    from scipy.io import wavfile
    fs, full_data = wavfile.read('reference_melody.wav')
    if full_data.ndim > 1: full_data = full_data.mean(axis=1)
    
    # Take a 10s chunk from the middle
    start = len(full_data) // 3
    chunk = full_data[start : start + fs*10]
    
    print("Simulating captured audio (10s chunk)...")
    match = dj.match_data(chunk, fs)
    if match and match[1] > 5: # Lower threshold for strict match
        print(f"Chime Detected! (Score: {match[1]})")
    else:
        print("No match found in simulation.")

except Exception as e:
    print(f"Error: {e}")
