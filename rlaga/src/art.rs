//! The pictures. For now everything is painted here from simple shapes; the
//! order of the poses is that of the sprite sheets that will replace them.

use crate::roster::{COUNT, ROSTER, STAGES};
use ruztpi_common::canvas::{Canvas, H, W};
use ruztpi_common::picture::{shade, Picture, CLEAR};

/// Size of a fighter's cell and the point between the feet.
const CELL: (usize, usize) = (136, 112);
const FEET: (f32, f32) = (68.0, 106.0);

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
    pub const COUNT: usize = 16;
}

pub struct Art {
    pub fighters: Vec<Vec<Picture>>,
    /// Per element three frames of flight and one of impact.
    pub shots: Vec<[Picture; 4]>,
    /// Hit, guard, dust and dizzy stars.
    pub sparks: [Picture; 4],
    pub arenas: Vec<Picture>,
}

impl Art {
    pub fn new() -> Self {
        Self {
            fighters: (0..COUNT)
                .map(|k| (0..pose::COUNT).map(|p| fighter(k, p)).collect())
                .collect(),
            shots: (0..COUNT)
                .map(|k| [0, 1, 2, 3].map(|n| shot(k, n)))
                .collect(),
            sparks: [0, 1, 2, 3].map(spark),
            arenas: (0..STAGES).map(arena).collect(),
        }
    }
}

type P = (f32, f32);

/// Joints of a pose: x forward, y up, from the point between the feet.
struct Bones {
    hip: P,
    chest: P,
    head: P,
    /// Front hand, back hand, front foot, back foot.
    hands: [P; 2],
    feet: [P; 2],
}

