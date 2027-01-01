#!/usr/bin/env python3
"""Turns the owner's sprite sheets into the small indexed files rlaga embeds.

Usage: convert.py FOLDER, with one sheet per fighter, efek.png, arena.png and
the atlas-petarung.json that describes their cells. The great moves come from jurus-tegak.png and
jurus-lebar.png, the shields from perisai-bulat.png, perisai-tembok.png and
reaksi.png, all four rows of four; a folder may hold only some of these. Needs Pillow. Also writes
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


# Sheet, row, and how the row sits: standing on its bottom edge or centred;
# then the height in the game. In the order of the roster.
GREAT = (
    ("jurus-tegak", 0, True, 76),
    ("jurus-lebar", 2, True, 62),
    ("jurus-tegak", 1, True, 104),
    ("jurus-tegak", 3, True, 100),
    ("jurus-tegak", 2, True, 210),
    ("jurus-lebar", 1, False, 52),
    ("jurus-lebar", 0, False, 66),
    ("jurus-lebar", 3, False, 50),
)


# The shields in the order of the roster, without Kelam's, whose cloak is last.
SHIELDS = (
    ("perisai-tembok", 0, True, 74),
    ("perisai-bulat", 0, False, 88),
    ("perisai-bulat", 1, False, 88),
    ("perisai-tembok", 1, True, 74),
    ("perisai-bulat", 2, False, 88),
    ("perisai-bulat", 3, False, 88),
    ("perisai-tembok", 2, True, 74),
    ("perisai-tembok", 3, True, 82),
)
# Steam, blast, shock and shatter.
REACTIONS = tuple(("reaksi", row, False, 66) for row in range(4))
# The file, its table and the sheet that has to be there for it.
SOFT = (
    ("great.bin", GREAT, "jurus-tegak"),
    ("shield.bin", SHIELDS, "perisai-tembok"),
    ("react.bin", REACTIONS, "reaksi"),
)


def soft(source, target, table):
    """Effects keep their soft edges: the file holds, for each row of the table,
    256 colours and four pictures of u16 width, u16 height, palette indices
    and then one alpha byte per pixel."""
    out = bytearray()
    for sheet, row, standing, tall in table:
        image = Image.open(source / f"{sheet}.png").convert("RGBA")
        w, h = image.width // 4, image.height // 4
        frames = [image.crop((i * w, row * h, (i + 1) * w, (row + 1) * h)) for i in range(4)]
        boxes = [f.getchannel("A").point(lambda a: 255 * (a > 12)).getbbox() for f in frames]
        top = min(b[1] for b in boxes)
        bottom = max(b[3] for b in boxes)
        # As wide on both sides of the cell's middle, so the frames stay put.
        half = max(max(w // 2 - b[0], b[2] - w // 2) for b in boxes)
        scale = tall / (bottom - top)
        size = (round(2 * half * scale), tall)
        small = [shrink(f.crop((w // 2 - half, top, w // 2 + half, bottom)), *size) for f in frames]
        strip = Image.new("RGB", (size[0] * 4, size[1]))
        for i, p in enumerate(small):
            strip.paste(p.convert("RGB"), (i * size[0], 0))
        palette = strip.quantize(256, Image.MEDIANCUT)
        colours = palette.getpalette()[: 256 * 3]
        colours += [0] * (256 * 3 - len(colours))
        for i in range(256):
            r, g, b = colours[i * 3 : i * 3 + 3]
            out += struct.pack("<I", r << 16 | g << 8 | b)
        for p in small:
            out += struct.pack("<HH", *size)
            out += p.convert("RGB").quantize(palette=palette, dither=Image.Dither.NONE).tobytes()
            out += p.getchannel("A").tobytes()
    (here / target).write_bytes(out)
    print(target, len(out))


def main(source):
    for target, table, sheet in SOFT:
        if (source / f"{sheet}.png").exists():
            soft(source, target, table)
    if not (source / "atlas-petarung.json").exists():
        return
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
