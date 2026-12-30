//! The 320x240 frame, text on it and the menu buttons.

use crate::font;

pub const W: usize = 320;
pub const H: usize = 240;

pub const WHITE: u32 = 0xf4f4f4;
pub const INK: u32 = 0x10131c;
pub const GREY: u32 = 0x9aa0ae;
pub const YELLOW: u32 = 0xffd23f;
pub const RED: u32 = 0xe2483d;
pub const BLUE: u32 = 0x3f8cff;
pub const GREEN: u32 = 0x47c266;
pub const PANEL: u32 = 0x1c2233;

pub struct Canvas {
    pub px: Vec<u32>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Canvas {
    pub fn new() -> Self {
        Self { px: vec![0; W * H] }
    }

    pub fn dot(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            self.px[y as usize * W + x as usize] = c;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x0, x1) = (x.max(0) as usize, (x + w).clamp(0, W as i32) as usize);
        for row in y.max(0)..(y + h).min(H as i32) {
            if x0 < x1 {
                self.px[row as usize * W..][x0..x1].fill(c);
            }
        }
    }

    pub fn disc(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for j in -r..=r {
            let half = ((r * r - j * j) as f32).sqrt() as i32;
            self.rect(x - half, y + j, half * 2 + 1, 1, c);
        }
    }

    pub fn text(&mut self, x: i32, y: i32, scale: i32, c: u32, s: &str) {
        font::draw(s, x + 1, y + 1, scale, |i, j| self.dot(i, j, INK));
        font::draw(s, x, y, scale, |i, j| self.dot(i, j, c));
    }

    pub fn centered(&mut self, y: i32, scale: i32, c: u32, s: &str) {
        self.text((W as i32 - font::width(s, scale)) / 2, y, scale, c, s);
    }

    pub fn right(&mut self, x: i32, y: i32, scale: i32, c: u32, s: &str) {
        self.text(x - font::width(s, scale), y, scale, c, s);
    }

    pub fn star(&mut self, x: i32, y: i32, lit: bool) {
        const ROWS: [&str; 7] = [
            "...#...", "..###..", "#######", ".#####.", "..###..", ".##.##.", "##...##",
        ];
        for (j, row) in ROWS.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                self.dot(
                    x + i as i32,
                    y + j as i32,
                    if lit { YELLOW } else { 0x424a60 },
                );
            }
        }
    }
}

pub fn clock(seconds: f32) -> String {
    let s = seconds as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// A clickable area of a menu screen: left, top, width, height, what it does.
pub type Button<A> = (i32, i32, i32, i32, A);

pub fn hit<A>(buttons: &[Button<A>], x: i32, y: i32) -> Option<usize> {
    buttons
        .iter()
        .position(|&(bx, by, w, h, _)| x >= bx && x < bx + w && y >= by && y < by + h)
}

pub fn button<A>(c: &mut Canvas, b: Button<A>, label: &str, selected: bool) {
    let (x, y, w, h) = (b.0, b.1, b.2, b.3);
    c.rect(x, y, w, h, if selected { YELLOW } else { 0x4a5575 });
    c.rect(
        x + 1,
        y + 1,
        w - 2,
        h - 2,
        if selected { 0x33405f } else { PANEL },
    );
    c.text(
        x + (w - font::width(label, 1)) / 2,
        y + (h - 7) / 2,
        1,
        if selected { YELLOW } else { WHITE },
        label,
    );
}

pub fn row_of<A: Copy>(
    y: i32,
    labels: &[(&str, A)],
    selected: usize,
    c: &mut Canvas,
) -> Vec<Button<A>> {
    let w = 92;
    let left = (W as i32 - labels.len() as i32 * (w + 8) + 8) / 2;
    labels
        .iter()
        .enumerate()
        .map(|(i, &(label, action))| {
            let b = (left + i as i32 * (w + 8), y, w, 18, action);
            button(c, b, label, i == selected);
            b
        })
        .collect()
}

pub fn dim(c: &mut Canvas) {
    for p in &mut c.px {
        *p = (*p >> 2) & 0x3f3f3f;
    }
}
