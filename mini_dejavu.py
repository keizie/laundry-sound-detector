import numpy as np
import sqlite3
import hashlib
from scipy.io import wavfile
from scipy.signal import spectrogram
from scipy.ndimage import maximum_filter

class MiniDejavu:
    def __init__(self, db_path='dejavu.db'):
        self.conn = sqlite3.connect(db_path)
        self.conn.execute('CREATE TABLE IF NOT EXISTS fingerprints (hash text, offset int, song_id text)')
        self.conn.commit()

    def fingerprint_file(self, path, name):
        fs, data = wavfile.read(path)
        if data.ndim > 1: data = data.mean(axis=1) # Mono
        hashes = self._process_signal(data, fs)
        self.conn.executemany('INSERT INTO fingerprints VALUES (?, ?, ?)', [(h, t, name) for h, t in hashes])
        self.conn.commit()
        print(f"Fingerprinted {name}: {len(hashes)} hashes")

    def match_file(self, path):
        fs, data = wavfile.read(path)
        if data.ndim > 1: data = data.mean(axis=1)
        return self.match_data(data, fs)

    def match_data(self, data, fs):
        hashes = self._process_signal(data, fs)
        matches = []
        for h, t in hashes:
            for offset, song in self.conn.execute('SELECT offset, song_id FROM fingerprints WHERE hash=?', (h,)):
                matches.append((song, offset - t))
        
        if not matches: return None
        # Count matches by (song, time_diff) to find alignment
        from collections import Counter
        best = Counter(matches).most_common(1)
        return best[0] if best else None

    def _process_signal(self, data, fs):
        f, t, Sxx = spectrogram(data, fs, nperseg=4096, noverlap=2048)
        # Find peaks
        local_max = maximum_filter(Sxx, size=20) == Sxx
        background = (Sxx == 0)
        eroded_background = False # simplified
        detected_peaks = Sxx[local_max & ~background]
        # Get indices
        peaks = np.argwhere(local_max & ~background) # (freq_idx, time_idx)
        # Hash generation (simplified Constellation)
        hashes = []
        for i in range(len(peaks)):
            for j in range(1, 15): # Look at next 15 peaks
                if i + j < len(peaks):
                    f1, t1 = peaks[i]
                    f2, t2 = peaks[i+j]
                    dt = t2 - t1
                    if 0 < dt < 200: # Time window constraint
                        h = hashlib.sha1(f"{f1}|{f2}|{dt}".encode()).hexdigest()[:20]
                        hashes.append((h, int(t1)))
        return hashes
