//! Pictures of the hunting game: the animals, the five places and what the
//! animals hide behind. All original art, painted once from shaded shapes.

use crate::hunt::{Animal, Spot, STAGES, WORLD_W};
use ruztpi_common::picture::{shade, Picture, CLEAR};

const WHITE: u32 = 0xf4f0e4;
const BLACK: u32 = 0x17141a;

fn eye(p: &mut Picture, x: f32, y: f32, r: f32) {
    p.ball(x, y, r, r, WHITE);
    p.ball(x + r * 0.2, y, r * 0.55, r * 0.55, BLACK);
}

/// A curved stick through the points, thinning from r0 to r1.
fn chain(p: &mut Picture, points: &[(f32, f32)], r0: f32, r1: f32, color: u32) {
    let n = (points.len() - 1) as f32;
    for (i, pair) in points.windows(2).enumerate() {
        let r = |k: f32| r0 + (r1 - r0) * k / n;
        p.limb(pair[0], pair[1], r(i as f32), r(i as f32 + 1.0), color);
    }
}

fn coil(p: &mut Picture, body: u32, band: Option<u32>) {
    let dark = shade(body, 0.75);
    p.ball(31.0, 53.0, 24.0, 9.0, dark);
    p.ball(31.0, 46.0, 19.0, 8.0, body);
    p.ball(31.0, 41.0, 13.0, 6.0, dark);
    if let Some(band) = band {
        for x in [15.0, 27.0, 39.0, 49.0] {
            p.limb((x, 49.0), (x - 3.0, 58.0), 2.6, 2.6, band);
        }
        for y in [37.0, 29.0, 21.0] {
            p.limb((26.0, y), (37.0, y - 1.0), 2.0, 2.0, band);
        }
    }
}

fn snake(body: u32, belly: u32, band: Option<u32>, horns: bool, hood: bool) -> Picture {
    let mut p = Picture::new(64, 64);
    if hood {
        p.ball(32.0, 24.0, 16.0, 17.0, shade(body, 0.85));
    }
    chain(
        &mut p,
        &[(34.0, 43.0), (30.0, 34.0), (31.0, 24.0), (35.0, 15.0)],
        7.5,
        6.0,
        body,
    );
    p.limb((33.0, 40.0), (33.0, 22.0), 3.0, 3.0, belly);
    coil(&mut p, body, band);
    p.ball(39.0, 12.0, 12.0, 8.0, body);
    if horns {
        p.limb((35.0, 7.0), (33.0, 1.0), 2.0, 0.6, 0xd8c8a0);
        p.limb((43.0, 7.0), (45.0, 1.0), 2.0, 0.6, 0xd8c8a0);
        // The rattle.
        for i in 0..4 {
            p.ball(55.0 + i as f32, 50.0 - i as f32 * 5.0, 3.0, 2.6, 0xc9a86a);
        }
    }
    eye(&mut p, 42.0, 10.0, 3.0);
    p.limb((50.0, 15.0), (57.0, 18.0), 0.9, 0.9, 0xd83040);
    p.limb((57.0, 18.0), (61.0, 16.0), 0.7, 0.5, 0xd83040);
    p.limb((57.0, 18.0), (60.0, 22.0), 0.7, 0.5, 0xd83040);
    p.polygon(&[(45.0, 16.0), (49.0, 16.0), (47.0, 22.0)], WHITE);
    p
}

fn scorpion() -> Picture {
    const C: u32 = 0x7a3f22;
    let mut p = Picture::new(64, 64);
    for (i, x) in [20.0, 28.0, 36.0, 44.0].into_iter().enumerate() {
        let out = i as f32 * 3.0 - 5.0;
        chain(
            &mut p,
            &[(x, 46.0), (x + out, 52.0), (x + out * 1.6, 61.0)],
            2.4,
            1.4,
            shade(C, 0.8),
        );
    }
    chain(
        &mut p,
        &[
            (20.0, 45.0),
            (9.0, 37.0),
            (7.0, 24.0),
            (13.0, 13.0),
            (25.0, 9.0),
        ],
        7.0,
        3.5,
        C,
    );
    p.ball(28.0, 11.0, 5.0, 4.5, 0x9c5030);
    p.limb((31.0, 13.0), (35.0, 23.0), 2.6, 0.5, 0xffb428);
    p.ball(30.0, 45.0, 17.0, 10.0, C);
    for (from, to) in [((42.0, 42.0), (50.0, 32.0)), ((43.0, 48.0), (54.0, 46.0))] {
        p.limb(from, to, 3.5, 3.0, C);
        p.ball(to.0 + 4.0, to.1 - 2.0, 7.0, 5.5, 0x9c5030);
        p.limb(
            (to.0 + 6.0, to.1 - 5.0),
            (to.0 + 9.0, to.1 - 12.0),
            2.2,
            0.6,
            C,
        );
    }
    eye(&mut p, 40.0, 40.0, 2.4);
    p
}

