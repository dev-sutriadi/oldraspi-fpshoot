//! The sprites, painted from shapes. The layout matches the planned sprite
//! sheets (3 ships x 4 poses, 5 enemies x 4 frames, 5 bosses), so drawn art
//! can take their place.

use ruztpi_common::picture::{Picture, CLEAR};

type P = (f32, f32);

fn picture(w: usize, h: usize, paint: impl Fn(&mut Picture)) -> Picture {
    let mut p = Picture::new(w, h);
    paint(&mut p);
    p.outline();
    p
}

/// Poses: level, up, down, boost.
fn ship(kind: usize, pose: usize) -> Picture {
    let (body, wing, tail): (u32, u32, u32) = [
        (0xd8e4f4, 0x3f8cff, 0xe2483d),
        (0xffd23f, 0xe8912d, 0xf4f4f4),
        (0x7fb069, 0x4b6e48, 0xffd23f),
    ][kind];
    let tilt: f32 = [0.0, -2.0, 2.0, 0.0][pose];
    let fat = [1.0, 0.75, 1.35][kind];
    picture(32, 24, |p| {
        let flame = if pose == 3 { 1.0 } else { 5.0 };
        p.polygon(&[(flame, 12.0), (8.0, 9.5), (8.0, 14.5)], 0xff9a2e);
        let far: P = (6.0, 12.0 - 11.0 + tilt.max(0.0) * 2.0);
        let near: P = (6.0, 12.0 + 11.0 + tilt.min(0.0) * 2.0);
        p.polygon(&[(10.0, 11.0), far, (13.0, far.1), (20.0, 11.0)], wing);
        p.ball(17.0, 12.0, 12.0, 4.6 * fat, body);
        p.polygon(&[(21.0, 9.0), (31.0, 12.0 + tilt), (21.0, 15.0)], body);
        p.polygon(&[(10.0, 13.0), near, (14.0, near.1), (20.0, 13.0)], wing);
        p.ball(19.0, 10.5 + tilt * 0.5, 4.0, 2.6, 0x58d0e8);
        p.limb((7.0, 12.0), (10.0, 12.0 - 6.0 * fat), 1.6, 0.8, tail);
    })
}

fn enemy(kind: usize, frame: usize) -> Picture {
    let t = frame as f32 * std::f32::consts::FRAC_PI_2;
    match kind {
        // Scout.
        0 => picture(18, 18, |p| {
            p.ball(9.0, 9.0, 7.5, 7.5, 0x47c266);
            p.ball(6.5, 9.0, 3.0, 3.0, 0xfff27a);
            p.ball(6.0, 9.0, 1.3, 1.3, 0x20202a);
            p.limb((13.0, 4.0), (16.0, 2.0 + t.sin()), 1.2, 0.8, 0x9aa0ae);
            p.limb((13.0, 14.0), (16.0, 16.0 - t.sin()), 1.2, 0.8, 0x9aa0ae);
        }),
        // Manta.
        1 => picture(24, 22, |p| {
            let flap = t.sin() * 4.0;
            p.polygon(&[(8.0, 10.0), (20.0, 2.0 + flap), (17.0, 11.0)], 0x9b5cd6);
            p.polygon(&[(8.0, 12.0), (20.0, 20.0 - flap), (17.0, 11.0)], 0x7d45b8);
            p.ball(11.0, 11.0, 9.0, 4.0, 0xb878ee);
            p.ball(6.0, 10.0, 1.8, 1.8, 0xfff27a);
        }),
        // Gunner.
        2 => picture(26, 22, |p| {
            p.limb((1.0, 11.0), (12.0, 11.0), 2.0, 2.0, 0x6a7088);
            p.ball(16.0, 11.0, 9.0, 9.0, 0xd8483d);
            p.ball(16.0, 3.0, 4.0, 2.0, 0x6a7088);
            p.ball(16.0, 19.0, 4.0, 2.0, 0x6a7088);
            let glow = if frame.is_multiple_of(2) {
                0xfff27a
            } else {
                0xff9a2e
            };
            p.ball(14.0, 11.0, 3.0, 3.0, glow);
        }),
        // Charger.
        3 => picture(22, 18, |p| {
            let flame = 19.0 + (frame % 2) as f32 * 3.0;
            p.polygon(&[(17.0, 6.0), (flame, 9.0), (17.0, 12.0)], 0xffd23f);
            p.polygon(&[(1.0, 9.0), (17.0, 3.0), (17.0, 15.0)], 0xf08a2a);
            p.polygon(&[(9.0, 7.0), (19.0, 0.5), (16.0, 8.0)], 0xc45a1a);
            p.polygon(&[(9.0, 11.0), (19.0, 17.5), (16.0, 10.0)], 0xc45a1a);
            p.ball(11.0, 9.0, 2.4, 2.4, 0x20202a);
        }),
        // Rock.
        _ => picture(30, 30, |p| {
            p.ball(15.0, 15.0, 11.0, 11.0, 0x9a8470);
            for i in 0..4 {
                let a = t * 0.5 + i as f32 * 1.6;
                p.ball(
                    15.0 + a.cos() * 9.0,
                    15.0 + a.sin() * 9.0,
                    4.0,
                    4.0,
                    0x8a7462,
                );
                p.ball(
                    15.0 + a.sin() * 4.0,
                    15.0 - a.cos() * 5.0,
                    2.0,
                    2.0,
                    0x5c4c42,
                );
            }
        }),
    }
}

