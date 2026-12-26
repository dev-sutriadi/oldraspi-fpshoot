//! The characters and the held weapons, painted once at the start from a few
//! shaded shapes. All original art.

/// Marks a see-through pixel.
pub const CLEAR: u32 = 0xff00_0000;
const OUTLINE: u32 = 0x140f18;

pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

pub fn shade(c: u32, factor: f32) -> u32 {
    let ch = |s: u32| (((c >> s & 255) as f32 * factor) as u32).min(255) << s;
    ch(16) | ch(8) | ch(0)
}

impl Picture {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![CLEAR; w * h],
        }
    }

    /// Paints every pixel for which `inside` returns a brightness.
    fn paint(&mut self, color: u32, inside: impl Fn(f32, f32) -> Option<f32>) {
        for y in 0..self.h {
            for x in 0..self.w {
                if let Some(light) = inside(x as f32 + 0.5, y as f32 + 0.5) {
                    self.px[y * self.w + x] = shade(color, light);
                }
            }
        }
    }

    /// A lit ball, stretched to the given radii. Light comes from the top left.
    fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: u32) {
        self.paint(color, |x, y| {
            let (u, v) = ((x - cx) / rx, (y - cy) / ry);
            let d = u * u + v * v;
            (d <= 1.0).then(|| {
                let lit = (-u * 0.45 - v * 0.55 + (1.0 - d).sqrt() * 0.7).max(0.0);
                // A few steps only, for a crisp pixel look.
                0.5 + (lit * 5.0).floor() * 0.14
            })
        });
    }

    /// A rounded stick from one point to another, thinning from r0 to r1.
    fn limb(&mut self, from: (f32, f32), to: (f32, f32), r0: f32, r1: f32, color: u32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = (dx * dx + dy * dy).max(0.01);
        self.paint(color, |x, y| {
            let t = (((x - from.0) * dx + (y - from.1) * dy) / length).clamp(0.0, 1.0);
            let (ox, oy) = (x - from.0 - dx * t, y - from.1 - dy * t);
            let r = r0 + (r1 - r0) * t;
            let d = (ox * ox + oy * oy).sqrt() / r;
            (d <= 1.0).then(|| {
                let lit = (-(ox + oy) / (r * 1.4) + (1.0 - d * d).sqrt() * 0.6).max(0.0);
                0.55 + (lit * 4.0).floor() * 0.15
            })
        });
    }

    /// A flat convex shape, a little darker towards the bottom.
    fn polygon(&mut self, points: &[(f32, f32)], color: u32) {
        let top = points.iter().fold(f32::MAX, |m, p| m.min(p.1));
        let bottom = points.iter().fold(f32::MIN, |m, p| m.max(p.1));
        self.paint(color, |x, y| {
            let mut sides = points.iter().zip(points.iter().cycle().skip(1));
            let (mut left, mut right) = (false, false);
            let inside = sides.all(|(a, b)| {
                let cross = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
                left |= cross < 0.0;
                right |= cross > 0.0;
                !(left && right)
            });
            inside.then(|| 1.15 - (y - top) / (bottom - top).max(1.0) * 0.4)
        });
    }

    /// A dark edge around everything painted so far.
    fn outline(&mut self) {
        let solid: Vec<bool> = self.px.iter().map(|&c| c != CLEAR).collect();
        let (w, h) = (self.w, self.h);
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let near = (x > 0 && solid[i - 1])
                    || (x + 1 < w && solid[i + 1])
                    || (y > 0 && solid[i - w])
                    || (y + 1 < h && solid[i + w]);
                if !solid[i] && near {
                    self.px[i] = OUTLINE;
                }
            }
        }
    }
}

