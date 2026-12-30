#!/usr/bin/env python3
"""Index original A-series speech records and their decoded mono PCM."""

import argparse
import struct
import wave
from pathlib import Path


def read_pairs(folder):
    for path in sorted(folder.glob("*.bin")):
        key = path.read_bytes()
        with wave.open(str(path.with_suffix(".wav")), "rb") as wav:
            if (wav.getnchannels(), wav.getsampwidth(), wav.getframerate()) != (1, 2, 11025):
                raise ValueError(f"{path.stem}: expected mono 16-bit 11025 Hz WAV")
            n = wav.getnframes()
            if not 0 < n <= 88200:
                raise ValueError(f"{path.stem}: expected up to eight seconds of audio")
            samples = wav.readframes(n)
            if len(samples) != n * 2:
                raise ValueError(f"{path.stem}: truncated WAV")
            yield key, samples


def pack(output, records):
    """Stream PCM to disk and keep only the index and one clip in memory."""
    import tempfile

    index = {}
    with tempfile.TemporaryFile(dir=output.parent) as pcm:
        for key, samples in records:
            if not 2 <= len(key) <= 1024:
                raise ValueError("invalid encoded record length")
            if not 0 < len(samples) <= 176400 or len(samples) % 2:
                raise ValueError("invalid PCM length")
            if key in index:
                offset, size = index[key]
                pcm.seek(offset)
                if pcm.read(size) != samples:
                    raise ValueError("conflicting PCM for the same encoded record")
                pcm.seek(0, 2)
                continue
            index[key] = pcm.tell(), len(samples)
            pcm.write(samples)

        start = 12 + sum(10 + len(key) for key in index)
        if not 0 < len(index) <= 150000 or start + pcm.tell() > 0xffffffff:
            raise ValueError("empty or oversized speech bank")
        with output.open("xb") as bank:
            bank.write(struct.pack("<8sI", b"BBKPCM01", len(index)))
            for key, (offset, size) in index.items():
                bank.write(struct.pack("<HII", len(key), start + offset, size))
                bank.write(key)
            pcm.seek(0)
            while block := pcm.read(1024 * 1024):
                bank.write(block)
    return len(index)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, help="pairs of name.bin and name.wav")
    parser.add_argument("output", type=Path, help="new speech.pcm file")
    args = parser.parse_args()
    print(f"Packed {pack(args.output, read_pairs(args.folder))} recordings")