/// One boss per kind of sector; the core glows in front.
fn boss(kind: usize) -> Picture {
    let (hull, trim): (u32, u32) = [
        (0x3f9a55, 0x2c6e3a),
        (0x79c4e8, 0x3f7fb0),
        (0xb08550, 0x7a5630),
        (0x9b5cd6, 0x63368f),
        (0x8a2730, 0x33232c),
    ][kind];
    picture(76, 80, |p| {
        p.polygon(
            &[(24.0, 30.0), (66.0, 2.0), (74.0, 14.0), (58.0, 36.0)],
            trim,
        );
        p.polygon(
            &[(24.0, 50.0), (66.0, 78.0), (74.0, 66.0), (58.0, 44.0)],
            trim,
        );
        p.ball(44.0, 40.0, 30.0, 22.0, hull);
        p.limb((4.0, 24.0), (36.0, 28.0), 3.0, 5.0, trim);
        p.limb((4.0, 56.0), (36.0, 52.0), 3.0, 5.0, trim);
        for i in 0..3 {
            let y = 30.0 + i as f32 * 10.0;
            p.ball(58.0 + (kind % 3) as f32 * 3.0, y, 4.0, 3.0, trim);
        }
        p.ball(26.0, 40.0, 11.0, 11.0, trim);
        p.ball(25.0, 40.0, 7.0, 7.0, 0xff5a4a);
        p.ball(23.0, 38.0, 2.5, 2.5, 0xfff27a);
    })
}

pub struct Art {
    pub ships: Vec<Picture>,
    pub enemies: Vec<Picture>,
    pub bosses: Vec<Picture>,
    pub drone: Picture,
}

impl Art {
    pub fn new() -> Self {
        Self {
            ships: (0..12).map(|i| ship(i / 4, i % 4)).collect(),
            enemies: (0..20).map(|i| enemy(i / 4, i % 4)).collect(),
            bosses: (0..5).map(boss).collect(),
            drone: picture(12, 10, |p| {
                p.ball(5.5, 5.0, 4.0, 3.5, 0xd8e4f4);
                p.ball(7.0, 5.0, 1.6, 1.6, 0x3f8cff);
                p.limb((6.0, 5.0), (11.0, 5.0), 1.0, 0.8, 0x9aa0ae);
            }),
        }
    }
}

/// Is there anything painted at all?
#[cfg(test)]
fn painted(p: &Picture) -> usize {
    p.px.iter().filter(|&&c| c != CLEAR).count()
}

/// Draws `p` centred on a point; `white` for the flash of a hit.
pub fn blit(c: &mut ruztpi_common::canvas::Canvas, p: &Picture, x: f32, y: f32, white: bool) {
    let (left, top) = (x as i32 - p.w as i32 / 2, y as i32 - p.h as i32 / 2);
    for (i, &colour) in p.px.iter().enumerate() {
        if colour != CLEAR {
            let colour = if white { 0xffffff } else { colour };
            c.dot(left + (i % p.w) as i32, top + (i / p.w) as i32, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sprite_is_painted() {
        let art = Art::new();
        for p in art.ships.iter().chain(&art.enemies).chain(&art.bosses) {
            assert!(painted(p) > 40);
        }
    }
}
