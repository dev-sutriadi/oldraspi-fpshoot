#!/usr/bin/env python3
"""Renders the hands holding each weapon from a small 3D model.

Writes pistol.bin and rapid.bin next to this file: six u16 (width, height,
left, top, muzzle x, muzzle y; screen pixels of the 320x208 view) and then one
u32 per pixel, 0xff000000 meaning see-through. Needs numpy. Run it after
changing a shape; the game only reads the .bin files.
"""
import pathlib
import struct

import numpy as np

HERE = pathlib.Path(__file__).parent
FOCAL, CX, CY = 242.0, 160.0, 104.0
LEFT, TOP, RIGHT, BOTTOM = 0, 96, 320, 208
SUPER = 3
CLEAR = 0xFF000000

SKIN = (222, 164, 122)
NAIL = (236, 186, 160)
SLEEVE = (72, 86, 56)
CUFF = (52, 62, 42)
STEEL = (120, 128, 146)
GUN = (66, 72, 86)
BLACK = (34, 36, 44)
RED = (196, 66, 54)
BLUE = (52, 112, 204)
GLOW = (130, 232, 255)


def v(*a):
    return np.array(a, dtype=np.float32)


def capsule(a, b, ra, rb, color):
    """A rounded stick from a to b whose radius goes from ra to rb."""
    a, b = v(*a), v(*b)
    ab = b - a

    def sdf(p):
        t = np.clip(((p - a) @ ab) / (ab @ ab), 0, 1)
        return np.linalg.norm(p - a - t[:, None] * ab, axis=1) - (ra + (rb - ra) * t)

    return sdf, color


def box(a, b, width, height, color, round_=0.03):
    """A box running from a to b, `width` across and `height` thick."""
    a, b = v(*a), v(*b)
    axis = b - a
    length = np.linalg.norm(axis)
    w = axis / length
    u = np.cross(v(0, 1, 0), w) if abs(w[1]) < 0.95 else v(1, 0, 0)
    u /= np.linalg.norm(u)
    n = np.cross(w, u)
    basis = np.stack([u, n, w])
    half = v(width / 2, height / 2, length / 2) - round_
    mid = (a + b) / 2

    def sdf(p):
        q = np.abs((p - mid) @ basis.T) - half
        return (np.linalg.norm(np.maximum(q, 0), axis=1)
                + np.minimum(q.max(axis=1), 0) - round_)

    return sdf, color


def finger(points, radius, color=SKIN):
    """A finger as joined segments, a little thinner at each joint."""
    out = []
    for i, (a, b) in enumerate(zip(points, points[1:])):
        r = radius * (1 - 0.1 * i)
        out.append(capsule(a, b, r, r * 0.88, color))
    return out


def arm(wrist, elbow):
    w, e = v(*wrist), v(*elbow)
    cuff = w + (e - w) * 0.14
    start = w + (e - w) * 0.22
    return [
        capsule(wrist, tuple(cuff), 0.15, 0.19, SKIN),
        capsule(tuple(cuff), tuple(start), 0.27, 0.27, CUFF),
        capsule(tuple(start), elbow, 0.27, 0.42, SLEEVE),
    ]


