//! The pictures, written by `assets/convert.py` from the owner's sprite sheets.

use ruztpi_common::canvas::{Canvas, H, W};
use ruztpi_common::picture::{read_indexed, Picture, CLEAR};

/// Places of the poses in a fighter's file.
pub mod pose {
    pub const STAND: usize = 0;
    pub const WALK: usize = 2;
    pub const JUMP: usize = 4;
    pub const CROUCH: usize = 5;
    pub const GUARD: usize = 6;
    pub const HURT: usize = 7;
    pub const JAB: usize = 8;
    pub const HEAVY: usize = 9;
    pub const READY: usize = 10;
    pub const SPECIAL: usize = 11;
    pub const CAST: usize = 12;
    pub const FALL: usize = 13;
    pub const DOWN: usize = 14;
    pub const WIN: usize = 15;
    /// Knees bent, before and after a big move.
    pub const BENT: usize = 16;
}

pub struct Art {
    /// In the order of the roster.
    pub fighters: Vec<Vec<Picture>>,
    /// Four per element: three of flight, growing, and one of impact. Then
    /// hit, guard, dust and dizzy stars.
    pub effects: Vec<Picture>,
    pub arenas: Vec<Picture>,
    /// Four pictures for the great move of each element, in the order of the
    /// roster.
    pub great: Vec<Vec<Soft>>,
    /// The same for the shields; Kelam's is the cloak.
    pub shields: Vec<Vec<Soft>>,
    /// Steam, blast, shock and shatter.
    pub reactions: Vec<Vec<Soft>>,
}

/// A picture with soft edges: 0xAARRGGBB per pixel.
pub struct Soft {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

fn read_soft(mut data: &[u8]) -> Vec<Vec<Soft>> {
    fn take<'a>(data: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (head, rest) = data.split_at(n);
        *data = rest;
        head
    }
    let mut moves = Vec::new();
    while !data.is_empty() {
        let palette: Vec<u32> = take(&mut data, 1024)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&c| u32::from_le_bytes(c))
            .collect();
        let pictures = (0..4).map(|_| {
            let size = take(&mut data, 4);
            let w = usize::from(u16::from_le_bytes([size[0], size[1]]));
            let h = usize::from(u16::from_le_bytes([size[2], size[3]]));
            let (index, alpha) = (take(&mut data, w * h), take(&mut data, w * h));
            let px = index
                .iter()
                .zip(alpha)
                .map(|(&i, &a)| u32::from(a) << 24 | palette[usize::from(i)])
                .collect();
            Soft { w, h, px }
        });
        moves.push(pictures.collect());
    }
    moves
}

/// Draws a soft picture with its left top corner on (l, t), let through by
/// `opacity` out of 256, mirrored when it looks left.
pub fn blend(c: &mut Canvas, p: &Soft, l: i32, t: i32, left: bool, opacity: u32) {
    for row in 0..p.h {
        let y = t + row as i32;
        if !(0..H as i32).contains(&y) {
            continue;
        }
        for col in 0..p.w {
            let x = l + col as i32;
            let from = if left { p.w - 1 - col } else { col };
            let colour = p.px[row * p.w + from];
            let a = ((colour >> 24) * opacity) >> 8;
            if a < 8 || !(0..W as i32).contains(&x) {
                continue;
            }
            let under = &mut c.px[y as usize * W + x as usize];
            // Red and blue are mixed in one go, then green.
            let mix = |mask: u32| ((colour & mask) * a + (*under & mask) * (255 - a)) >> 8 & mask;
            *under = mix(0xff00ff) | mix(0x00ff00);
        }
    }
}

pub const HIT: usize = 32;
pub const GUARD: usize = 33;
pub const DUST: usize = 34;
pub const STARS: usize = 35;

