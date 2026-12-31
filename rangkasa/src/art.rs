//! The pictures, written by `assets/convert.py` from the owner's sprite sheets.

use ruztpi_common::canvas::{Canvas, H, W};
use ruztpi_common::picture::{Picture, CLEAR};

fn read(data: &[u8]) -> Vec<Picture> {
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
            let px = data[at..at + w * h]
                .iter()
                .map(|&i| palette[usize::from(i)])
                .collect();
            at += w * h;
            Picture { w, h, px }
        })
        .collect()
}

/// `count` pictures off the front of the list.
fn take(all: &mut Vec<Picture>, count: usize) -> Vec<Picture> {
    all.drain(..count).collect()
}

pub struct Art {
    /// Three ships, each: level, up, down, boost.
    pub ships: Vec<Picture>,
    /// Scout, manta, gunner, charger and rock, four frames each.
    pub enemies: Vec<Picture>,
    pub bosses: Vec<Picture>,
    /// Plain, piercing, explosive, ice.
    pub bolts: Vec<Picture>,
    pub missiles: Vec<Picture>,
    pub orbs: Vec<Picture>,
    pub blasts: Vec<Picture>,
    pub coins: Vec<Picture>,
    /// Repair, bomb, shield, wingman.
    pub items: Vec<Picture>,
    /// One wide, repeating sky per kind of sector.
    pub skies: Vec<Picture>,
}

impl Art {
    pub fn new() -> Self {
        let mut effects = read(include_bytes!("../assets/effects.bin"));
        let skies = [
            &include_bytes!("../assets/back0.bin")[..],
            &include_bytes!("../assets/back1.bin")[..],
            &include_bytes!("../assets/back2.bin")[..],
            &include_bytes!("../assets/back3.bin")[..],
            &include_bytes!("../assets/back4.bin")[..],
        ];
        Self {
            ships: read(include_bytes!("../assets/ships.bin")),
            enemies: read(include_bytes!("../assets/enemies.bin")),
            bosses: read(include_bytes!("../assets/bosses.bin")),
            bolts: take(&mut effects, 4),
            missiles: take(&mut effects, 4),
            orbs: take(&mut effects, 4),
            blasts: take(&mut effects, 4),
            coins: take(&mut effects, 4),
            items: take(&mut effects, 4),
            skies: skies.into_iter().flat_map(read).collect(),
        }
    }
}

/// Draws `p` centred on a point; `white` for the flash of a hit.
pub fn blit(c: &mut Canvas, p: &Picture, x: f32, y: f32, white: bool) {
    let (left, top) = (x as i32 - p.w as i32 / 2, y as i32 - p.h as i32 / 2);
    for (i, &colour) in p.px.iter().enumerate() {
        if colour != CLEAR {
            let colour = if white { 0xffffff } else { colour };
            c.dot(left + (i % p.w) as i32, top + (i / p.w) as i32, colour);
        }
    }
}

/// Draws `p` centred and stretched to `size` across.
pub fn blit_sized(c: &mut Canvas, p: &Picture, x: f32, y: f32, size: f32) {
    let w = (size as usize).max(1);
    let h = (w * p.h / p.w).max(1);
    let (left, top) = (x as i32 - w as i32 / 2, y as i32 - h as i32 / 2);
    for j in 0..h {
        for i in 0..w {
            let colour = p.px[j * p.h / h * p.w + i * p.w / w];
            if colour != CLEAR {
                c.dot(left + i as i32, top + j as i32, colour);
            }
        }
    }
}

/// Fills the frame with the sky, scrolled `shift` pixels and repeating.
pub fn scroll(c: &mut Canvas, sky: &Picture, shift: usize) {
    let shift = shift % sky.w;
    let first = (sky.w - shift).min(W);
    for y in 0..H.min(sky.h) {
        let row = &sky.px[y * sky.w..][..sky.w];
        let out = &mut c.px[y * W..][..W];
        out[..first].copy_from_slice(&row[shift..shift + first]);
        out[first..].copy_from_slice(&row[..W - first]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_there() {
        let a = Art::new();
        assert_eq!(
            (
                a.ships.len(),
                a.enemies.len(),
                a.bosses.len(),
                a.skies.len()
            ),
            (12, 20, 5, 5)
        );
        assert_eq!(a.items.len(), 4);
        for p in a.ships.iter().chain(&a.enemies).chain(&a.bosses) {
            assert!(p.px.iter().filter(|&&c| c != CLEAR).count() > 40);
        }
        for s in &a.skies {
            assert_eq!((s.w, s.h), (1152, H));
            assert!(s.px.iter().all(|&c| c != CLEAR));
        }
    }
}