fn bones(kind: usize, p: usize) -> Bones {
    let b = |hip, chest, head, h0, h1, f0, f1| Bones {
        hip,
        chest,
        head,
        hands: [h0, h1],
        feet: [f0, f1],
    };
    let stand = |dy: f32| {
        b(
            (0.0, 36.0 - dy),
            (3.0, 55.0 - dy),
            (6.0, 69.0 - dy),
            (20.0, 55.0 - dy),
            (13.0, 50.0 - dy),
            (12.0, 3.0),
            (-12.0, 3.0),
        )
    };
    match (p, kind) {
        (0, _) => stand(0.0),
        (1, _) => stand(2.0),
        (2, _) => b(
            (1.0, 36.0),
            (5.0, 55.0),
            (8.0, 69.0),
            (20.0, 52.0),
            (10.0, 48.0),
            (18.0, 3.0),
            (-15.0, 6.0),
        ),
        (3, _) => b(
            (1.0, 37.0),
            (5.0, 56.0),
            (8.0, 70.0),
            (20.0, 54.0),
            (12.0, 48.0),
            (3.0, 3.0),
            (-2.0, 9.0),
        ),
        (4, _) => b(
            (0.0, 42.0),
            (3.0, 60.0),
            (6.0, 74.0),
            (17.0, 68.0),
            (-12.0, 60.0),
            (11.0, 21.0),
            (-9.0, 16.0),
        ),
        (5, _) => b(
            (-3.0, 19.0),
            (3.0, 34.0),
            (8.0, 45.0),
            (20.0, 36.0),
            (14.0, 30.0),
            (13.0, 3.0),
            (-12.0, 3.0),
        ),
        (6, _) => b(
            (-3.0, 34.0),
            (-2.0, 53.0),
            (-1.0, 66.0),
            (11.0, 66.0),
            (10.0, 56.0),
            (10.0, 3.0),
            (-13.0, 3.0),
        ),
        (7, _) => b(
            (-3.0, 34.0),
            (-9.0, 51.0),
            (-15.0, 63.0),
            (4.0, 44.0),
            (-20.0, 42.0),
            (10.0, 3.0),
            (-12.0, 3.0),
        ),
        (8, _) => b(
            (3.0, 35.0),
            (8.0, 54.0),
            (10.0, 68.0),
            (38.0, 57.0),
            (11.0, 49.0),
            (16.0, 3.0),
            (-13.0, 3.0),
        ),
        // Tirta and Salju kick, Gempa hammers, the others punch.
        (9, 1 | 5) => b(
            (2.0, 38.0),
            (-7.0, 54.0),
            (-10.0, 68.0),
            (6.0, 58.0),
            (-18.0, 50.0),
            (48.0, 54.0),
            (-2.0, 3.0),
        ),
        (9, 3) => b(
            (5.0, 31.0),
            (15.0, 47.0),
            (18.0, 60.0),
            (44.0, 38.0),
            (40.0, 34.0),
            (18.0, 3.0),
            (-14.0, 3.0),
        ),
        (9, _) => b(
            (7.0, 33.0),
            (17.0, 50.0),
            (21.0, 63.0),
            (48.0, 50.0),
            (6.0, 44.0),
            (22.0, 3.0),
            (-16.0, 3.0),
        ),
        // Getting ready for, and doing, the special move.
        (10, 0) => b(
            (-2.0, 22.0),
            (6.0, 37.0),
            (11.0, 49.0),
            (16.0, 20.0),
            (12.0, 36.0),
            (14.0, 3.0),
            (-13.0, 3.0),
        ),
        (11, 0) => b(
            (2.0, 42.0),
            (6.0, 61.0),
            (5.0, 75.0),
            (20.0, 96.0),
            (-6.0, 48.0),
            (10.0, 20.0),
            (-5.0, 8.0),
        ),
        (10, 1) => b(
            (0.0, 35.0),
            (-3.0, 54.0),
            (-6.0, 68.0),
            (-16.0, 55.0),
            (-14.0, 48.0),
            (9.0, 14.0),
            (-4.0, 3.0),
        ),
        (11, 1) => b(
            (0.0, 40.0),
            (-6.0, 55.0),
            (-8.0, 69.0),
            (-22.0, 60.0),
            (14.0, 62.0),
            (45.0, 46.0),
            (-2.0, 3.0),
        ),
        (10, 2) => b(
            (-8.0, 31.0),
            (-12.0, 49.0),
            (-10.0, 63.0),
            (4.0, 50.0),
            (-24.0, 46.0),
            (12.0, 3.0),
            (-20.0, 3.0),
        ),
        (11, 2) => b(
            (-4.0, 31.0),
            (16.0, 41.0),
            (23.0, 54.0),
            (28.0, 40.0),
            (-6.0, 36.0),
            (-10.0, 9.0),
            (-34.0, 14.0),
        ),
        (10, 3) => b(
            (-1.0, 36.0),
            (-1.0, 56.0),
            (1.0, 70.0),
            (8.0, 94.0),
            (-6.0, 93.0),
            (13.0, 3.0),
            (-13.0, 3.0),
        ),
        (11, 3) => b(
            (2.0, 24.0),
            (16.0, 33.0),
            (22.0, 43.0),
            (33.0, 5.0),
            (26.0, 5.0),
            (12.0, 3.0),
            (-16.0, 3.0),
        ),
        (10, 4) => b(
            (4.0, 34.0),
            (11.0, 52.0),
            (14.0, 66.0),
            (40.0, 54.0),
            (14.0, 48.0),
            (17.0, 3.0),
            (-14.0, 3.0),
        ),
        (11, 4) => b(
            (5.0, 34.0),
            (13.0, 52.0),
            (17.0, 66.0),
            (20.0, 47.0),
            (44.0, 60.0),
            (17.0, 3.0),
            (-14.0, 3.0),
        ),
        (10, 5) => b(
            (-4.0, 19.0),
            (0.0, 34.0),
            (4.0, 46.0),
            (12.0, 32.0),
            (-12.0, 18.0),
            (12.0, 3.0),
            (-14.0, 3.0),
        ),
        (11, 5) => b(
            (-2.0, 11.0),
            (-16.0, 24.0),
            (-17.0, 38.0),
            (-4.0, 30.0),
            (-30.0, 5.0),
            (40.0, 4.0),
            (10.0, 5.0),
        ),
        (10, 6) => b(
            (-7.0, 17.0),
            (3.0, 28.0),
            (12.0, 36.0),
            (16.0, 12.0),
            (8.0, 10.0),
            (4.0, 3.0),
            (-18.0, 3.0),
        ),
        (11, 6) => b(
            (-6.0, 36.0),
            (10.0, 46.0),
            (19.0, 55.0),
            (40.0, 48.0),
            (34.0, 38.0),
            (-14.0, 18.0),
            (-28.0, 24.0),
        ),
        (10, _) => b(
            (0.0, 32.0),
            (2.0, 48.0),
            (5.0, 60.0),
            (14.0, 58.0),
            (12.0, 44.0),
            (7.0, 3.0),
            (-9.0, 3.0),
        ),
        (11, _) => b(
            (4.0, 38.0),
            (6.0, 57.0),
            (8.0, 71.0),
            (20.0, 70.0),
            (-12.0, 46.0),
            (24.0, 24.0),
            (-5.0, 3.0),
        ),
        (12, _) => b(
            (3.0, 33.0),
            (8.0, 51.0),
            (10.0, 65.0),
            (32.0, 52.0),
            (31.0, 46.0),
            (17.0, 3.0),
            (-14.0, 3.0),
        ),
        (13, _) => b(
            (-2.0, 26.0),
            (-16.0, 35.0),
            (-28.0, 41.0),
            (-6.0, 52.0),
            (-24.0, 56.0),
            (20.0, 30.0),
            (14.0, 18.0),
        ),
        (14, _) => b(
            (2.0, 6.0),
            (-16.0, 6.0),
            (-31.0, 6.0),
            (-8.0, 4.0),
            (-22.0, 4.0),
            (30.0, 5.0),
            (27.0, 4.0),
        ),
        _ => b(
            (0.0, 37.0),
            (0.0, 57.0),
            (1.0, 71.0),
            (13.0, 95.0),
            (-12.0, 40.0),
            (10.0, 3.0),
            (-10.0, 3.0),
        ),
    }
}