def pistol():
    """Both hands on the grip, thumbs forward, the barrel towards the crosshair."""
    parts = [
        # Slide, frame, sights and grip.
        box((0, -0.66, 3.05), (0, -0.66, 4.75), 0.30, 0.25, STEEL),
        box((0, -0.53, 3.10), (0, -0.53, 4.70), 0.10, 0.02, RED, 0.005),
        box((0, -0.87, 3.10), (0, -0.87, 4.55), 0.27, 0.17, GUN),
        box((-0.09, -0.50, 3.14), (-0.09, -0.50, 3.24), 0.07, 0.11, BLACK, 0.01),
        box((0.09, -0.50, 3.14), (0.09, -0.50, 3.24), 0.07, 0.11, BLACK, 0.01),
        box((0, -0.50, 4.58), (0, -0.50, 4.68), 0.05, 0.10, BLACK, 0.01),
        capsule((0, -0.66, 4.70), (0, -0.66, 4.80), 0.08, 0.08, BLACK),
        box((0, -0.86, 3.27), (0, -1.70, 2.98), 0.27, 0.40, BLACK),
        # Trigger guard.
        capsule((0, -0.98, 3.42), (0, -1.20, 3.72), 0.04, 0.04, GUN),
        capsule((0, -1.20, 3.72), (0, -0.96, 3.90), 0.04, 0.04, GUN),
        # Grooves at the back of the slide and the port on top.
        *[box((-0.152, -0.66, 3.18 + i * 0.11), (-0.152, -0.66, 3.22 + i * 0.11), 0.012, 0.21, BLACK, 0.004)
          for i in range(5)],
        box((0.09, -0.535, 3.75), (0.09, -0.535, 4.10), 0.10, 0.02, BLACK, 0.004),
        # Right palm and the heel of the left one close around the grip.
        capsule((0.19, -1.02, 3.10), (0.22, -1.40, 2.92), 0.17, 0.21, SKIN),
        capsule((-0.21, -1.06, 3.12), (-0.24, -1.42, 2.92), 0.18, 0.22, SKIN),
        # Web of the right hand over the back of the grip.
        capsule((0.19, -0.93, 3.08), (0.02, -0.97, 3.02), 0.11, 0.10, SKIN),
    ]
    # Left fingers wrap the front, over the right ones; knuckles on the left.
    for i in range(4):
        y = -1.00 - i * 0.15
        z = 3.45 - i * 0.05
        parts += finger([(-0.27, y - 0.02, 3.08), (-0.27, y, z), (0.02, y - 0.03, z + 0.17),
                         (0.23, y - 0.05, z + 0.03)], 0.082)
    # Thumbs lie along the left side, one above the other.
    parts += finger([(-0.22, -1.02, 3.02), (-0.24, -0.88, 3.38), (-0.20, -0.84, 3.80)], 0.098)
    parts += finger([(0.02, -0.92, 2.99), (-0.20, -0.75, 3.14), (-0.20, -0.71, 3.46)], 0.090)
    parts += [capsule((-0.19, -0.67, 3.40), (-0.19, -0.66, 3.49), 0.045, 0.040, NAIL)]
    parts += arm((0.34, -1.50, 2.82), (1.45, -2.30, 2.30))
    parts += arm((-0.36, -1.52, 2.82), (-1.75, -1.90, 2.50))
    # Placed a little right of the middle, pointing at it.
    return parts, (0.34, 0.27, -0.35), (0, -0.66, 4.85), (-13.0, 9.0)


