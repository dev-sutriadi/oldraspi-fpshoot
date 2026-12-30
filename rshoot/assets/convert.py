#!/usr/bin/env python3
"""Turns the sprite sheets into the small indexed files that rshoot embeds.

Usage: convert.py FOLDER, with latar.png (five background strips), benda.png
(5 x 5 things to hide behind) and hewan-berbisa.png, hewan-dilindungi.png,
ternak.png (5 animals x 4 frames each) and pantai.png (4 x 4). Needs Pillow.

A .bin file is: u16 count, 256 colours as u32 (0 is see-through), then per
picture u16 width, u16 height and one palette index per pixel.
"""
import pathlib
import struct
import sys

from PIL import Image

here = pathlib.Path(__file__).parent
CLEAR = 0xFF000000


def runs(flags, gap=4):
    out, start, end, empty = [], None, 0, 0
    for i, full in enumerate(flags):
        if full:
            start = i if start is None else start
            end, empty = i + 1, 0
        elif start is not None:
            empty += 1
            if empty > gap:
                out.append((start, end))
                start = None
    if start is not None:
        out.append((start, end))
    return out


def solid(image):
    return image.getchannel("A").point(lambda a: 255 if a > 128 else 0)


def split(sheet, columns, lines=5):
    """The cells of a sheet, row by row, each trimmed to what is painted."""
    mask = solid(sheet)
    width, height = sheet.size
    rows = runs([mask.crop((0, y, width, y + 1)).getbbox() is not None for y in range(height)])
    assert len(rows) == lines, rows
    out = []
    for top, bottom in rows:
        count = [mask.crop((x, top, x + 1, bottom)).histogram()[255] for x in range(width)]
        # Cut at the emptiest column near each even division.
        cuts = [0]
        for i in range(1, columns):
            middle = width * i // columns
            reach = width // columns // 4
            cuts.append(min(range(middle - reach, middle + reach), key=lambda x: (count[x], abs(x - middle))))
        cuts.append(width)
        row = []
        for left, right in zip(cuts, cuts[1:]):
            box = mask.crop((left, top, right, bottom)).getbbox()
            row.append(sheet.crop((left + box[0], top + box[1], left + box[2], top + box[3])))
        out.append(row)
    return out


def shrink(image, w, h):
    # Premultiplied, so see-through pixels do not bleed into the edges.
    return image.convert("RGBa").resize((w, h), Image.LANCZOS).convert("RGBA")


def write(name, pictures):
    """Saves RGBA pictures with one shared palette."""
    total = sum(p.width * p.height for p in pictures)
    strip = Image.new("RGB", (total, 1))
    at = 0
    for p in pictures:
        rgb = [px[:3] for px in p.getdata() if px[3] > 128]
        line = Image.new("RGB", (max(len(rgb), 1), 1))
        line.putdata(rgb or [(0, 0, 0)])
        strip.paste(line, (at, 0))
        at += len(rgb)
    palette = strip.crop((0, 0, max(at, 1), 1)).quantize(255, Image.MEDIANCUT)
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
            0 if a <= 128 else min(i, 254) + 1
            for i, a in zip(indexed.getdata(), p.getchannel("A").getdata())
        )
    (here / name).write_bytes(out)
    print(name, len(out))


def animals(sheet, size=64, lines=5):
    out = []
    for frames in split(sheet, 4, lines):
        scale = size / max(max(f.width, f.height) for f in frames)
        for f in frames:
            small = shrink(f, max(round(f.width * scale), 1), max(round(f.height * scale), 1))
            square = Image.new("RGBA", (size, size))
            # Feet on the bottom edge in every frame, so the walk does not jump.
            square.paste(small, ((size - small.width) // 2, size - small.height))
            out.append(square)
    return out


def main(source):
    def load(name):
        return Image.open(source / name).convert("RGBA")

    for name, sheet in [("venomous.bin", "hewan-berbisa.png"),
                        ("protected.bin", "hewan-dilindungi.png"),
                        ("livestock.bin", "ternak.png")]:
        write(name, animals(load(sheet)))
    write("shore.bin", animals(load("pantai.png"), lines=4))

    props = []
    for row in split(load("benda.png"), 5):
        for p in row:
            scale = 128 / max(p.width, p.height)
            props.append(shrink(p, round(p.width * scale), round(p.height * scale)))
    write("props.bin", props)

    strips = load("latar.png")
    height = strips.height / 5
    for i in range(5):
        # A pixel inside the edges, so no line of the next strip shows.
        box = (0, round(i * height) + 2, strips.width, round((i + 1) * height) - 2)
        write(f"back{i}.bin", [strips.crop(box).resize((960, 208), Image.LANCZOS).convert("RGBA")])


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