/// Where a limb of two equal parts bends; `side` picks the direction.
fn bend(from: P, to: P, length: f32, side: f32) -> P {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let d = (dx * dx + dy * dy).sqrt().max(0.1);
    let out = ((length * length - d * d).max(0.0)).sqrt() / 2.0 * side;
    (
        (from.0 + to.0) / 2.0 - dy / d * out,
        (from.1 + to.1) / 2.0 + dx / d * out,
    )
}

struct Look {
    skin: u32,
    hair: u32,
    top: u32,
    legs: u32,
    glove: u32,
    /// Thickness of body and limbs.
    bulk: f32,
}

fn look(kind: usize) -> Look {
    let l = |skin, hair, top, legs, glove, bulk| Look {
        skin,
        hair,
        top,
        legs,
        glove,
        bulk,
    };
    match kind {
        0 => l(0xe0a070, 0x2a2024, 0xe2502a, 0x34303c, 0xf4ead8, 1.0),
        1 => l(0xf0b88c, 0x2c2234, 0x3a86e0, 0x28406c, 0xf0b88c, 0.88),
        2 => l(0xe8b48a, 0xd4dce4, 0x7fd0a0, 0x6c7480, 0xe8b48a, 0.88),
        3 => l(0xc88858, 0x6a4022, 0xa87038, 0x6c5236, 0x98948c, 1.4),
        4 => l(0xf0b88c, 0xffd83a, 0x3c3c48, 0x34343e, 0xc8d0d8, 0.88),
        5 => l(0xf6d4c0, 0xf4f8fc, 0xa4d4f0, 0x30508c, 0xf6d4c0, 0.92),
        6 => l(0x9cb070, 0x2e6034, 0x7a4498, 0x3e5a34, 0xc8d0d8, 0.95),
        _ => l(0x4a3c54, 0x3a3442, 0x4c4456, 0x3c3646, 0xb02838, 1.2),
    }
}

