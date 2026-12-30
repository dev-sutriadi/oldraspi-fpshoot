//! The embedded pictures, written by `assets/convert.py`.

use ruztpi_common::picture::{Picture, CLEAR};

fn read(data: &[u8]) -> Vec<Picture> {
    let word = |at: usize| usize::from(u16::from_le_bytes([data[at], data[at + 1]]));
    let palette: Vec<u32> = data[2..2 + 256 * 4]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    debug_assert_eq!(palette[0], CLEAR);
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

/// Four frames per animal, in the order of `Animal::ALL`, facing right.
pub fn animals() -> Vec<Picture> {
    [
        &include_bytes!("../assets/venomous.bin")[..],
        &include_bytes!("../assets/protected.bin")[..],
        &include_bytes!("../assets/livestock.bin")[..],
        &include_bytes!("../assets/shore.bin")[..],
    ]
    .into_iter()
    .flat_map(read)
    .collect()
}

/// The 25 things to hide behind, row by row as on the sheet.
pub fn props() -> Vec<Picture> {
    read(include_bytes!("../assets/props.bin"))
}

/// The scenery of a place, as wide as the arena.
pub fn background(stage: usize) -> Picture {
    let data: &[u8] = match stage {
        0 => include_bytes!("../assets/back0.bin"),
        1 => include_bytes!("../assets/back1.bin"),
        2 => include_bytes!("../assets/back2.bin"),
        3 => include_bytes!("../assets/back3.bin"),
        _ => include_bytes!("../assets/back4.bin"),
    };
    read(data).swap_remove(0)
}

/// Is the picture painted at this pixel?
pub fn opaque(p: &Picture, x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && (x as usize) < p.w
        && (y as usize) < p.h
        && p.px[y as usize * p.w + x as usize] != CLEAR
}

/// `p` stretched to `w` by `h`.
pub fn resized(p: &Picture, w: usize, h: usize) -> Picture {
    let px = (0..w * h)
        .map(|i| p.px[(i / w) * p.h / h * p.w + (i % w) * p.w / w])
        .collect();
    Picture { w, h, px }
}