fn tarantula() -> Picture {
    const C: u32 = 0x35282c;
    let mut p = Picture::new(64, 64);
    for side in [-1.0f32, 1.0] {
        for (i, (kx, ky, fx, fy)) in [
            (18.0, 15.0, 28.0, 30.0),
            (25.0, 27.0, 30.0, 45.0),
            (24.0, 40.0, 28.0, 57.0),
            (15.0, 47.0, 18.0, 61.0),
        ]
        .into_iter()
        .enumerate()
        {
            let hip = (32.0 + side * 7.0, 34.0 + i as f32 * 3.0);
            let knee = (32.0 + side * kx, ky);
            let foot = (32.0 + side * fx, fy);
            p.limb(hip, knee, 3.4, 2.8, C);
            p.limb(knee, foot, 2.8, 1.4, C);
            p.ball(knee.0, knee.1, 3.0, 3.0, 0xc0602a);
        }
    }
    p.ball(32.0, 27.0, 12.0, 11.0, C);
    p.ball(32.0, 43.0, 13.0, 13.0, 0x4a2e30);
    p.ball(32.0, 45.0, 5.0, 7.0, 0xc0602a);
    for x in [27.0, 37.0] {
        eye(&mut p, x, 25.0, 2.6);
        p.limb(
            (x, 31.0),
            (32.0 + (x - 32.0) * 0.4, 38.0),
            2.2,
            0.6,
            0xd8c8a0,
        );
    }
    p
}

fn centipede() -> Picture {
    const C: u32 = 0xb8441e;
    let mut p = Picture::new(64, 64);
    let body = [
        (8.0, 56.0),
        (17.0, 53.0),
        (26.0, 55.0),
        (35.0, 51.0),
        (40.0, 43.0),
        (35.0, 36.0),
        (31.0, 28.0),
        (36.0, 20.0),
        (43.0, 15.0),
    ];
    for &(x, y) in &body[..8] {
        p.limb((x, y), (x - 8.0, y + 6.0), 1.6, 0.8, 0xf0b030);
        p.limb((x, y), (x + 9.0, y + 4.0), 1.6, 0.8, 0xf0b030);
    }
    for &(x, y) in &body[..8] {
        p.ball(x, y, 6.5, 6.0, C);
    }
    p.ball(44.0, 14.0, 9.0, 8.0, 0x7a2414);
    p.limb((46.0, 8.0), (58.0, 2.0), 1.2, 0.7, 0xf0b030);
    p.limb((50.0, 11.0), (62.0, 10.0), 1.2, 0.7, 0xf0b030);
    p.limb((49.0, 19.0), (57.0, 22.0), 2.4, 0.6, BLACK);
    eye(&mut p, 47.0, 12.0, 2.6);
    p
}

fn frog() -> Picture {
    const C: u32 = 0x1f78d8;
    let mut p = Picture::new(64, 64);
    for side in [-1.0f32, 1.0] {
        let at = |dx: f32, y: f32| (32.0 + side * dx, y);
        p.limb(at(12.0, 44.0), at(27.0, 34.0), 7.0, 5.0, C);
        p.limb(at(27.0, 34.0), at(24.0, 56.0), 5.0, 3.0, C);
        p.limb(at(24.0, 56.0), at(30.0, 61.0), 2.6, 1.2, 0xf2d02c);
    }
    p.ball(32.0, 40.0, 19.0, 17.0, C);
    p.ball(32.0, 47.0, 12.0, 10.0, 0x8fd0f4);
    for side in [-1.0f32, 1.0] {
        p.ball(32.0 + side * 11.0, 23.0, 8.0, 8.0, C);
        eye(&mut p, 32.0 + side * 11.0, 22.0, 5.0);
        p.limb(
            (32.0 + side * 7.0, 48.0),
            (32.0 + side * 10.0, 60.0),
            3.5,
            2.5,
            C,
        );
        p.ball(32.0 + side * 9.0, 36.0, 3.0, 4.0, BLACK);
    }
    p.ball(32.0, 30.0, 4.0, 2.5, 0xf2d02c);
    p.limb((24.0, 37.0), (40.0, 37.0), 1.0, 1.0, BLACK);
    p
}

