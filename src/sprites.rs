//! The creatures, painted once at the start from a few
//! shaded shapes. All original art. The weapons are in `assets/viewmodel.py`.

pub use ruztpi_common::picture::{shade, Picture, CLEAR};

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