fn fighter(kind: usize, p: usize) -> Picture {
    let mut pic = Picture::new(CELL.0, CELL.1);
    let (b, l) = (bones(kind, p), look(kind));
    let at = |q: P| (FEET.0 + q.0, FEET.1 - q.1);
    let w = l.bulk;
    let (arm, leg) = (36.0, 41.0);
    let accent = ROSTER[kind].color;
    let shoulder = (b.chest.0, b.chest.1 + 2.0);

    // Behind the body: cape, scarf or ponytail.
    match kind {
        7 => {
            let low = (b.hip.0 - 24.0, (b.hip.1 - 24.0).max(3.0));
            pic.limb(
                at((b.chest.0 - 4.0, b.chest.1)),
                at(low),
                6.0,
                12.0,
                0x5c1c30,
            );
        }
        5 => {
            let low = (b.hip.0 - 10.0, (b.hip.1 - 16.0).max(3.0));
            pic.limb(at(b.hip), at(low), 6.0, 8.0, shade(l.top, 0.85));
        }
        6 => {
            let low = (b.hip.0 - 14.0, (b.hip.1 - 10.0).max(3.0));
            pic.limb(at(b.chest), at(low), 7.0, 9.0, 0x5c3478);
        }
        2 => pic.limb(
            at(shoulder),
            at((b.chest.0 - 26.0, b.chest.1 - 4.0)),
            3.0,
            4.5,
            0xf0fff6,
        ),
        1 => pic.limb(
            at((b.head.0 - 5.0, b.head.1 + 4.0)),
            at((b.head.0 - 20.0, (b.head.1 - 12.0).max(3.0))),
            4.0,
            2.0,
            l.hair,
        ),
        _ => {}
    }
    let limbs = |pic: &mut Picture, i: usize, dim: f32| {
        let knee = bend(b.hip, b.feet[i], leg, 1.0);
        pic.limb(at(b.hip), at(knee), 5.6 * w, 4.6 * w, shade(l.legs, dim));
        pic.limb(
            at(knee),
            at(b.feet[i]),
            4.6 * w,
            3.4 * w,
            shade(l.legs, dim),
        );
        let toe = (b.feet[i].0 + 5.0, b.feet[i].1);
        pic.limb(
            at(b.feet[i]),
            at(toe),
            3.2 * w,
            2.6 * w,
            shade(0x4a4048, dim),
        );
    };
    let hand = |pic: &mut Picture, i: usize, dim: f32| {
        let elbow = bend(shoulder, b.hands[i], arm, -1.0);
        let sleeve = if kind == 0 { l.skin } else { l.top };
        pic.limb(
            at(shoulder),
            at(elbow),
            4.4 * w,
            3.6 * w,
            shade(sleeve, dim),
        );
        pic.limb(
            at(elbow),
            at(b.hands[i]),
            3.6 * w,
            3.0 * w,
            shade(l.skin, dim),
        );
        let (x, y) = at(b.hands[i]);
        pic.ball(x, y, 4.2 * w, 4.0 * w, shade(l.glove, dim));
        if kind == 6 {
            for d in [-3.0, 0.0, 3.0] {
                pic.limb((x, y + d), (x + 9.0, y + d * 1.4), 1.3, 0.7, 0xdce4ec);
            }
        }
    };
    limbs(&mut pic, 1, 0.75);
    hand(&mut pic, 1, 0.75);
    pic.limb(at(b.hip), at(b.chest), 7.0 * w, 9.0 * w, l.top);
    pic.limb(
        at((b.hip.0 - 5.0, b.hip.1 + 3.0)),
        at((b.hip.0 + 5.0, b.hip.1 + 3.0)),
        2.4 * w,
        2.4 * w,
        accent,
    );
    limbs(&mut pic, 0, 1.0);

    // Head: hair behind, face to the front, then what each one wears.
    let (x, y) = at(b.head);
    pic.ball(x - 1.5, y - 1.5, 9.0, 9.5, l.hair);
    pic.ball(x + 2.0, y + 1.0, 7.0, 7.5, l.skin);
    match kind {
        0 => {
            pic.limb((x - 8.0, y - 3.0), (x + 7.0, y - 3.0), 1.7, 1.7, 0xf02c2c);
            pic.limb((x - 8.0, y - 3.0), (x - 17.0, y + 1.0), 1.6, 1.0, 0xf02c2c);
        }
        3 => pic.ball(x + 3.0, y + 6.0, 7.0, 5.5, l.hair),
        4 => {
            for d in [-7.0, -1.0, 5.0] {
                pic.limb(
                    (x + d * 0.6, y - 5.0),
                    (x + d - 3.0, y - 15.0),
                    3.0,
                    0.8,
                    l.hair,
                );
            }
        }
        6 => pic.limb((x - 5.0, y - 5.0), (x + 7.0, y - 4.0), 5.0, 3.0, l.hair),
        7 => {
            pic.ball(x, y - 1.0, 9.0, 9.0, 0x3a3442);
            pic.limb((x - 5.0, y - 6.0), (x - 9.0, y - 17.0), 2.6, 0.8, 0xd8c8a8);
            pic.limb((x + 4.0, y - 7.0), (x + 8.0, y - 18.0), 2.6, 0.8, 0xd8c8a8);
        }
        _ => {}
    }
    let eye = if kind == 7 { 0xe070ff } else { 0x201820 };
    pic.ball(x + 5.5, y, 1.5, 2.0, eye);
    if kind == 3 {
        let (x, y) = at(shoulder);
        pic.ball(x, y - 3.0, 12.0, 8.0, 0x98948c);
    }
    hand(&mut pic, 0, 1.0);
    pic.outline();
    pic
}

