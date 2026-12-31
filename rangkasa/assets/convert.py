#!/usr/bin/env python3
"""Turns the owner's sprite sheets into the small indexed files rangkasa embeds.

Usage: convert.py FOLDER, with pesawat.png, musuh.png, bos.png, efek.png,
latar.png and the atlas.json that describes their cells. Needs Pillow. Also
writes the icons, from the first ship.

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


def shrink(image, w, h):
    # Premultiplied, so see-through pixels do not bleed into the edges.
    return image.convert("RGBa").resize((w, h), Image.LANCZOS).convert("RGBA")


def cells(source, atlas, name):
    """Every cell of a sheet with the box of what is painted in it."""
    sheet = atlas["sheets"][name]
    image = Image.open(source / name).convert("RGBA")
    w, h = sheet["cellWidth"], sheet["cellHeight"]
    return [
        (image.crop((f["x"], f["y"], f["x"] + w, f["y"] + h)), f["bounds"])
        for f in sheet["frames"]
    ]


def scaled(frames, width=None, height=None):
    """Shrinks the frames of one animation together, so that the widest
    becomes `width` (or the tallest `height`), and keeps the middle of the
    cell in the middle of the picture, so that nothing jumps."""
    if width:
        scale = width / max(b[2] for _, b in frames)
    else:
        scale = height / max(b[3] for _, b in frames)
    out = []
    for cell, (x, y, w, h) in frames:
        cx, cy = cell.width / 2, cell.height / 2
        rx = max(cx - x, x + w - cx)
        ry = max(cy - y, y + h - cy)
        size = (max(round(rx * scale), 1) * 2, max(round(ry * scale), 1) * 2)
        box = cell.crop((round(cx - rx), round(cy - ry), round(cx + rx), round(cy + ry)))
        out.append(shrink(box, *size))
    return out


def centred(frames):
    """Each frame trimmed to its own paint; for things that may be re-centred."""
    return [(c.crop((x, y, x + w, y + h)), (0, 0, w, h)) for c, (x, y, w, h) in frames]


def write(name, pictures):
    """Saves pictures with one shared palette."""
    opaque = []
    for p in pictures:
        rgba = p.convert("RGBA")
        opaque += [px[:3] for px in rgba.getdata() if px[3] > 110]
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
        rgba = p.convert("RGBA")
        indexed = rgba.convert("RGB").quantize(palette=palette, dither=Image.Dither.NONE)
        out += struct.pack("<HH", p.width, p.height)
        out += bytes(
            0 if a <= 110 else min(i, 254) + 1
            for i, a in zip(indexed.getdata(), rgba.getchannel("A").getdata())
        )
    (here / name).write_bytes(out)
    print(name, len(out))


def icons(ship):
    frame, (x, y, w, h) = ship
    side = max(w, h)
    square = Image.new("RGBA", (side, side))
    square.paste(frame.crop((x, y, x + w, y + h)), ((side - w) // 2, (side - h) // 2))
    for n in (16, 32, 48):
        small = shrink(square, n, n)
        small.save(here / f"ruztpi-angkasa-{n}.png", optimize=True)
        if n < 48:
            (here / f"icon-{n}.argb").write_bytes(small.tobytes("raw", "BGRA"))


def main(source):
    atlas = json.loads((source / "atlas.json").read_text())

    ships = cells(source, atlas, "pesawat.png")
    # One scale for each ship: its level pose sets the length.
    out = []
    for i, length in enumerate((36, 36, 38)):
        row = ships[i * 4 : i * 4 + 4]
        level = row[0][1][2]
        widest = max(b[2] for _, b in row)
        out += scaled(row, width=round(length * widest / level))
    write("ships.bin", out)
    icons(ships[0])

    enemies = cells(source, atlas, "musuh.png")
    sizes = (18, 32, 30, 26, 29)
    write("enemies.bin", [p for i, s in enumerate(sizes) for p in scaled(enemies[i * 4 : i * 4 + 4], width=s)])

    bosses = centred(cells(source, atlas, "bos.png"))
    write("bosses.bin", [p for b in bosses for p in scaled([b], width=104)])

    effects = cells(source, atlas, "efek.png")
    bolts = [p for b, s in zip(centred(effects[0:4]), (12, 15, 12, 12)) for p in scaled([b], width=s)]
    missiles = scaled(effects[4:8], width=15)
    orbs = scaled(effects[8:12], width=13)
    blasts = scaled(effects[12:16], width=48)
    coins = scaled(effects[16:20], height=10)
    items = [p for e in centred(effects[20:24]) for p in scaled([e], height=13)]
    write("effects.bin", bolts + missiles + orbs + blasts + coins + items)

    latar = atlas["sheets"]["latar.png"]
    image = Image.open(source / "latar.png").convert("RGB")
    for i, f in enumerate(latar["frames"]):
        box = (f["x"], f["y"], f["x"] + latar["cellWidth"], f["y"] + latar["cellHeight"])
        write(f"back{i}.bin", [image.crop(box)])


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
