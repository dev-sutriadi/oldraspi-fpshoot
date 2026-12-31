//! The pictures, written by `assets/convert.py` from the owner's sprite sheets.

use ruztpi_common::canvas::Canvas;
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
    use ruztpi_common::canvas::{H, W};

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
        for p in &a.arenas {
            assert!(p.w == W && p.h == H && p.px.iter().all(|&c| c != CLEAR));
        }
    }
}