fn shot(kind: usize, frame: usize) -> Picture {
    let mut p = Picture::new(36, 36);
    let c = ROSTER[kind].color;
    let light = shade(c, 1.6);
    let n = frame as f32;
    if frame == 3 {
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            p.limb(
                (18.0, 18.0),
                (18.0 + a.cos() * 15.0, 18.0 + a.sin() * 15.0),
                4.0,
                1.2,
                c,
            );
        }
        p.ball(18.0, 18.0, 6.0, 6.0, light);
        return p;
    }
    match kind {
        1 => {
            p.limb((6.0, 28.0), (24.0, 22.0), 6.0, 8.0, c);
            p.limb((24.0, 16.0 - n), (30.0, 14.0 + n), 4.0, 2.5, 0xd8f4ff);
        }
        2 => {
            p.limb((14.0, 6.0 + n), (25.0, 18.0), 1.5, 3.5, c);
            p.limb((25.0, 18.0), (14.0, 30.0 - n), 3.5, 1.5, light);
        }
        3 => {
            p.ball(18.0, 18.0, 10.0, 9.0 + n * 0.5, c);
            p.ball(14.0 + n * 3.0, 15.0, 2.5, 2.0, shade(c, 0.6));
        }
        4 => {
            let j = [4.0, -4.0, 2.0][frame];
            p.limb((3.0, 18.0), (13.0, 18.0 + j), 2.0, 2.5, c);
            p.limb((13.0, 18.0 + j), (22.0, 18.0 - j), 2.5, 2.5, light);
            p.limb((22.0, 18.0 - j), (33.0, 18.0), 2.5, 1.0, c);
        }
        5 => {
            p.limb((4.0, 18.0), (22.0, 18.0), 1.5, 4.5, c);
            p.limb((22.0, 18.0), (33.0, 18.0), 4.5, 0.6, light);
        }
        6 => {
            let a = n * 0.9;
            p.ball(18.0, 18.0, 6.5, 6.5, c);
            p.limb(
                (18.0, 18.0),
                (18.0 + a.cos() * 11.0, 18.0 - a.sin() * 11.0),
                2.5,
                2.0,
                0xd8e8d0,
            );
        }
        _ => {
            p.limb((5.0 + n, 18.0), (20.0, 18.0), 2.0, 8.0, shade(c, 0.7));
            p.ball(22.0, 18.0, 9.0, 9.0 - n * 0.5, c);
            p.ball(23.0, 18.0, 5.0, 5.0, light);
        }
    }
    p
}

fn spark(n: usize) -> Picture {
    let mut p = Picture::new(30, 30);
    let ray = |p: &mut Picture, c: u32, count: usize, r: f32| {
        for i in 0..count {
            let a = i as f32 * std::f32::consts::TAU / count as f32 + 0.3;
            p.limb(
                (15.0, 15.0),
                (15.0 + a.cos() * r, 15.0 + a.sin() * r),
                3.0,
                0.8,
                c,
            );
        }
    };
    match n {
        0 => {
            ray(&mut p, 0xffd23f, 7, 13.0);
            p.ball(15.0, 15.0, 5.0, 5.0, 0xffffff);
        }
        1 => ray(&mut p, 0x6cc4ff, 5, 9.0),
        2 => {
            p.ball(8.0, 22.0, 6.0, 4.0, 0xb8a890);
            p.ball(20.0, 23.0, 7.0, 4.0, 0xc8b8a0);
        }
        _ => {
            for (x, y) in [(6.0, 15.0), (15.0, 11.0), (24.0, 15.0)] {
                p.ball(x, y, 2.5, 2.5, 0xffe45c);
            }
        }
    }
    p
}

/// Top of the floor in every arena.
const FLOOR: usize = 194;