impl Art {
    pub fn new() -> Self {
        let fighters = [
            &include_bytes!("../assets/bara.bin")[..],
            include_bytes!("../assets/tirta.bin"),
            include_bytes!("../assets/bayu.bin"),
            include_bytes!("../assets/gempa.bin"),
            include_bytes!("../assets/kilat.bin"),
            include_bytes!("../assets/salju.bin"),
            include_bytes!("../assets/racun.bin"),
            include_bytes!("../assets/kelam.bin"),
        ];
        let arenas = [
            &include_bytes!("../assets/arena0.bin")[..],
            include_bytes!("../assets/arena1.bin"),
            include_bytes!("../assets/arena2.bin"),
            include_bytes!("../assets/arena3.bin"),
            include_bytes!("../assets/arena4.bin"),
            include_bytes!("../assets/arena5.bin"),
        ];
        Self {
            fighters: fighters.into_iter().map(read_indexed).collect(),
            effects: read_indexed(include_bytes!("../assets/effects.bin")),
            arenas: arenas.into_iter().flat_map(read_indexed).collect(),
            great: read_soft(include_bytes!("../assets/great.bin")),
            shields: read_soft(include_bytes!("../assets/shield.bin")),
            reactions: read_soft(include_bytes!("../assets/react.bin")),
        }
    }
}

/// How a fighter is drawn, besides the picture itself.
#[derive(Clone, Copy, PartialEq)]
pub enum Tint {
    None,
    White,
    Ice,
    Poison,
    /// Second player with the same fighter.
    Other,
}

fn tinted(c: u32, tint: Tint) -> u32 {
    let half = |c: u32| c >> 1 & 0x7f7f7f;
    match tint {
        Tint::None => c,
        Tint::White => half(c) + 0x808080,
        Tint::Ice => half(c) + half(0xa0dcff),
        Tint::Poison => half(c) + half(0x60b030),
        Tint::Other => half(c) + half(half(c) & 0x00ffff) + (half(c) & 0xff) / 2,
    }
}

/// Draws a fighter's picture with the feet on (x, y), mirrored when it looks left.
pub fn stand(c: &mut Canvas, p: &Picture, x: i32, y: i32, left: bool, tint: Tint) {
    let feet = (p.w as i32 / 2, p.h as i32);
    for (i, &colour) in p.px.iter().enumerate() {
        if colour != CLEAR {
            let along = (i % p.w) as i32 - feet.0;
            let row = (i / p.w) as i32 - feet.1;
            c.dot(
                x + if left { -along } else { along },
                y + row,
                tinted(colour, tint),
            );
        }
    }
}

/// Draws a picture centred on a point.
pub fn centred(c: &mut Canvas, p: &Picture, x: i32, y: i32, left: bool) {
    let (l, t) = (x - p.w as i32 / 2, y - p.h as i32 / 2);
    for (i, &colour) in p.px.iter().enumerate() {
        if colour != CLEAR {
            let along = (i % p.w) as i32;
            let along = if left { p.w as i32 - 1 - along } else { along };
            c.dot(l + along, t + (i / p.w) as i32, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_there() {
        let a = Art::new();
        assert_eq!(
            (a.fighters.len(), a.effects.len(), a.arenas.len()),
            (8, 36, 6)
        );
        assert!(a.fighters.iter().all(|f| f.len() == 17));
        for p in a.fighters.iter().flatten().chain(&a.effects) {
            assert!(p.px.iter().filter(|&&c| c != CLEAR).count() > 80);
        }
        assert_eq!(
            (a.great.len(), a.shields.len(), a.reactions.len()),
            (8, 8, 4)
        );
        assert!(a.great.iter().all(|m| m.len() == 4));
        for p in a
            .great
            .iter()
            .chain(&a.shields)
            .chain(&a.reactions)
            .flatten()
        {
            assert!(p.px.iter().filter(|&&c| c >> 24 > 40).count() > 40);
        }
        for p in &a.arenas {
            assert!(p.w == W && p.h == H && p.px.iter().all(|&c| c != CLEAR));
        }
    }
}