/// An armoured, horned alien soldier. Frames 0 and 1 walk, 2 is about to shoot.
pub fn grunt(frame: usize) -> Picture {
    const SKIN: u32 = 0x6fae45;
    const ARMOUR: u32 = 0x8a4f9e;
    const METAL: u32 = 0x8d96a8;
    const BOOT: u32 = 0x4a3c34;
    let mut p = Picture::new(64, 64);
    let step = if frame == 1 { 3.0 } else { 0.0 };
    // Legs and boots.
    p.limb((27.0, 42.0), (23.0, 56.0 - step), 5.5, 4.0, SKIN);
    p.limb((37.0, 42.0), (41.0, 53.0 + step), 5.5, 4.0, SKIN);
    p.ball(22.0, 59.0 - step, 7.0, 4.0, BOOT);
    p.ball(42.0, 56.0 + step, 7.0, 4.0, BOOT);
    p.ball(32.0, 42.0, 10.0, 5.0, BOOT);
    // Chest, belt and shoulder pads with spikes.
    p.ball(32.0, 31.0, 13.0, 12.0, ARMOUR);
    p.polygon(
        &[(25.0, 26.0), (39.0, 26.0), (36.0, 36.0), (28.0, 36.0)],
        METAL,
    );
    p.polygon(
        &[(22.0, 39.0), (42.0, 39.0), (41.0, 43.0), (23.0, 43.0)],
        0x2e2a36,
    );
    p.ball(32.0, 41.0, 2.5, 2.5, 0xffc83c);
    p.polygon(&[(11.0, 16.0), (19.0, 22.0), (13.0, 25.0)], 0xe8dcc0);
    p.polygon(&[(53.0, 16.0), (51.0, 25.0), (45.0, 22.0)], 0xe8dcc0);
    p.ball(18.0, 26.0, 8.0, 7.0, ARMOUR);
    p.ball(46.0, 26.0, 8.0, 7.0, ARMOUR);
    // Arms and blaster.
    p.limb((16.0, 29.0), (13.0, 40.0), 4.5, 3.5, SKIN);
    p.limb((13.0, 40.0), (25.0, 38.0), 3.5, 3.0, SKIN);
    p.limb((48.0, 29.0), (50.0, 39.0), 4.5, 3.5, SKIN);
    p.limb((50.0, 39.0), (38.0, 38.0), 3.5, 3.0, SKIN);
    p.ball(31.0, 38.0, 8.0, 5.0, METAL);
    p.ball(
        31.0,
        39.0,
        3.5,
        3.5,
        if frame == 2 { 0xffb428 } else { 0x23262f },
    );
    if frame == 2 {
        p.ball(31.0, 39.0, 2.0, 2.0, 0xfff6c0);
    }
    // Head: horns, brow, eyes and a mouth with tusks.
    p.limb((25.0, 10.0), (17.0, 3.0), 3.0, 0.8, 0xe8dcc0);
    p.limb((39.0, 10.0), (47.0, 3.0), 3.0, 0.8, 0xe8dcc0);
    p.ball(32.0, 15.0, 11.0, 10.0, SKIN);
    p.polygon(
        &[
            (23.0, 9.0),
            (32.0, 13.0),
            (41.0, 9.0),
            (39.0, 7.0),
            (25.0, 7.0),
        ],
        0x4d7d30,
    );
    for x in [27.5, 36.5] {
        p.ball(x, 14.0, 3.0, 2.3, 0xffe23c);
        p.ball(x, 14.2, 1.0, 1.6, 0x501010);
    }
    p.polygon(
        &[(26.0, 19.0), (38.0, 19.0), (36.0, 23.0), (28.0, 23.0)],
        0x3a1018,
    );
    p.polygon(&[(27.0, 23.0), (30.0, 23.0), (28.0, 18.0)], 0xf6f0dc);
    p.polygon(&[(34.0, 23.0), (37.0, 23.0), (36.0, 18.0)], 0xf6f0dc);
    p.outline();
    p
}