fn orangutan() -> Picture {
    const FUR: u32 = 0xc4581c;
    const SKIN: u32 = 0xd8a070;
    let mut p = Picture::new(64, 64);
    p.limb((17.0, 34.0), (7.0, 60.0), 7.0, 5.0, shade(FUR, 0.8));
    p.limb((47.0, 34.0), (57.0, 60.0), 7.0, 5.0, shade(FUR, 0.8));
    p.ball(32.0, 47.0, 18.0, 17.0, FUR);
    p.ball(32.0, 23.0, 18.0, 17.0, FUR);
    for x in [15.0, 49.0] {
        p.ball(x, 27.0, 7.0, 10.0, 0x6a4030);
    }
    p.ball(32.0, 24.0, 13.0, 13.0, 0x8a5038);
    p.ball(32.0, 32.0, 11.0, 8.0, SKIN);
    eye(&mut p, 26.0, 20.0, 3.4);
    eye(&mut p, 38.0, 20.0, 3.4);
    p.ball(30.0, 28.0, 1.5, 1.2, BLACK);
    p.ball(34.0, 28.0, 1.5, 1.2, BLACK);
    p.limb((26.0, 35.0), (38.0, 35.0), 1.2, 1.2, 0x50201c);
    p
}

fn hornbill() -> Picture {
    let mut p = Picture::new(64, 64);
    p.limb((20.0, 46.0), (7.0, 62.0), 6.0, 4.0, WHITE);
    p.ball(27.0, 42.0, 15.0, 17.0, BLACK);
    p.ball(21.0, 43.0, 9.0, 13.0, 0x34303c);
    p.limb((31.0, 33.0), (36.0, 20.0), 7.0, 7.0, 0xe8d8a0);
    p.ball(37.0, 18.0, 10.0, 9.0, BLACK);
    // The great beak and its casque.
    chain(
        &mut p,
        &[(43.0, 20.0), (55.0, 22.0), (61.0, 31.0)],
        6.0,
        1.0,
        0xf4a818,
    );
    chain(
        &mut p,
        &[(36.0, 10.0), (48.0, 9.0), (56.0, 14.0)],
        5.0,
        2.0,
        0xe0481c,
    );
    eye(&mut p, 40.0, 17.0, 3.0);
    p.limb((24.0, 57.0), (24.0, 63.0), 2.0, 2.0, 0x8a8070);
    p.limb((33.0, 56.0), (34.0, 63.0), 2.0, 2.0, 0x8a8070);
    p
}

fn paradise() -> Picture {
    let mut p = Picture::new(64, 64);
    // Long golden plumes.
    for (x, y) in [(2.0, 40.0), (4.0, 52.0), (10.0, 61.0), (22.0, 63.0)] {
        chain(
            &mut p,
            &[(32.0, 34.0), (18.0, 38.0), (x, y)],
            7.0,
            1.5,
            0xffc020,
        );
    }
    chain(
        &mut p,
        &[(30.0, 40.0), (12.0, 46.0), (6.0, 61.0)],
        3.0,
        1.0,
        0xfff0c0,
    );
    p.ball(34.0, 35.0, 11.0, 13.0, 0x8a3c22);
    p.ball(39.0, 24.0, 8.0, 9.0, 0x1fa060);
    p.ball(39.0, 17.0, 9.0, 8.0, 0xffd838);
    p.polygon(&[(46.0, 15.0), (58.0, 20.0), (46.0, 22.0)], 0x9cc4e8);
    eye(&mut p, 42.0, 16.0, 2.8);
    p.limb((34.0, 47.0), (34.0, 58.0), 1.6, 1.6, 0x8a8070);
    p.limb((41.0, 45.0), (44.0, 56.0), 1.6, 1.6, 0x8a8070);
    p
}

