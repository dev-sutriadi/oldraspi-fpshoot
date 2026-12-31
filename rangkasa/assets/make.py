#!/usr/bin/env python3
"""Draws the icon (a small ship on a night-blue tile) as PNG and raw ARGB files."""
import struct, zlib, pathlib

here = pathlib.Path(__file__).parent


def pixel(x, y, n):
    u, v = (x + 0.5) / n * 2 - 1, (y + 0.5) / n * 2 - 1
    if max(abs(u), abs(v)) > 0.96 or abs(u) + abs(v) > 1.75:
        return (0, 0, 0, 0)
    # A ship flying right: hull, canopy, wings and flame.
    if ((u - 0.22) / 0.2) ** 2 + ((v + 0.02) / 0.1) ** 2 < 1:
        return (63, 140, 255, 255)
    if -0.5 < u < 0.82 and abs(v) < 0.24 * min(1, (0.82 - u) / 0.7):
        return (244, 244, 244, 255)
    if -0.55 < u < 0.15 and 0.1 < abs(v) < 0.6 and abs(v) - 0.1 < (0.15 - u) * 0.75:
        return (226, 72, 61, 255)
    if -0.9 < u <= -0.5 and abs(v) < (u + 0.9) * 0.4:
        return (255, 210, 63, 255)
    if (int((u + 1) * 7) * 5 + int((v + 1) * 7) * 3) % 17 == 0:
        return (154, 160, 174, 255)
    return (20, 26, 52, 255)


def png(n):
    raw = b"".join(b"\0" + b"".join(bytes(pixel(x, y, n)) for x in range(n)) for y in range(n))
    def chunk(k, d):
        return struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", n, n, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


for n in (16, 32, 48):
    (here / f"ruztpi-angkasa-{n}.png").write_bytes(png(n))
for n in (16, 32):
    out = bytearray()
    for y in range(n):
        for x in range(n):
            r, g, b, a = pixel(x, y, n)
            out += bytes((b, g, r, a))
    (here / f"icon-{n}.argb").write_bytes(out)
