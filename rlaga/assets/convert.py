#!/usr/bin/env python3
"""Turns the owner's sprite sheets into the small indexed files rlaga embeds.

Usage: convert.py FOLDER, with one sheet per fighter, efek.png, arena.png and
the atlas-petarung.json that describes their cells. Needs Pillow. Also writes
the icons, from Bara's head.

A .bin file is: u16 count, 256 colours as u32 (0 is see-through), then per
picture u16 width, u16 height and one palette index per pixel.
"""
import json
import pathlib
import struct
import sys

from PIL import Image

here = pathlib.Path(__file__).parent
CLEAR = 0xFF000000
FIGHTERS = ("bara", "tirta", "bayu", "gempa", "kilat", "salju", "racun", "kelam")
SCALE = 0.28
# Row of the soles in a cell, and how much is kept above it.
SOLE, ABOVE = 348, 328


def shrink(image, w, h):
    # Premultiplied, so see-through pixels do not bleed into the edges.
    return image.convert("RGBa").resize((w, h), Image.LANCZOS).convert("RGBA")


def cells(source, atlas, name):
    sheet = atlas["sheets"][name]
    image = Image.open(source / name)
    w, h = sheet["cellWidth"], sheet["cellHeight"]
    return [image.crop((f["x"], f["y"], f["x"] + w, f["y"] + h)) for f in sheet["frames"]]


def write(name, pictures):
    """Saves pictures with one shared palette."""
    pictures = [p.convert("RGBA") for p in pictures]
    opaque = [px[:3] for p in pictures for px in p.getdata() if px[3] > 110]
    strip = Image.new("RGB", (len(opaque), 1))
    strip.putdata(opaque)
    palette = strip.quantize(255, Image.MEDIANCUT)
    colours = palette.getpalette()[: 255 * 3]
    colours += [0] * (255 * 3 - len(colours))
    out = bytearray(struct.pack("<HI", len(pictures), CLEAR))
    for i in range(255):
        r, g, b = colours[i * 3 : i * 3 + 3]
        out += struct.pack("<I", r << 16 | g << 8 | b)
    for p in pictures:
        indexed = p.convert("RGB").quantize(palette=palette, dither=Image.Dither.NONE)
        out += struct.pack("<HH", p.width, p.height)
        out += bytes(
            0 if a <= 110 else min(i, 254) + 1
            for i, a in zip(indexed.getdata(), p.getchannel("A").getdata())
        )
    (here / name).write_bytes(out)
    print(name, len(out))


def fighter(frames):
    """The 16 poses, all at one scale with the soles on the bottom row. The
    sheet's second pose bends the knees too far for breathing, so breathing is
    the first one pressed down a little and the bent one goes last."""
    w, h = round(frames[0].width * SCALE), round(ABOVE * SCALE)
    out = [shrink(f.crop((0, SOLE - ABOVE, f.width, SOLE)), w, h) for f in frames]
    breath = Image.new("RGBA", (w, h))
    breath.paste(shrink(out[0], w, h - 2), (0, 2))
    return [out[0], breath, *out[2:], out[1]]


def icons(stand):
    head = stand.crop((100, 60, 240, 200))
    for n in (16, 32, 48):
        small = shrink(head, n, n)
        small.save(here / f"ruztpi-laga-{n}.png", optimize=True)
        if n < 48:
            (here / f"icon-{n}.argb").write_bytes(small.tobytes("raw", "BGRA"))


def main(source):
    atlas = json.loads((source / "atlas-petarung.json").read_text())
    for name in FIGHTERS:
        frames = cells(source, atlas, f"{name}.png")
        write(f"{name}.bin", fighter(frames))
        if name == "bara":
            icons(frames[0])
    effects = cells(source, atlas, "efek.png")
    # Shots in flight, bursts, then hit, guard, dust and stars.
    sizes = [48, 48, 48, 60] * 8 + [52, 52, 44, 48]
    write("effects.bin", [shrink(e, n, n) for e, n in zip(effects, sizes)])
    for i, a in enumerate(cells(source, atlas, "arena.png")):
        write(f"arena{i}.bin", [a.resize((320, 240), Image.LANCZOS)])


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
