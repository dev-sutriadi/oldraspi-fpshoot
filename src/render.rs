//! Draws the frame: a raycast view, billboard sprites, the HUD and the menus.

use crate::font;
use crate::game::{Game, Kind, Mission, Thing, FOCAL, PLANE, VIEW_H, VIEW_W};
use crate::hunt::PLACES;
use crate::sprites::{self, shade, Picture, CLEAR};
use crate::text::{Lang, BRIEFINGS};

pub const W: usize = 320;
pub const H: usize = 240;

const TEX: usize = 64;
const SHADES: usize = 6;
const WHITE: u32 = 0xf4f4f4;
const INK: u32 = 0x10131c;
const GREY: u32 = 0x9aa0ae;
const YELLOW: u32 = 0xffd23f;
const RED: u32 = 0xe2483d;
const BLUE: u32 = 0x3f8cff;
const GREEN: u32 = 0x47c266;
const PANEL: u32 = 0x1c2233;

pub struct Canvas {
    pub px: Vec<u32>,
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

    pub(crate) fn star(&mut self, x: i32, y: i32, lit: bool) {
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

fn noise(x: usize, y: usize) -> u32 {
    let mut n = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n >> 24
}

fn wall_pixel(kind: u8, x: usize, y: usize) -> u32 {
    let grain = 0.92 + noise(x, y) as f32 / 1600.0;
    let base = match kind {
        b'=' => {
            if x % 32 < 2 || y % 32 < 2 {
                0x3b4555
            } else if (x % 32 == 5 || x % 32 == 28) && (y % 32 == 5 || y % 32 == 28) {
                0xc3ccd8
            } else {
                0x728096
            }
        }
        b'%' => {
            if x % 16 < 1 {
                0x4a2e17
            } else if noise(x / 16, (y + x / 16 * 23) / 3) > 200 {
                0x8a5a2e
            } else {
                0x9d6a38
            }
        }
        b'D' => {
            if !(4..60).contains(&x) || y < 4 {
                0x40321a
            } else if (44..52).contains(&x) && (30..36).contains(&y) {
                0xffe27a
            } else if (y / 8).is_multiple_of(2) {
                0xc99a2e
            } else {
                0xb38624
            }
        }
        _ => {
            let shift = if (y / 16).is_multiple_of(2) { 0 } else { 16 };
            if y % 16 < 2 || (x + shift) % 32 < 2 {
                0xb9b2a4
            } else {
                0xa4503a
            }
        }
    };
    shade(base, grain)
}

/// Flat pictures for the things that are not creatures.
fn item_pixel(kind: Kind, x: usize, y: usize) -> u32 {
    // -1 to 1 from the centre.
    let (u, v) = ((x as f32 + 0.5) / 32.0 - 1.0, (y as f32 + 0.5) / 32.0 - 1.0);
    let r = (u * u + v * v).sqrt();
    match kind {
        Kind::Target => match r {
            r if r < 0.35 => RED,
            r if r < 0.6 => WHITE,
            r if r < 0.85 => RED,
            r if r < 1.0 => WHITE,
            _ => CLEAR,
        },
        Kind::Orb => match r {
            r if r < 0.4 => 0xfff2b0,
            r if r < 0.7 => 0xffa023,
            r if r < 0.95 && (x / 3 + y / 3).is_multiple_of(2) => 0xd8431c,
            _ => CLEAR,
        },
        Kind::Kit => {
            if u.abs() > 0.85 || v.abs() > 0.65 {
                CLEAR
            } else if (u.abs() < 0.14 && v.abs() < 0.46) || (v.abs() < 0.14 && u.abs() < 0.46) {
                WHITE
            } else {
                GREEN
            }
        }
        Kind::Beacon => match u.abs() + v.abs() * 0.8 {
            d if d < 0.35 => WHITE,
            d if d < 0.8 => YELLOW,
            d if d < 0.9 => 0x8a6a00,
            _ => CLEAR,
        },
        Kind::Burst => {
            let ray = u.abs() < 0.08 || v.abs() < 0.08 || (u.abs() - v.abs()).abs() < 0.1;
            let lumps = noise(x / 5, y / 5) as f32 / 500.0;
            if r < 0.25 {
                WHITE
            } else if r < 0.4 + lumps {
                YELLOW
            } else if r < 0.55 + lumps {
                0xe0561c
            } else if r < 1.0 && ray {
                YELLOW
            } else {
                CLEAR
            }
        }
        _ => CLEAR,
    }
}

/// The animation frames of a thing.
fn frames(kind: Kind) -> Vec<Picture> {
    let flyer = |color| vec![sprites::flyer(color, 0), sprites::flyer(color, 1)];
    match kind {
        Kind::Grunt => (0..3).map(sprites::grunt).collect(),
        Kind::Drone => flyer(0xa45cc8),
        Kind::RedDrone => flyer(RED),
        Kind::BlueDrone => flyer(BLUE),
        _ => vec![Picture {
            w: 64,
            h: 64,
            px: (0..64 * 64)
                .map(|i| item_pixel(kind, i % 64, i / 64))
                .collect(),
        }],
    }
}

const KINDS: [Kind; 9] = [
    Kind::Target,
    Kind::Drone,
    Kind::RedDrone,
    Kind::BlueDrone,
    Kind::Grunt,
    Kind::Orb,
    Kind::Kit,
    Kind::Beacon,
    Kind::Burst,
];

/// Textures made once at the start.
pub struct Art {
    /// Per wall kind and shade, TEX columns of TEX pixels.
    walls: Vec<Vec<u32>>,
    sprites: Vec<Vec<Picture>>,
    weapons: [Held; 2],
    background: Vec<u32>,
}

fn wall_index(kind: u8) -> usize {
    match kind {
        b'=' => 1,
        b'%' => 2,
        b'D' => 3,
        _ => 0,
    }
}

impl Art {
    pub fn new() -> Self {
        let mut walls = Vec::new();
        for kind in *b"#=%D" {
            for level in 0..SHADES * 2 {
                let side = if level % 2 == 1 { 0.74 } else { 1.0 };
                let factor = (1.0 - (level / 2) as f32 * 0.13) * side;
                walls.push(
                    (0..TEX * TEX)
                        .map(|i| shade(wall_pixel(kind, i / TEX, i % TEX), factor))
                        .collect(),
                );
            }
        }
        let sprites = KINDS.iter().map(|&k| frames(k)).collect();
        let weapons = [
            Held::read(include_bytes!("../assets/pistol.bin")),
            Held::read(include_bytes!("../assets/rapid.bin")),
        ];
        // Ceiling above the horizon, floor below; tall enough for any pitch.
        let background = (0..VIEW_H * 2)
            .map(|y| {
                let from = (y - VIEW_H) as f32 / VIEW_H as f32;
                let base = if from < 0.0 { 0x2b3654 } else { 0x6b6255 };
                shade(base, 0.45 + from.abs().min(0.6))
            })
            .collect();
        Self {
            walls,
            sprites,
            weapons,
            background,
        }
    }
}

/// Draws the 3D view. `step` 2 casts every other column, for slow machines.
pub fn world(c: &mut Canvas, art: &Art, g: &Game, step: usize) {
    let horizon = VIEW_H / 2 + g.pitch as i32;
    for y in 0..VIEW_H {
        let color = art.background[(y - horizon + VIEW_H).clamp(0, VIEW_H * 2 - 1) as usize];
        c.px[y as usize * W..][..W].fill(color);
    }
    let (sin, cos) = g.angle.sin_cos();
    let mut depth = [0f32; W];
    for x in (0..W).step_by(step) {
        let camera = ((2 * x + step) as f32 / W as f32 - 1.0) * PLANE;
        let (d, kind, side, at) = g.cast(cos - sin * camera, sin + cos * camera);
        let d = d.max(0.05);
        depth[x..(x + step).min(W)].fill(d);
        let height = FOCAL / d;
        let top = horizon as f32 - height / 2.0;
        let (from, to) = (
            top.max(0.0) as i32,
            (top + height).min(VIEW_H as f32) as i32,
        );
        let level = ((d / 2.2) as usize).min(SHADES - 1) * 2 + usize::from(side);
        let texture = &art.walls[wall_index(kind) * SHADES * 2 + level];
        let column = &texture[((at * TEX as f32) as usize).min(TEX - 1) * TEX..][..TEX];
        // 16.16 fixed point down the texture column.
        let per = (TEX as f32 * 65536.0 / height) as u32;
        let mut v = ((from as f32 - top).max(0.0) * per as f32) as u32;
        for y in from..to {
            let color = column[(v >> 16) as usize & (TEX - 1)];
            let row = y as usize * W;
            c.px[row + x..row + (x + step).min(W)].fill(color);
            v = v.wrapping_add(per);
        }
    }
    // Far things first, so near ones cover them.
    let mut visible: Vec<(f32, f32, f32, f32, &Thing)> = g
        .things
        .iter()
        .filter_map(|t| g.project(t).map(|(x, y, r, d)| (x, y, r, d, t)))
        .collect();
    visible.sort_by(|a, b| b.3.total_cmp(&a.3));
    for (sx, sy, r, d, t) in visible {
        let r = if t.kind == Kind::Burst {
            r * (1.8 - t.timer * 5.0)
        } else {
            r
        };
        if r < 0.5 {
            continue;
        }
        let frames = &art.sprites[KINDS.iter().position(|&k| k == t.kind).unwrap_or(0)];
        let frame = if t.kind == Kind::Grunt && t.timer < 0.45 {
            2
        } else {
            (g.time * 5.0 + t.x) as usize % frames.len().min(2)
        };
        let picture = &frames[frame];
        let (left, top) = (sx - r, sy - r);
        let scale = picture.w as f32 / (r * 2.0);
        for x in (left.max(0.0) as i32)..((sx + r).ceil().min(W as f32) as i32) {
            if d >= depth[x as usize] {
                continue;
            }
            let u = (((x as f32 + 0.5 - left) * scale).max(0.0) as usize).min(picture.w - 1);
            for y in (top.max(0.0) as i32)..((sy + r).ceil().min(VIEW_H as f32) as i32) {
                let v = (((y as f32 + 0.5 - top) * scale).max(0.0) as usize).min(picture.w - 1);
                let color = picture.px[v * picture.w + u];
                if color != CLEAR {
                    c.px[y as usize * W + x as usize] = if t.hurt > 0.0 { WHITE } else { color };
                }
            }
        }
    }
}

/// A picture of the hands and a weapon, placed on the screen, as written by
/// `assets/viewmodel.py`.
struct Held {
    w: i32,
    left: i32,
    top: i32,
    muzzle: (i32, i32),
    px: Vec<u32>,
}

impl Held {
    fn read(data: &[u8]) -> Self {
        let n = |i: usize| i32::from(u16::from_le_bytes([data[i * 2], data[i * 2 + 1]]));
        let px = data[12..].as_chunks::<4>().0;
        let px = px.iter().map(|b| u32::from_le_bytes(*b)).collect();
        Self {
            w: n(0),
            left: n(2),
            top: n(3),
            muzzle: (n(4), n(5)),
            px,
        }
    }
}

fn weapon_view(c: &mut Canvas, art: &Art, g: &Game, lang: Lang) {
    let held = &art.weapons[g.weapon];
    let kick = if g.flash > 0.0 { 4 } else { 0 };
    let drop = if g.reloading > 0.0 { 30 } else { 0 };
    // Sits a little low, so the aim stays clear.
    let down = 8 + kick + drop;
    if g.flash > 0.0 {
        let (x, y) = held.muzzle;
        c.disc(x, y + down, 9, YELLOW);
        c.disc(x, y + down, 4, WHITE);
    }
    for (i, &color) in held.px.iter().enumerate() {
        let (x, y) = (i as i32 % held.w, i as i32 / held.w);
        let y = held.top + y + down;
        if color != CLEAR && y < VIEW_H {
            c.dot(held.left + x, y, color);
        }
    }
    if g.reloading > 0.0 {
        c.centered(
            VIEW_H / 2 + 16,
            1,
            YELLOW,
            lang.pick("MENGISI PELURU...", "RELOADING..."),
        );
    }
}

fn arrow(c: &mut Canvas, angle: f32) {
    // Points up when the beacon is straight ahead.
    let (cx, cy) = (W as f32 / 2.0, 16.0);
    let (s, co) = angle.sin_cos();
    for i in 0..=14 {
        let along = i as f32 - 7.0;
        let half = if i >= 7 { (14 - i) as f32 } else { 1.5 };
        let mut w = -half;
        while w <= half {
            let (px, py) = (cx + s * along + co * w, cy - co * along + s * w);
            c.rect(px as i32, py as i32, 2, 2, YELLOW);
            w += 0.5;
        }
    }
}

pub(crate) fn clock(seconds: f32) -> String {
    let s = seconds as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn hud(c: &mut Canvas, art: &Art, g: &Game, lang: Lang) {
    let (cx, cy) = (VIEW_W / 2, VIEW_H / 2);
    if g.mission != Mission::Move {
        weapon_view(c, art, g, lang);
        let color = if g.aimed().is_some() { YELLOW } else { WHITE };
        for (x, y, w, h) in [
            (-7, 0, 5, 1),
            (3, 0, 5, 1),
            (0, -7, 1, 5),
            (0, 3, 1, 5),
            (0, 0, 1, 1),
        ] {
            c.rect(cx + x, cy + y, w, h, color);
        }
        if g.marker > 0.0 {
            for i in 3..7 {
                for (x, y) in [(i, i), (-i, i), (i, -i), (-i, -i)] {
                    c.dot(cx + x, cy + y, RED);
                }
            }
        }
    }
    if let Some(a) = g.heading() {
        arrow(c, a);
    }
    if g.pain > 0.0 {
        for (x, y, w, h) in [
            (0, 0, VIEW_W, 6),
            (0, VIEW_H - 6, VIEW_W, 6),
            (0, 0, 6, VIEW_H),
            (VIEW_W - 6, 0, 6, VIEW_H),
        ] {
            c.rect(x, y, w, h, RED);
        }
    }
    c.rect(0, VIEW_H, W as i32, H as i32 - VIEW_H, PANEL);
    c.rect(0, VIEW_H, W as i32, 1, 0x4a5575);
    let top = VIEW_H + 4;
    let bottom = VIEW_H + 18;
    let (done, all) = g.progress();
    let goal = match g.mission {
        Mission::Aim => lang.pick("SASARAN", "TARGETS"),
        Mission::Move => lang.pick("SUAR", "BEACONS"),
        Mission::Track | Mission::Keys => lang.pick("MONSTER", "MONSTERS"),
        Mission::Arena => lang.pick("GELOMBANG", "WAVE"),
    };
    c.text(6, top, 1, GREY, goal);
    c.text(6, bottom, 1, WHITE, &format!("{done}/{all}"));
    c.text(76, top, 1, GREY, lang.pick("WAKTU", "TIME"));
    c.text(76, bottom, 1, WHITE, &clock(g.time));
    if g.mission == Mission::Move {
        c.right(314, top, 1, GREY, "WASD + SHIFT");
        c.right(
            314,
            bottom,
            1,
            GREY,
            lang.pick("E PINTU  ESC JEDA", "E DOOR  ESC PAUSE"),
        );
        return;
    }
    if g.mission == Mission::Arena {
        c.text(126, top, 1, GREY, lang.pick("NYAWA", "HEALTH"));
        c.rect(126, bottom, 62, 7, 0x39405a);
        c.rect(
            126,
            bottom,
            g.health * 62 / 100,
            7,
            if g.health > 35 { GREEN } else { RED },
        );
    } else {
        c.text(126, top, 1, GREY, lang.pick("AKURASI", "ACCURACY"));
        c.text(126, bottom, 1, WHITE, &format!("{}%", g.stats.accuracy()));
    }
    for (i, name) in [
        lang.pick("1 PISTOL", "1 PISTOL"),
        lang.pick("2 OTOMATIS", "2 RAPID"),
    ]
    .iter()
    .enumerate()
    {
        let on = g.weapon == i;
        let color = if on { [RED, BLUE][i] } else { 0x5d657c };
        c.text(198, top + i as i32 * 14, 1, color, name);
    }
    let w = &g.weapons[g.weapon];
    c.right(
        314,
        top + 3,
        3,
        if w.ammo == 0 { RED } else { WHITE },
        &format!("{}", w.ammo),
    );
}

/// A clickable area of a menu screen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Mission(usize),
    Start,
    Resume,
    Retry,
    Menu,
    Softer,
    Sharper,
    Language,
    Quit,
    /// Switch the menu between the missions and the hunting places.
    Tab,
    Place(usize),
}

pub type Button = (i32, i32, i32, i32, Action);

pub fn hit(buttons: &[Button], x: i32, y: i32) -> Option<usize> {
    buttons
        .iter()
        .position(|&(bx, by, w, h, _)| x >= bx && x < bx + w && y >= by && y < by + h)
}

pub(crate) fn button(c: &mut Canvas, b: Button, label: &str, selected: bool) {
    let (x, y, w, h, _) = b;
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

pub(crate) fn row_of(
    y: i32,
    labels: &[(&str, Action)],
    selected: usize,
    c: &mut Canvas,
) -> Vec<Button> {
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

/// `hunting` shows the places of the hunting game instead of the missions.
pub fn menu(
    c: &mut Canvas,
    lang: Lang,
    selected: usize,
    save: &crate::save::Save,
    hunting: bool,
) -> Vec<Button> {
    c.px.fill(INK);
    c.centered(8, 3, YELLOW, "RUZTPI ARENA");
    c.centered(
        34,
        1,
        GREY,
        if hunting {
            lang.pick("BERBURU HEWAN BERBISA", "VENOMOUS ANIMAL HUNT")
        } else {
            lang.pick("LATIHAN MOUSE DAN KEYBOARD", "MOUSE AND KEYBOARD PRACTICE")
        },
    );
    let mut buttons = Vec::new();
    for i in 0..BRIEFINGS.len() {
        let action = if hunting {
            Action::Place(i)
        } else {
            Action::Mission(i)
        };
        let b = (10, 46 + i as i32 * 31, 300, 28, action);
        button(c, b, "", i == selected);
        let (name, about, stars, best) = if hunting {
            let place = &PLACES[i];
            let names = place.venomous.map(|a| lang.pick(a.name().0, a.name().1));
            (
                place.name,
                names.join(", "),
                save.hunt_stars[i],
                save.hunt_best[i],
            )
        } else {
            let m = &BRIEFINGS[i];
            let about = lang.pick(m.trains.0, m.trains.1).to_string();
            (m.name, about, save.stars[i], save.best[i])
        };
        let title = format!("{}. {}", i + 1, lang.pick(name.0, name.1));
        c.text(18, b.1 + 5, 1, WHITE, &title);
        c.text(18, b.1 + 17, 1, GREY, &about);
        for s in 0..3 {
            c.star(274 + s * 10, b.1 + 5, stars > s as u8);
        }
        if best > 0 {
            c.right(302, b.1 + 17, 1, GREY, &best.to_string());
        }
        buttons.push(b);
    }
    let y = 205;
    c.text(10, y + 5, 1, GREY, &format!("MOUSE {}", save.sensitivity));
    let small = [
        ((68, y, 18, 18, Action::Softer), "-"),
        ((90, y, 18, 18, Action::Sharper), "+"),
        (
            (182, y, 58, 18, Action::Language),
            lang.pick("ENGLISH", "BAHASA"),
        ),
        ((250, y, 60, 18, Action::Quit), lang.pick("KELUAR", "QUIT")),
    ];
    for (b, label) in small {
        button(c, b, label, selected == buttons.len());
        buttons.push(b);
    }
    let other = (112, y, 66, 18, Action::Tab);
    let label = if hunting {
        lang.pick("LATIHAN", "PRACTICE")
    } else {
        lang.pick("BERBURU", "HUNT")
    };
    button(c, other, label, selected == buttons.len());
    buttons.push(other);
    c.centered(
        229,
        1,
        0x5d657c,
        lang.pick(
            "F11 LAYAR PENUH  F2 HEMAT  F3 FPS",
            "F11 FULLSCREEN  F2 FAST  F3 FPS",
        ),
    );
    buttons
}

pub(crate) fn dim(c: &mut Canvas) {
    for p in &mut c.px {
        *p = (*p >> 2) & 0x3f3f3f;
    }
}

pub fn briefing(c: &mut Canvas, lang: Lang, mission: usize, selected: usize) -> Vec<Button> {
    dim(c);
    let m = &BRIEFINGS[mission];
    c.centered(36, 3, YELLOW, lang.pick(m.name.0, m.name.1));
    c.centered(64, 1, GREY, lang.pick(m.trains.0, m.trains.1));
    for (i, line) in m.how.iter().enumerate() {
        c.centered(96 + i as i32 * 18, 1, WHITE, lang.pick(line.0, line.1));
    }
    row_of(
        180,
        &[
            (lang.pick("MULAI", "START"), Action::Start),
            (lang.pick("KEMBALI", "BACK"), Action::Menu),
        ],
        selected,
        c,
    )
}

pub fn pause(c: &mut Canvas, lang: Lang, selected: usize, sensitivity: u32) -> Vec<Button> {
    dim(c);
    c.centered(60, 3, YELLOW, lang.pick("JEDA", "PAUSED"));
    let mut buttons = row_of(
        112,
        &[
            (lang.pick("LANJUT", "RESUME"), Action::Resume),
            (lang.pick("ULANGI", "RETRY"), Action::Retry),
            ("MENU", Action::Menu),
        ],
        selected,
        c,
    );
    c.centered(
        152,
        1,
        GREY,
        &format!(
            "{} {sensitivity}",
            lang.pick("KEPEKAAN MOUSE", "MOUSE SENSITIVITY")
        ),
    );
    for (b, label) in [
        ((132, 166, 24, 18, Action::Softer), "-"),
        ((164, 166, 24, 18, Action::Sharper), "+"),
    ] {
        button(c, b, label, selected == buttons.len());
        buttons.push(b);
    }
    buttons
}

pub struct Report {
    pub outcome: crate::game::Outcome,
    pub record: bool,
}

pub fn results(c: &mut Canvas, lang: Lang, g: &Game, r: &Report, selected: usize) -> Vec<Button> {
    dim(c);
    let o = &r.outcome;
    let title = if o.won {
        lang.pick("BERHASIL!", "WELL DONE!")
    } else {
        lang.pick("GAGAL", "FAILED")
    };
    c.centered(20, 3, if o.won { GREEN } else { RED }, title);
    for s in 0..3 {
        c.star(137 + s * 20, 50, o.stars > s as u8);
    }
    let s = &g.stats;
    let mut lines = vec![
        (lang.pick("NILAI", "SCORE"), o.score.to_string()),
        (lang.pick("WAKTU", "TIME"), clock(g.time)),
    ];
    if g.mission != Mission::Move {
        lines.push((
            lang.pick("AKURASI", "ACCURACY"),
            format!("{}% ({}/{})", s.accuracy(), s.hits, s.shots),
        ));
    }
    match g.mission {
        Mission::Aim if s.kills > 0 => {
            lines.push((
                lang.pick("DETIK PER SASARAN", "SECONDS PER TARGET"),
                format!("{:.2}", g.time / s.kills as f32),
            ));
            lines.push((
                lang.pick("KENA TENGAH", "BULLSEYES"),
                s.bullseyes.to_string(),
            ));
        }
        Mission::Keys => lines.push((
            lang.pick("SALAH SENJATA", "WRONG WEAPON"),
            s.wrong.to_string(),
        )),
        Mission::Arena => lines.push((
            lang.pick("MONSTER KALAH", "MONSTERS DOWN"),
            s.kills.to_string(),
        )),
        _ => {}
    }
    for (i, (name, value)) in lines.iter().enumerate() {
        let y = 70 + i as i32 * 14;
        c.text(60, y, 1, GREY, name);
        c.right(260, y, 1, WHITE, value);
    }
    if r.record {
        c.centered(
            146,
            1,
            YELLOW,
            lang.pick("* REKOR BARU! *", "* NEW RECORD! *"),
        );
    }
    let advice = [
        lang.pick(
            "BERHENTI SEJENAK DI SASARAN, BARU KLIK.",
            "SETTLE ON THE TARGET, THEN CLICK.",
        ),
        lang.pick(
            "SUDAH TEPAT. SEKARANG COBA LEBIH CEPAT.",
            "GOOD. NOW TRY TO BE FASTER.",
        ),
        lang.pick(
            "LIHAT WARNA DULU, BARU TEKAN 1 ATAU 2.",
            "LOOK AT THE COLOUR, THEN PRESS 1 OR 2.",
        ),
        lang.pick(
            "TERUS BERGERAK KE SAMPING SAMBIL MENEMBAK.",
            "KEEP STRAFING WHILE YOU SHOOT.",
        ),
        lang.pick(
            "LUAR BIASA! KEJAR REKOR BARU.",
            "EXCELLENT! GO FOR A NEW RECORD.",
        ),
    ];
    c.centered(166, 1, WHITE, advice[o.advice]);
    row_of(
        190,
        &[
            (lang.pick("ULANGI", "RETRY"), Action::Retry),
            ("MENU", Action::Menu),
        ],
        selected,
        c,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    /// Every text in both languages has glyphs and fits on the screen.
    #[test]
    fn all_screens_draw_in_both_languages() {
        for lang in [Lang::Id, Lang::En] {
            for b in &BRIEFINGS {
                let all = [b.name, b.trains].into_iter().chain(b.how);
                for t in all.map(|t| lang.pick(t.0, t.1)) {
                    assert!(t.bytes().all(font::has), "no glyph in {t:?}");
                    assert!(font::width(t, 1) <= W as i32 - 4, "{t:?} is too wide");
                }
            }
            let art = Art::new();
            let mut c = Canvas::new();
            for m in Mission::ALL {
                let g = Game::new(m, 9);
                world(&mut c, &art, &g, 1);
                world(&mut c, &art, &g, 2);
                hud(&mut c, &art, &g, lang);
                let report = Report {
                    outcome: g.outcome(),
                    record: true,
                };
                results(&mut c, lang, &g, &report, 0);
                briefing(&mut c, lang, m.index(), 0);
            }
            pause(&mut c, lang, 0, 8);
            for hunting in [false, true] {
                let save = Default::default();
                assert_eq!(menu(&mut c, lang, 0, &save, hunting).len(), 10);
            }
        }
    }
}