def rapid():
    """A long blaster: right hand on the grip, left hand under the fore end."""
    def at(t, dx=0.0, dy=0.0):
        """A point t units along the gun from the butt end, offset sideways and up."""
        a, b = v(0.92, -0.92, 2.35), v(0.20, -0.58, 6.1)
        d = (b - a) / np.linalg.norm(b - a)
        return tuple(a + d * t + v(dx, dy, 0))

    parts = [
        box(at(0.0), at(1.55), 0.36, 0.40, GUN),
        box(at(0.45, 0, 0.22), at(1.50, 0, 0.22), 0.16, 0.08, BLACK),
        box(at(1.50), at(2.65), 0.34, 0.32, BLUE, 0.08),
        capsule(at(2.6), at(3.55), 0.095, 0.085, STEEL),
        capsule(at(3.45), at(3.72), 0.135, 0.135, BLACK),
        box(at(0.50, -0.09, 0.30), at(0.62, -0.09, 0.30), 0.07, 0.15, BLACK, 0.01),
        box(at(0.50, 0.09, 0.30), at(0.62, 0.09, 0.30), 0.07, 0.15, BLACK, 0.01),
        box(at(2.45, 0, 0.14), at(2.55, 0, 0.14), 0.06, 0.24, BLACK, 0.01),
        # Magazine and pistol grip.
        box(at(1.28, 0, -0.12), at(1.48, 0.02, -0.78), 0.24, 0.34, BLACK),
        box(at(0.55, 0, -0.12), at(0.40, 0, -0.72), 0.24, 0.26, BLACK),
    ]
    for i in range(4):
        t = 1.66 + i * 0.24
        parts.append(box(at(t, -0.172, 0.04), at(t + 0.10, -0.172, 0.04), 0.03, 0.12, GLOW, 0.005))
        parts.append(box(at(t, 0, 0.165), at(t + 0.10, 0, 0.165), 0.18, 0.02, GLOW, 0.005))
    # Right hand: palm on the right of the grip, fingers round its front,
    # thumb over the back to the left side.
    parts += [capsule(at(0.42, 0.19, -0.18), at(0.34, 0.20, -0.58), 0.15, 0.18, SKIN),
              capsule(at(0.36, 0.14, -0.14), at(0.30, -0.04, -0.20), 0.11, 0.10, SKIN)]
    for i in range(3):
        y = -0.33 - i * 0.14
        parts += finger([at(0.45, 0.20, y), at(0.72, 0.13, y), at(0.73, -0.13, y - 0.02),
                         at(0.55, -0.19, y - 0.03)], 0.075)
    parts += finger([at(0.34, -0.05, -0.18), at(0.56, -0.23, -0.10), at(0.85, -0.23, -0.08)], 0.09)
    parts += finger([at(0.52, 0.19, -0.14), at(0.84, 0.20, -0.14), at(1.00, 0.10, -0.20)], 0.068)
    # Left hand: palm under the fore end, fingers up the right side, thumb on the left.
    parts += [capsule(at(1.85, -0.10, -0.33), at(2.22, -0.02, -0.30), 0.19, 0.16, SKIN)]
    for i in range(4):
        t = 1.82 + i * 0.17
        parts += finger([at(t, -0.04, -0.34), at(t + 0.02, 0.23, -0.21), at(t + 0.02, 0.24, 0.03),
                         at(t + 0.02, 0.16, 0.17)], 0.074)
    parts += finger([at(1.75, -0.18, -0.30), at(2.02, -0.27, -0.08), at(2.34, -0.23, -0.01)], 0.095)
    parts += arm(at(0.22, 0.26, -0.62), (2.05, -2.20, 1.95))
    parts += arm(at(1.70, -0.20, -0.48), (-1.15, -2.25, 2.55))
    return parts, (-0.05, 0.27, 0.05), at(3.85), (0.0, 0.0)