fn pangolin() -> Picture {
    const C: u32 = 0x9a7444;
    let mut p = Picture::new(64, 64);
    chain(
        &mut p,
        &[(20.0, 44.0), (7.0, 52.0), (16.0, 60.0), (30.0, 58.0)],
        9.0,
        3.0,
        C,
    );
    p.limb((28.0, 48.0), (27.0, 60.0), 5.0, 4.0, 0x6a5038);
    p.limb((42.0, 46.0), (46.0, 60.0), 5.0, 4.0, 0x6a5038);
    p.ball(30.0, 37.0, 21.0, 17.0, C);
    // Rows of scales.
    for row in 0..4 {
        for col in 0..5 {
            let x = 14.0 + col as f32 * 8.0 + (row % 2) as f32 * 4.0;
            let y = 25.0 + row as f32 * 7.0;
            p.polygon(
                &[(x - 4.0, y), (x + 4.0, y), (x, y + 6.0)],
                if (row + col) % 2 == 0 {
                    0xc49a5c
                } else {
                    0x7c5a30
                },
            );
        }
    }
    chain(
        &mut p,
        &[(45.0, 36.0), (53.0, 40.0), (62.0, 47.0)],
        9.0,
        2.0,
        0xd0a878,
    );
    eye(&mut p, 51.0, 36.0, 2.6);
    p.ball(62.0, 47.0, 2.0, 2.0, BLACK);
    p
}

fn tortoise() -> Picture {
    const SKIN: u32 = 0xa8a060;
    let mut p = Picture::new(64, 64);
    for x in [12.0, 24.0, 38.0, 46.0] {
        p.limb((x, 47.0), (x, 59.0), 6.0, 5.0, shade(SKIN, 0.8));
    }
    p.limb((44.0, 42.0), (53.0, 31.0), 6.0, 5.0, SKIN);
    p.ball(54.0, 28.0, 8.0, 7.0, SKIN);
    eye(&mut p, 56.0, 26.0, 2.8);
    p.ball(28.0, 36.0, 23.0, 18.0, 0x6a4c24);
    for (x, y, r) in [
        (28.0, 27.0, 8.0),
        (15.0, 36.0, 6.0),
        (41.0, 36.0, 6.0),
        (28.0, 41.0, 6.0),
    ] {
        p.ball(x, y, r, r * 0.8, 0xc89038);
    }
    p.limb((7.0, 47.0), (49.0, 47.0), 4.0, 4.0, 0x8a6a34);
    p
}

fn fennec() -> Picture {
    const FUR: u32 = 0xe8c078;
    let mut p = Picture::new(64, 64);
    chain(
        &mut p,
        &[(22.0, 52.0), (9.0, 50.0), (6.0, 36.0)],
        7.0,
        4.0,
        FUR,
    );
    p.ball(6.0, 35.0, 4.0, 5.0, 0x4a3020);
    p.ball(31.0, 48.0, 13.0, 14.0, FUR);
    p.ball(33.0, 51.0, 7.0, 10.0, WHITE);
    for side in [-1.0f32, 1.0] {
        let at = |dx: f32, y: f32| (33.0 + side * dx, y);
        p.polygon(&[at(5.0, 26.0), at(27.0, 1.0), at(17.0, 34.0)], FUR);
        p.polygon(&[at(9.0, 25.0), at(23.0, 7.0), at(16.0, 29.0)], 0xf0a090);
        p.limb(at(7.0, 52.0), at(8.0, 62.0), 3.0, 2.6, FUR);
    }
    p.ball(33.0, 30.0, 13.0, 11.0, FUR);
    p.ball(33.0, 36.0, 7.0, 5.0, WHITE);
    eye(&mut p, 27.0, 28.0, 3.4);
    eye(&mut p, 39.0, 28.0, 3.4);
    p.ball(33.0, 34.0, 2.6, 2.0, BLACK);
    p
}

/// The proboscis monkey.
fn proboscis() -> Picture {
    const FUR: u32 = 0xc8782c;
    const FACE: u32 = 0xe8a888;
    let mut p = Picture::new(64, 64);
    chain(
        &mut p,
        &[(20.0, 52.0), (8.0, 56.0), (10.0, 63.0)],
        4.0,
        3.0,
        0xd8d0c0,
    );
    p.ball(31.0, 47.0, 14.0, 17.0, FUR);
    p.ball(32.0, 52.0, 9.0, 11.0, 0xd8d0c0);
    p.limb((20.0, 40.0), (15.0, 61.0), 5.0, 3.5, 0xa8a49c);
    p.limb((43.0, 40.0), (48.0, 61.0), 5.0, 3.5, 0xa8a49c);
    p.ball(32.0, 21.0, 16.0, 15.0, 0x9a4420);
    p.ball(32.0, 24.0, 11.0, 12.0, FACE);
    eye(&mut p, 26.0, 18.0, 3.0);
    eye(&mut p, 38.0, 18.0, 3.0);
    p.limb((32.0, 21.0), (34.0, 36.0), 3.0, 6.0, 0xd8806c);
    p
}