/// A one-eyed winged imp. Frames 0 and 1 flap.
pub fn flyer(body: u32, frame: usize) -> Picture {
    let mut p = Picture::new(64, 64);
    let tip = if frame == 0 { 10.0 } else { 42.0 };
    let wing = shade(body, 0.7);
    for side in [-1.0f32, 1.0] {
        let at = |dx: f32, y: f32| (32.0 + side * dx, y);
        p.polygon(&[at(10.0, 26.0), at(31.0, tip), at(24.0, 36.0)], wing);
        p.polygon(&[at(10.0, 28.0), at(24.0, 36.0), at(14.0, 40.0)], wing);
        p.limb(at(10.0, 26.0), at(31.0, tip), 2.2, 1.0, body);
        // Little clawed feet.
        p.limb(at(6.0, 44.0), at(9.0, 55.0), 3.0, 1.5, body);
        p.limb(at(9.0, 55.0), at(13.0, 58.0), 1.4, 0.7, 0xe8dcc0);
        p.limb(at(9.0, 21.0), at(15.0, 8.0), 3.0, 0.8, 0xe8dcc0);
    }
    p.ball(32.0, 33.0, 16.0, 16.0, body);
    p.ball(32.0, 29.0, 9.0, 8.0, 0xf6f2e4);
    p.ball(32.0, 30.0, 4.5, 4.5, 0xffb020);
    p.ball(32.0, 30.0, 1.8, 3.6, 0x1a0808);
    p.ball(29.5, 27.0, 1.5, 1.5, 0xffffff);
    p.polygon(
        &[(23.0, 39.0), (41.0, 39.0), (36.0, 46.0), (28.0, 46.0)],
        0x35101a,
    );
    for x in [26.0, 34.0] {
        p.polygon(&[(x, 39.0), (x + 4.0, 39.0), (x + 2.0, 43.0)], 0xf6f0dc);
    }
    p.outline();
    p
}

/// The held weapon, seen from behind: 0 the pistol, 1 the rapid blaster.
pub fn weapon(kind: usize) -> Picture {
    const SKIN: u32 = 0xd99a6c;
    const SLEEVE: u32 = 0x46553a;
    const GLOVE: u32 = 0x3b302c;
    const STEEL: u32 = 0x8b93a6;
    const DARK: u32 = 0x3a404e;
    let mut p = Picture::new(120, 84);
    // Right arm from the lower right corner.
    p.limb((112.0, 96.0), (80.0, 66.0), 17.0, 11.0, SLEEVE);
    p.limb((80.0, 66.0), (66.0, 58.0), 10.0, 9.0, SKIN);
    if kind == 0 {
        p.polygon(
            &[(34.0, 24.0), (44.0, 20.0), (78.0, 52.0), (60.0, 64.0)],
            STEEL,
        );
        p.polygon(
            &[(44.0, 20.0), (50.0, 22.0), (82.0, 50.0), (78.0, 52.0)],
            DARK,
        );
        p.polygon(
            &[(37.0, 26.0), (41.0, 24.0), (66.0, 52.0), (60.0, 55.0)],
            0xc2453c,
        );
        p.ball(39.0, 23.0, 4.0, 3.0, DARK);
        p.polygon(
            &[(40.0, 17.0), (43.0, 16.0), (45.0, 21.0), (41.0, 22.0)],
            DARK,
        );
    } else {
        // A second arm holds the front of the long blaster.
        p.limb((0.0, 92.0), (36.0, 54.0), 12.0, 8.0, SLEEVE);
        p.polygon(
            &[(30.0, 16.0), (48.0, 12.0), (86.0, 54.0), (56.0, 70.0)],
            DARK,
        );
        p.polygon(
            &[(38.0, 26.0), (48.0, 22.0), (76.0, 52.0), (62.0, 60.0)],
            0x3a78d0,
        );
        p.limb((29.0, 8.0), (46.0, 27.0), 4.0, 5.0, STEEL);
        p.limb((40.0, 5.0), (56.0, 23.0), 4.0, 5.0, STEEL);
        p.ball(29.0, 8.0, 3.0, 3.0, 0x16181e);
        p.ball(40.0, 5.0, 3.0, 3.0, 0x16181e);
        for i in 0..4 {
            let o = i as f32 * 6.0;
            p.limb(
                (52.0 + o, 30.0 + o),
                (60.0 + o, 26.0 + o),
                1.5,
                1.5,
                0x8fe8ff,
            );
        }
        p.ball(38.0, 51.0, 9.0, 8.0, GLOVE);
        for i in 0..3 {
            let o = i as f32 * 5.0;
            p.limb((38.0 + o, 45.0 + o), (48.0 + o, 43.0 + o), 2.8, 2.4, GLOVE);
        }
    }
    // Gloved fist with fingers around the grip.
    p.ball(67.0, 60.0, 13.0, 12.0, GLOVE);
    for i in 0..4 {
        let o = i as f32 * 4.5;
        p.limb((52.0 + o, 56.0 + o), (60.0 + o, 50.0 + o), 3.2, 3.0, GLOVE);
    }
    p.limb((70.0, 50.0), (60.0, 40.0), 4.0, 3.0, GLOVE);
    p.outline();
    p
}
