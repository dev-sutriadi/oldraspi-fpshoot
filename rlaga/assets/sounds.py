#!/usr/bin/env python3
"""Turns the generated MP3 clips into the raw PCM files rlaga embeds.

Usage: sounds.py FOLDER, with one NAME.mp3 per entry of PEAKS. Needs ffmpeg.
Silence at both ends is cut off, so that a blow is heard when it lands, and
every clip gets its own loudness, as several may sound at once.
"""
import array
import pathlib
import subprocess
import sys

PEAKS = {
    "swing": 0.3, "jab": 0.6, "heavy": 0.75, "guard": 0.55, "fall": 0.6,
    "fire": 0.6, "water": 0.6, "wind": 0.55, "earth": 0.7, "lightning": 0.55,
    "ice": 0.55, "poison": 0.55, "shadow": 0.65,
    "gong": 0.6, "ko": 0.8, "move": 0.35, "choose": 0.5,
    "g_fire": 0.7, "g_water": 0.7, "g_wind": 0.65, "g_earth": 0.75,
    "steam": 0.55, "blast": 0.75, "shock": 0.55, "shatter": 0.65,
    "g_lightning": 0.65, "g_ice": 0.65, "g_poison": 0.55, "g_shadow": 0.7,
}
out = pathlib.Path(__file__).parent / "sfx"
out.mkdir(exist_ok=True)
for name, peak in PEAKS.items():
    mp3 = pathlib.Path(sys.argv[1]) / f"{name}.mp3"
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", mp3, "-ac", "1", "-ar", "22050", "-f", "s16le", "-"],
        capture_output=True, check=True,
    ).stdout
    a = array.array("h", raw)
    top = max(map(abs, a))
    loud = [i for i, x in enumerate(a) if abs(x) > top * 0.04]
    last = max(i for i, x in enumerate(a) if abs(x) > top * 0.015)
    a = a[max(0, loud[0] - 40) : last + 1]
    gain, fade = peak * 32767 / top, min(900, len(a) // 4)
    a = array.array("h", (int(x * gain * min(1, (len(a) - i) / fade)) for i, x in enumerate(a)))
    (out / f"{name}.pcm").write_bytes(a.tobytes())