fn eagle() -> Picture {
    const C: u32 = 0x6a4020;
    let mut p = Picture::new(64, 64);
    p.limb((24.0, 46.0), (14.0, 62.0), 6.0, 5.0, shade(C, 0.8));
    // Raised crest.
    chain(
        &mut p,
        &[(34.0, 15.0), (24.0, 8.0), (19.0, 1.0)],
        3.0,
        1.2,
        BLACK,
    );
    p.ball(31.0, 40.0, 15.0, 18.0, C);
    p.ball(37.0, 42.0, 9.0, 14.0, 0xe8d4a8);
    for y in [36.0, 43.0, 50.0] {
        p.limb((32.0, y), (43.0, y), 1.1, 1.1, C);
    }
    p.ball(21.0, 40.0, 8.0, 16.0, 0x4a2c18);
    p.ball(37.0, 19.0, 12.0, 11.0, 0xc08438);
    chain(
        &mut p,
        &[(46.0, 19.0), (54.0, 21.0), (55.0, 28.0)],
        4.5,
        1.0,
        0xf0c028,
    );
    eye(&mut p, 41.0, 16.0, 3.4);
    for x in [27.0, 38.0] {
        p.limb((x, 55.0), (x, 62.0), 2.4, 2.4, 0xf0c028);
        p.limb((x, 62.0), (x + 5.0, 63.0), 1.4, 0.8, 0xf0c028);
    }
    p
}

/// The 64x64 picture of an animal, facing right.
pub fn animal(a: Animal) -> Picture {
    let mut p = match a {
        Animal::Viper => snake(0x35b84a, 0xe8e878, None, false, false),
        Animal::Cobra => snake(0x6a5434, 0xe0c890, None, false, true),
        Animal::Krait => snake(0xf2c81c, 0xf2c81c, Some(BLACK), false, false),
        Animal::Rattler => snake(0xb89058, 0xe8d0a0, Some(0x5a3c20), true, false),
        Animal::Scorpion => scorpion(),
        Animal::Tarantula => tarantula(),
        Animal::Centipede => centipede(),
        Animal::Frog => frog(),
        Animal::Orangutan => orangutan(),
        Animal::Hornbill => hornbill(),
        Animal::Paradise => paradise(),
        Animal::Pangolin => pangolin(),
        Animal::Tortoise => tortoise(),
        Animal::Fennec => fennec(),
        Animal::Proboscis => proboscis(),
        Animal::Eagle => eagle(),
    };
    p.outline();
    p
}

fn chance(seed: &mut u32, a: f32, b: f32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    a + (b - a) * ((*seed >> 8) as f32 / (1u32 << 24) as f32)
}

/// The look of one place.
struct Look {
    sky: (u32, u32),
    ground: (u32, u32),
    far: u32,
    leaf: u32,
    wood: u32,
}

