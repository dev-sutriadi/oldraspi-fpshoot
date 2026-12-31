//! Pictures painted from a few shaded shapes.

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

/// Reads a file of indexed pictures: u16 count, 256 colours as u32, then per
/// picture u16 width, u16 height and one palette index per pixel.
pub fn read_indexed(data: &[u8]) -> Vec<Picture> {
    let word = |at: usize| usize::from(u16::from_le_bytes([data[at], data[at + 1]]));
    let palette: Vec<u32> = data[2..2 + 256 * 4]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    let mut at = 2 + 256 * 4;
    (0..word(0))
        .map(|_| {
            let (w, h) = (word(at), word(at + 2));
            at += 4;
            let indices = &data[at..at + w * h];
            at += w * h;
            let px = indices.iter().map(|&i| palette[usize::from(i)]).collect();
            Picture { w, h, px }
        })
        .collect()
}

impl Picture {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![CLEAR; w * h],
        }
    }

    /// Paints every pixel for which `inside` returns a brightness.
    /// Only the pixels in the box (left, top, right, bottom) are looked at.
    fn paint(
        &mut self,
        color: u32,
        (l, t, r, b): (f32, f32, f32, f32),
        inside: impl Fn(f32, f32) -> Option<f32>,
    ) {
        let span = |a: f32, b: f32, n: usize| {
            (a.floor().max(0.0) as usize)..(b.ceil().max(0.0) as usize).min(n)
        };
        for y in span(t, b, self.h) {
            for x in span(l, r, self.w) {
                if let Some(light) = inside(x as f32 + 0.5, y as f32 + 0.5) {
                    self.px[y * self.w + x] = shade(color, light);
                }
            }
        }
    }

    /// A lit ball, stretched to the given radii. Light comes from the top left.
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: u32) {
        self.paint(color, (cx - rx, cy - ry, cx + rx, cy + ry), |x, y| {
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
    pub fn limb(&mut self, from: (f32, f32), to: (f32, f32), r0: f32, r1: f32, color: u32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = (dx * dx + dy * dy).max(0.01);
        let wide = r0.max(r1);
        let area = (
            from.0.min(to.0) - wide,
            from.1.min(to.1) - wide,
            from.0.max(to.0) + wide,
            from.1.max(to.1) + wide,
        );
        self.paint(color, area, |x, y| {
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
    pub fn polygon(&mut self, points: &[(f32, f32)], color: u32) {
        let top = points.iter().fold(f32::MAX, |m, p| m.min(p.1));
        let bottom = points.iter().fold(f32::MIN, |m, p| m.max(p.1));
        let left = points.iter().fold(f32::MAX, |m, p| m.min(p.0));
        let right = points.iter().fold(f32::MIN, |m, p| m.max(p.0));
        self.paint(color, (left, top, right, bottom), |x, y| {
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
    pub fn outline(&mut self) {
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