def render(parts, shift, muzzle, turn):
    w, h = (RIGHT - LEFT) * SUPER, (BOTTOM - TOP) * SUPER
    sx = LEFT + (np.arange(w) + 0.5) / SUPER
    sy = TOP + (np.arange(h) + 0.5) / SUPER
    gx, gy = np.meshgrid(sx, sy)
    rays = np.stack([(gx - CX) / FOCAL, (CY - gy) / FOCAL, np.ones_like(gx)], axis=-1)
    rays = rays.reshape(-1, 3).astype(np.float32)
    rays /= np.linalg.norm(rays, axis=1)[:, None]
    shift = v(*shift)
    # Turn (yaw) and tilt (roll) the whole model about the grip.
    yaw, roll = np.radians(turn)
    about_y = v((np.cos(yaw), 0, np.sin(yaw)), (0, 1, 0), (-np.sin(yaw), 0, np.cos(yaw)))
    about_z = v((np.cos(roll), -np.sin(roll), 0), (np.sin(roll), np.cos(roll), 0), (0, 0, 1))
    matrix = about_y @ about_z
    pivot = v(0, -0.9, 3.2)

    def to_model(p):
        return (p - shift - pivot) @ matrix + pivot

    def scene(p):
        q = to_model(p)
        all_ = np.stack([f(q) for f, _ in parts])
        which = all_.argmin(axis=0)
        return all_[which, np.arange(len(p))], which

    dist = np.full(len(rays), 1.2, dtype=np.float32)
    ident = np.full(len(rays), -1)
    alive = np.arange(len(rays))
    for _ in range(90):
        d, which = scene(rays[alive] * dist[alive, None])
        hit = d < 0.004
        ident[alive[hit]] = which[hit]
        dist[alive] += d * 0.9
        alive = alive[~hit & (dist[alive] < 9)]
        if not len(alive):
            break
    seen = np.nonzero(ident >= 0)[0]
    points = rays[seen] * dist[seen, None]
    normal = np.zeros_like(points)
    for axis in range(3):
        step = np.zeros(3, dtype=np.float32)
        step[axis] = 0.006
        normal[:, axis] = scene(points + step)[0] - scene(points - step)[0]
    normal /= np.linalg.norm(normal, axis=1)[:, None] + 1e-9
    light = v(-0.45, 0.75, -0.5)
    light /= np.linalg.norm(light)
    diffuse = np.clip(normal @ light, 0, 1)
    # Creases between neighbouring parts get darker.
    near = sum(np.clip(scene(points + normal * r)[0] / r, 0, 1) for r in (0.05, 0.12)) / 2
    half = light - rays[seen]
    half /= np.linalg.norm(half, axis=1)[:, None]
    shine = np.clip((normal * half).sum(axis=1), 0, 1) ** 24
    colors = np.array([c for _, c in parts], dtype=np.float32)[ident[seen]]
    metal = np.array([c in (STEEL, GUN, BLACK, BLUE, RED) for _, c in parts])[ident[seen]]
    lit = (0.40 + 0.75 * diffuse) * (0.55 + 0.45 * near)
    lit[np.array([c == GLOW for _, c in parts])[ident[seen]]] = 1.1
    rgb = np.zeros((len(rays), 3), dtype=np.float32)
    rgb[seen] = np.clip(colors * lit[:, None] + (shine * metal * 110)[:, None], 0, 255)

    rgb = rgb.reshape(h, w, 3)
    ident = ident.reshape(h, w)
    depth = np.where(ident >= 0, dist.reshape(h, w), 99.0)
    # A dark line where something is clearly in front of what is behind it.
    edge = np.zeros_like(ident, dtype=bool)
    for dy, dx in ((0, 2), (2, 0), (0, -2), (-2, 0)):
        behind = np.roll(np.roll(depth, dy, 0), dx, 1)
        edge |= (ident >= 0) & (behind - depth > 0.10)
    rgb[edge] *= 0.35

    def blocks(a):
        return a.reshape(h // SUPER, SUPER, w // SUPER, SUPER, -1).swapaxes(1, 2).reshape(
            h // SUPER, w // SUPER, SUPER * SUPER, -1)

    cover = blocks((ident >= 0)[..., None])[..., 0]
    count = cover.sum(axis=2)
    mean = (blocks(rgb) * cover[..., None]).sum(axis=2) / np.maximum(count, 1)[..., None]
    solid = count * 2 >= SUPER * SUPER
    pixels = mean.astype(np.uint32)
    packed = (pixels[..., 0] << 16) | (pixels[..., 1] << 8) | pixels[..., 2]
    packed[~solid] = CLEAR

    rows, cols = np.nonzero(solid)
    x0, x1, y0, y1 = cols.min(), cols.max() + 1, rows.min(), rows.max() + 1
    m = matrix @ (v(*muzzle) - pivot) + pivot + shift
    mx, my = CX + FOCAL * m[0] / m[2], CY - FOCAL * m[1] / m[2]
    head = struct.pack("<6H", x1 - x0, y1 - y0, LEFT + x0, TOP + y0, int(mx), int(my))
    return head + packed[y0:y1, x0:x1].astype("<u4").tobytes()


if __name__ == "__main__":
    for name, model in (("pistol", pistol), ("rapid", rapid)):
        data = render(*model())
        (HERE / f"{name}.bin").write_bytes(data)
        print(name, struct.unpack("<6H", data[:12]))