const LOOKS: [Look; STAGES] = [
    // Rain forest.
    Look {
        sky: (0x7fb8a8, 0xc8e4c0),
        ground: (0x3c5a2c, 0x23361c),
        far: 0x2f6a44,
        leaf: 0x2c8a3a,
        wood: 0x6a4428,
    },
    // Scrub.
    Look {
        sky: (0x74b4e8, 0xd8ecf4),
        ground: (0xa89a58, 0x6e6434),
        far: 0x6c8448,
        leaf: 0x8a9a38,
        wood: 0x8a7458,
    },
    // Sand desert.
    Look {
        sky: (0x4c9ce0, 0xf4dca8),
        ground: (0xe8c478, 0xc0924c),
        far: 0xd4a45c,
        leaf: 0xa87444,
        wood: 0x4c8a48,
    },
    // Swamp.
    Look {
        sky: (0x8a8cb0, 0xf0c8a0),
        ground: (0x4c6a5c, 0x243a34),
        far: 0x41584c,
        leaf: 0x6f8c34,
        wood: 0x584434,
    },
    // Rocky mountain.
    Look {
        sky: (0x3c70c0, 0xb8d4ec),
        ground: (0x80786c, 0x4a443e),
        far: 0x66789c,
        leaf: 0x8c8c94,
        wood: 0x5a4030,
    },
];

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// The still part behind everything, `w` by `h`.
pub fn background(stage: usize, w: usize, h: usize) -> Vec<u32> {
    let look = &LOOKS[stage];
    let horizon = 74;
    let mut seed = 0x9e37 + stage as u32 * 977;
    let mut p = Picture::new(w, h);
    for y in 0..h {
        let color = if y < horizon {
            mix(look.sky.0, look.sky.1, y as f32 / horizon as f32)
        } else {
            mix(
                look.ground.0,
                look.ground.1,
                (y - horizon) as f32 / (h - horizon) as f32,
            )
        };
        p.px[y * w..][..w].fill(color);
    }
    let (wide, line) = (w as f32, horizon as f32);
    // Big features are drawn once per screen width of the arena.
    let screens = (0..w).step_by(320).map(|x| x as f32);
    match stage {
        0 => {
            // Far trees, then the canopy and vines overhead.
            for i in 0..(w / 15 + 1) {
                let x = i as f32 * 15.0 + chance(&mut seed, -5.0, 5.0);
                let top = chance(&mut seed, 22.0, 52.0);
                p.limb((x, top), (x, line + 4.0), 2.0, 2.5, shade(look.wood, 0.7));
                p.ball(
                    x,
                    top,
                    15.0,
                    13.0,
                    shade(look.far, chance(&mut seed, 0.8, 1.2)),
                );
            }
            for i in 0..(w / 14 + 1) {
                let x = i as f32 * 14.0;
                let y = chance(&mut seed, -8.0, 6.0);
                p.ball(
                    x,
                    y,
                    18.0,
                    12.0,
                    shade(look.leaf, chance(&mut seed, 0.5, 0.9)),
                );
            }
            for x in (0..w / 84).map(|i| 38.0 + i as f32 * 84.0) {
                let end = chance(&mut seed, 26.0, 56.0);
                chain(
                    &mut p,
                    &[(x, 0.0), (x + 5.0, end * 0.5), (x - 2.0, end)],
                    1.2,
                    1.0,
                    0x2a5a24,
                );
                p.ball(x - 2.0, end, 4.0, 2.5, look.leaf);
            }
        }
        1 => {
            p.ball(262.0, 20.0, 12.0, 12.0, 0xfff0a0);
            for i in 0..(w / 25 + 1) {
                let x = i as f32 * 25.0 + chance(&mut seed, -8.0, 8.0);
                p.ball(
                    x,
                    line + 2.0,
                    chance(&mut seed, 14.0, 26.0),
                    chance(&mut seed, 8.0, 18.0),
                    shade(look.far, chance(&mut seed, 0.8, 1.2)),
                );
            }
        }
        2 => {
            p.ball(58.0, 22.0, 14.0, 14.0, 0xfff4c0);
            // Dunes.
            for off in screens {
                for (x, rx, ry) in [
                    (50.0, 110.0, 26.0),
                    (150.0, 80.0, 16.0),
                    (250.0, 130.0, 34.0),
                ] {
                    let x = x + off;
                    p.polygon(
                        &[(x - rx, line + 8.0), (x, line - ry), (x + rx, line + 8.0)],
                        look.far,
                    );
                    p.polygon(
                        &[
                            (x, line - ry),
                            (x + rx, line + 8.0),
                            (x + rx * 0.2, line + 8.0),
                        ],
                        shade(look.far, 0.82),
                    );
                }
            }
        }
        3 => {
            for i in 0..(w / 19 + 1) {
                let x = i as f32 * 19.0 + chance(&mut seed, -6.0, 6.0);
                let top = chance(&mut seed, 40.0, 62.0);
                p.limb((x, top), (x, line + 2.0), 1.6, 2.2, shade(look.far, 0.7));
                p.ball(x, top, 13.0, 8.0, look.far);
            }
            p.ball(236.0, 28.0, 13.0, 13.0, 0xffd890);
        }
        _ => {
            for off in screens {
                for (x, rx, top) in [(46.0, 90.0, 14.0), (176.0, 110.0, 4.0), (294.0, 80.0, 24.0)] {
                    let x = x + off;
                    p.polygon(
                        &[(x - rx, line + 4.0), (x, top), (x + rx, line + 4.0)],
                        look.far,
                    );
                    p.polygon(
                        &[
                            (x - rx * 0.22, top + (line - top) * 0.22),
                            (x, top),
                            (x + rx * 0.22, top + (line - top) * 0.22),
                        ],
                        0xf0f4fa,
                    );
                }
            }
        }
    }
    // Water, pebbles or grass on the ground.
    if stage == 3 {
        for _ in 0..(w * 9 / 32) {
            let x = chance(&mut seed, 0.0, wide);
            let y = chance(&mut seed, line + 6.0, h as f32);
            p.limb(
                (x, y),
                (x + chance(&mut seed, 6.0, 22.0), y),
                0.8,
                0.8,
                0x8aa4a0,
            );
        }
    }
    for _ in 0..(w * 13 / 16) {
        let x = chance(&mut seed, 0.0, wide);
        let y = chance(&mut seed, line + 4.0, h as f32);
        let size = 1.0 + (y - line) / 40.0;
        let tone = shade(look.ground.0, chance(&mut seed, 0.7, 1.25));
        match stage {
            2 => p.ball(x, y, size, size * 0.5, tone),
            4 => p.ball(x, y, size * 1.4, size, tone),
            _ => {
                p.limb((x, y), (x - size, y - size * 2.5), 0.8, 0.5, tone);
                p.limb((x, y), (x + size, y - size * 2.0), 0.8, 0.5, tone);
            }
        }
    }
    p.px
}