fn arena(n: usize) -> Picture {
    let mut p = Picture::new(W, H);
    // Sky at the top, sky at the horizon, far shapes, near shapes, floor.
    let (top, low, far, near, floor) = [
        (0x3a2450, 0xd87848, 0x6c4058, 0x44304a, 0x5a4a52),
        (0x4a6484, 0xc8a884, 0x8c6c54, 0x64483a, 0x7a5c44),
        (0x0c1024, 0x3a2a5c, 0x1c2040, 0x282c50, 0x34384c),
        (0x3a5880, 0xa8c8e0, 0x7c9cc0, 0x5c7ca4, 0x90b4cc),
        (0x1c2c24, 0x587050, 0x304838, 0x20342a, 0x344030),
        (0x100814, 0x34183c, 0x241430, 0x1a0e24, 0x2c2034),
    ][n];
    let mix = |a: u32, b: u32, t: f32| {
        let ch = |s: u32| {
            let (a, b) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
            ((a + (b - a) * t) as u32) << s
        };
        ch(16) | ch(8) | ch(0)
    };
    for y in 0..H {
        let c = if y < FLOOR {
            // In bands, as on old consoles.
            mix(top, low, (y / 12 * 12) as f32 / FLOOR as f32)
        } else {
            shade(floor, 0.75 + (y - FLOOR) as f32 / 110.0)
        };
        p.px[y * W..][..W].fill(c);
    }
    let f = FLOOR as f32;
    let peak = |p: &mut Picture, x: f32, w: f32, h: f32, c: u32| {
        p.polygon(&[(x - w, f), (x, f - h), (x + w, f)], c);
    };
    let block = |p: &mut Picture, x: f32, w: f32, h: f32, c: u32| {
        p.polygon(&[(x, f - h), (x + w, f - h), (x + w, f), (x, f)], c);
    };
    match n {
        0 | 1 | 3 => {
            for (x, w, h) in [
                (40.0, 90.0, 90.0),
                (170.0, 110.0, 70.0),
                (290.0, 80.0, 105.0),
            ] {
                peak(&mut p, x, w, h, far);
            }
            for (x, w, h) in [(0.0, 60.0, 46.0), (110.0, 70.0, 34.0), (240.0, 80.0, 44.0)] {
                peak(&mut p, x, w, h, near);
            }
            if n == 0 {
                // A small temple.
                for x in [118.0, 146.0, 174.0, 202.0] {
                    block(&mut p, x, 8.0, 58.0, 0x8c4038);
                }
                p.polygon(
                    &[
                        (96.0, 138.0),
                        (122.0, 118.0),
                        (206.0, 118.0),
                        (232.0, 138.0),
                    ],
                    0x5c2c38,
                );
            }
        }
        2 => {
            for i in 0..11 {
                let h = 50.0 + ((i * 37) % 70) as f32;
                let x = i as f32 * 30.0;
                block(&mut p, x, 27.0, h, if i % 2 == 0 { far } else { near });
                for j in 0..(h as usize / 12) {
                    let lit = [0xe8c050, 0x50c8e8, 0xe05090][(i + j) % 3];
                    if (i * 5 + j * 3) % 4 != 0 {
                        block(&mut p, x + 5.0 + (j % 2) as f32 * 11.0, 4.0, 0.0, near);
                        let y = f - h + 6.0 + j as f32 * 12.0;
                        p.ball(x + 7.0 + (j % 2) as f32 * 11.0, y, 1.8, 1.8, lit);
                    }
                }
            }
        }
        4 => {
            for i in 0..9 {
                let x = 12.0 + i as f32 * 38.0;
                let c = if i % 2 == 0 { far } else { near };
                p.limb((x, f), (x + 8.0, 60.0), 7.0, 4.0, c);
                p.ball(x + 8.0, 50.0 + (i % 3) as f32 * 10.0, 30.0, 18.0, c);
            }
        }
        _ => {
            for i in 0..6 {
                let x = 6.0 + i as f32 * 58.0;
                block(&mut p, x, 18.0, 160.0, far);
                p.limb((x + 38.0, 128.0), (x + 38.0, 118.0), 4.0, 1.5, 0xb060ff);
                p.limb((x + 38.0, 146.0), (x + 38.0, 132.0), 2.0, 2.0, 0x4a3a50);
            }
            block(&mut p, 136.0, 48.0, 84.0, near);
            block(&mut p, 144.0, 32.0, 70.0, 0x4c1c34);
        }
    }
    p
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
        Tint::White => 0xffffff,
        Tint::Ice => half(c) + half(0xa0dcff),
        Tint::Poison => half(c) + half(0x60b030),
        Tint::Other => (c >> 8 & 0xffff) | (c & 0xff) << 16,
    }
}

/// Draws a fighter's picture with the feet on (x, y), mirrored when it looks left.
pub fn stand(c: &mut Canvas, p: &Picture, x: i32, y: i32, left: bool, tint: Tint) {
    let feet = (FEET.0 as i32, FEET.1 as i32);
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
        assert_eq!((a.fighters.len(), a.shots.len(), a.arenas.len()), (8, 8, 6));
        for p in a.fighters.iter().flatten() {
            assert!(p.px.iter().filter(|&&c| c != CLEAR).count() > 900);
        }
        for p in &a.arenas {
            assert!(p.w == W && p.h == H && p.px.iter().all(|&c| c != CLEAR));
        }
    }
}
