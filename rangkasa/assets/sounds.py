#!/usr/bin/env python3
"""Turns the sound effects into the raw files rangkasa embeds.

Usage: sounds.py FOLDER, with shot.mp3, boom.mp3, bigboom.mp3, coin.mp3,
hit.mp3, bomb.mp3, alarm.mp3 and power.mp3 (made with ElevenLabs). Needs
ffmpeg. Each .pcm is 16-bit mono at 22050 Hz, trimmed, faded out at the end
and set to the peak level below.
"""
import array
import pathlib
import subprocess
import sys

here = pathlib.Path(__file__).parent
RATE = 22050
# Peak level of each sound; the frequent ones are quieter.
PEAKS = {
    "shot": 0.16,
    "boom": 0.45,
    "bigboom": 0.85,
    "coin": 0.28,
    "hit": 0.6,
    "bomb": 0.8,
    "alarm": 0.55,
    "power": 0.45,
}


def main(source):
    for name, peak in PEAKS.items():
        raw = subprocess.run(
            ["ffmpeg", "-v", "error", "-nostdin", "-i", str(source / f"{name}.mp3"),
             "-ac", "1", "-ar", str(RATE), "-f", "s16le", "-"],
            check=True, capture_output=True,
        ).stdout
        samples = array.array("h", raw)
        top = max(map(abs, samples))
        loud = [i for i, s in enumerate(samples) if abs(s) > top // 40]
        samples = samples[loud[0] : loud[-1] + 1]
        gain = peak * 32767 / top
        fade = min(len(samples), RATE // 50)
        out = array.array("h", (round(s * gain) for s in samples))
        for i in range(fade):
            out[-1 - i] = out[-1 - i] * i // fade
        (here / f"{name}.pcm").write_bytes(out.tobytes())
        print(name, f"{len(out) / RATE:.2f} s")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
