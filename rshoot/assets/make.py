#!/usr/bin/env python3
"""Draws the icon (a snake eye in a sight on a green tile) as PNG and raw ARGB files."""
import struct, zlib, pathlib

here = pathlib.Path(__file__).parent


def pixel(x, y, n):
    u, v = (x + 0.5) / n * 2 - 1, (y + 0.5) / n * 2 - 1
    r = (u * u + v * v) ** 0.5
    if max(abs(u), abs(v)) > 0.96 or abs(u) + abs(v) > 1.75:
        return (0, 0, 0, 0)
    line = max(1.2 / n, 0.08)
    if (u / 0.11) ** 2 + (v / 0.4) ** 2 < 1:
        return (23, 20, 26, 255)
    if r < 0.46:
        return (255, 210, 63, 255)
    if abs(r - 0.66) < line or ((abs(u) < line or abs(v) < line) and 0.66 < r < 0.94):
        return (244, 244, 244, 255)
    return (44, 110, 58, 255)


def png(n):
    raw = b"".join(b"\0" + b"".join(bytes(pixel(x, y, n)) for x in range(n)) for y in range(n))
    def chunk(k, d):
        return struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", n, n, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


for n in (16, 32, 48):
    (here / f"ruztpi-shoot-{n}.png").write_bytes(png(n))
for n in (16, 32):
    out = bytearray()
    for y in range(n):
        for x in range(n):
            r, g, b, a = pixel(x, y, n)
            out += bytes((b, g, r, a))
    (here / f"icon-{n}.argb").write_bytes(out)