/// A leafy bush, a clump of reeds or a pile of rocks, its foot at the bottom.
fn mound(stage: usize, w: usize, h: usize, seed: &mut u32) -> Picture {
    let look = &LOOKS[stage];
    let mut p = Picture::new(w, h);
    let (fw, fh) = (w as f32, h as f32);
    let rocks = stage == 2 || stage == 4;
    p.ball(fw * 0.5, fh, fw * 0.44, fh * 0.66, shade(look.leaf, 0.6));
    let lumps = if rocks { 7 } else { 22 };
    for _ in 0..lumps {
        let rx = fw * if rocks { 0.2 } else { 0.11 };
        let x = chance(seed, rx, fw - rx);
        // Lower at the sides than in the middle.
        let reach = 1.0 - (x / fw * 2.0 - 1.0).powi(2);
        let y = chance(seed, fh * (0.7 - reach * 0.45), fh * 0.95);
        let tone = shade(look.leaf, chance(seed, 0.75, 1.25));
        p.ball(x, y, rx, rx * if rocks { 0.85 } else { 0.75 }, tone);
    }
    if stage == 3 {
        for _ in 0..12 {
            let x = chance(seed, 6.0, fw - 6.0);
            let top = chance(seed, 1.0, fh * 0.3);
            p.limb(
                (x, fh),
                (x + chance(seed, -4.0, 4.0), top),
                1.4,
                0.8,
                0x8ca840,
            );
            p.ball(x, top + 3.0, 1.8, 4.0, 0x7a4a24);
        }
    }
    if stage == 0 {
        for _ in 0..3 {
            let (x, y) = (
                chance(seed, 8.0, fw - 8.0),
                chance(seed, fh * 0.5, fh * 0.8),
            );
            p.ball(x, y, 2.5, 2.5, 0xe84868);
        }
    }
    p.outline();
    p
}

/// A tree trunk, cactus or rock pillar.
fn pillar(stage: usize, w: usize, h: usize, seed: &mut u32) -> Picture {
    let look = &LOOKS[stage];
    let mut p = Picture::new(w, h);
    let (fw, fh) = (w as f32, h as f32);
    let mid = fw * 0.5;
    let thick = fw * 0.28;
    match stage {
        2 => {
            // Cactus with two arms.
            p.limb((mid, thick + 1.0), (mid, fh), thick, thick, look.wood);
            chain(
                &mut p,
                &[(mid, fh * 0.55), (4.0, fh * 0.52), (4.0, fh * 0.3)],
                4.0,
                3.5,
                look.wood,
            );
            chain(
                &mut p,
                &[
                    (mid, fh * 0.68),
                    (fw - 4.0, fh * 0.65),
                    (fw - 4.0, fh * 0.45),
                ],
                4.0,
                3.5,
                look.wood,
            );
            for i in 0..(h / 7) {
                let y = 8.0 + i as f32 * 7.0;
                p.ball(mid - 3.0, y, 0.8, 0.8, WHITE);
                p.ball(mid + 3.0, y + 3.0, 0.8, 0.8, WHITE);
            }
        }
        4 => {
            // A tall crag with a lighter face and a few ledges.
            p.polygon(
                &[
                    (1.0, fh),
                    (fw * 0.18, fh * 0.2),
                    (mid, 1.0),
                    (fw * 0.84, fh * 0.24),
                    (fw - 1.0, fh),
                ],
                shade(look.leaf, 0.8),
            );
            p.polygon(
                &[
                    (fw * 0.18, fh * 0.2),
                    (mid, 1.0),
                    (mid + 3.0, fh),
                    (1.0, fh),
                ],
                shade(look.leaf, 1.05),
            );
            for i in 1..(h / 18) {
                let y = i as f32 * 18.0 + chance(seed, -4.0, 4.0);
                let x = chance(seed, fw * 0.2, fw * 0.6);
                p.limb(
                    (x, y),
                    (x + fw * 0.25, y + chance(seed, 1.0, 5.0)),
                    1.1,
                    0.7,
                    0x4a4650,
                );
            }
        }
        _ => {
            p.limb((mid, -thick), (mid, fh + thick), thick, thick, look.wood);
            p.limb((mid, fh * 0.85), (2.0, fh), 3.0, 1.5, look.wood);
            p.limb((mid, fh * 0.82), (fw - 2.0, fh), 3.0, 1.5, look.wood);
            for _ in 0..(h / 5) {
                let x = chance(seed, mid - thick * 0.7, mid + thick * 0.5);
                let y = chance(seed, 0.0, fh);
                p.limb((x, y), (x + 1.0, y + 6.0), 0.8, 0.8, shade(look.wood, 0.6));
            }
            if stage != 1 {
                for _ in 0..14 {
                    let x = chance(seed, 3.0, fw - 3.0);
                    let y = chance(seed, 2.0, fh * 0.22);
                    p.ball(x, y, 5.0, 3.5, shade(look.leaf, chance(seed, 0.6, 1.1)));
                }
            }
        }
    }
    p.outline();
    p
}

/// Where the animals of a place come out, far spots first.
pub fn spots(stage: usize) -> Vec<Spot> {
    let mut seed = 0x51ab + stage as u32 * 313;
    let mut out = Vec::new();
    // A bush: the animal rises from behind it.
    let bush = |x: i32, foot: i32, w: i32, h: i32, size: f32, seed: &mut u32| Spot {
        cover: mound(stage, w as usize, h as usize, seed),
        left: x - w / 2,
        top: foot - h,
        hidden: (x as f32, (foot - h / 2) as f32 + 4.0),
        shown: (x as f32, (foot - h) as f32 - size * 0.22),
        size,
        mirror: x > WORLD_W / 2,
    };
    // A trunk: the animal leans out to one side of it.
    let trunk = |x: i32, foot: i32, w: i32, h: i32, size: f32, side: f32, seed: &mut u32| Spot {
        cover: pillar(stage, w as usize, h as usize, seed),
        left: x - w / 2,
        top: foot - h,
        hidden: (x as f32, foot as f32 - size),
        shown: (
            x as f32 + side * (w as f32 * 0.3 + size * 0.45),
            foot as f32 - size,
        ),
        size,
        mirror: side < 0.0,
    };
    for (i, x) in [46, 150, 262, 372, 478, 586, 682].into_iter().enumerate() {
        out.push(match i {
            1 => trunk(x, 108, 24, 92, 34.0, 1.0, &mut seed),
            4 => trunk(x, 108, 24, 92, 34.0, -1.0, &mut seed),
            _ => bush(x, 100 + i as i32 % 2 * 3, 46, 27, 34.0, &mut seed),
        });
    }
    for (i, x) in [22, 112, 224, 330, 420, 524, 616, 702]
        .into_iter()
        .enumerate()
    {
        out.push(match i {
            0 => trunk(x, 162, 30, 134, 44.0, 1.0, &mut seed),
            3 => trunk(x, 164, 30, 134, 44.0, -1.0, &mut seed),
            7 => trunk(x, 166, 30, 136, 44.0, -1.0, &mut seed),
            _ => bush(x, 150 + i as i32 % 2 * 2, 60, 36, 44.0, &mut seed),
        });
    }
    for x in [56, 176, 292, 440, 556, 668] {
        out.push(bush(x, 210, 78, 43, 56.0, &mut seed));
    }
    out
}

pub fn opaque(p: &Picture, x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && (x as usize) < p.w
        && (y as usize) < p.h
        && p.px[y as usize * p.w + x as usize] != CLEAR
}
