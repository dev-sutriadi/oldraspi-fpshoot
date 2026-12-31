//! Drawing: the sky, the round, the menus and the hangar.

use crate::art::{blit, Art};
use crate::game::{Drop, Game, Kind, BOTTOM, TOP};
use crate::save::Save;
use crate::shop::{Item, TABS, TAB_NAMES};
use ruztpi_common::canvas::{self, Canvas, GREEN, GREY, H, PANEL, RED, W, WHITE, YELLOW};
use ruztpi_common::font;
use ruztpi_common::lang::Lang;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Launch,
    Earlier,
    Later,
    Hangar,
    Tab(usize),
    Choose(Item),
    Resume,
    Retry,
    Menu,
    Language,
    Quit,
}

pub type Button = canvas::Button<Action>;

pub const PAUSE_AREA: (i32, i32, i32, i32) = (W as i32 - 16, 0, 16, 13);
pub const BOMB_AREA: (i32, i32, i32, i32) = (168, 0, 40, 13);

pub const SECTORS: [(&str, &str); 5] = [
    ("BINTANG BIRU", "BLUE STAR"),
    ("SABUK ES", "ICE BELT"),
    ("PUING GURUN", "RUST FIELD"),
    ("KABUT UNGU", "PURPLE NEBULA"),
    ("MARKAS MUSUH", "ENEMY BASE"),
];

pub fn look(sector: u32) -> usize {
    (sector as usize - 1) % SECTORS.len()
}

/// A scrolling sky: three layers of stars and a planet far away.
pub fn sky(c: &mut Canvas, sector: u32, time: f32) {
    let (back, planet, haze) = [
        (0x070a1c, 0x1d3a6e, 0x0b1230),
        (0x061418, 0x2d5f6e, 0x0a2129),
        (0x170d07, 0x6e4322, 0x24150b),
        (0x12071a, 0x4c2466, 0x1d0c2b),
        (0x170509, 0x641c24, 0x26090f),
    ][look(sector)];
    c.px.fill(back);
    for i in 0..7u32 {
        let x = ((i * 97) as f32 - time * 4.0).rem_euclid(420.0) as i32 - 50;
        c.disc(x, 30 + (i * 71 % 190) as i32, 18 + (i % 3) as i32 * 7, haze);
    }
    let x = (300.0 - time * 2.0).rem_euclid(440.0) as i32 - 60;
    c.disc(x, 178, 30, planet);
    c.disc(x + 7, 184, 24, haze);
    for (layer, (speed, colour)) in [(12.0, 0x4a5575), (30.0, 0x9aa0ae), (70.0, 0xf4f4f4)]
        .into_iter()
        .enumerate()
    {
        for i in 0..34 - layer as u32 * 9 {
            let n = (i * 2654435761u32).wrapping_add(layer as u32 * 977);
            let x = ((n % 320) as f32 - time * speed).rem_euclid(320.0) as i32;
            let y = (n / 320 % H as u32) as i32;
            c.rect(x, y, 1 + layer as i32 / 2, 1, colour);
        }
    }
}

fn bar(c: &mut Canvas, x: i32, label: &str, value: f32, most: f32, colour: u32) {
    c.text(x, 3, 1, WHITE, label);
    let left = x + font::width(label, 1) + 3;
    c.rect(left, 3, 42, 7, PANEL);
    let full = (40.0 * value / most.max(1.0)).ceil() as i32;
    c.rect(left + 1, 4, full.clamp(0, 40), 5, colour);
}

fn coin(c: &mut Canvas, x: i32, y: i32, age: f32) {
    let half = [3, 2, 1, 2][(age * 8.0) as usize % 4];
    c.rect(x - half, y - 2, half * 2 + 1, 5, 0xc58a12);
    c.rect(x - half + 1, y - 3, (half * 2 - 1).max(1), 7, YELLOW);
}

pub fn scene(c: &mut Canvas, g: &Game, art: &Art, lang: Lang) {
    sky(c, g.sector, g.time);
    for p in &g.pickups {
        let (x, y) = (p.x as i32, p.y as i32);
        let (colour, sign) = match p.drop {
            Drop::Coin => {
                coin(c, x, y, p.age);
                continue;
            }
            Drop::Repair => (GREEN, "+"),
            Drop::Bomb => (RED, "*"),
            Drop::Shield => (0x2fb6d6, "O"),
        };
        c.disc(x, y, 6, colour);
        c.text(x - 2, y - 3, 1, WHITE, sign);
    }
    for e in &g.enemies {
        let frame = (e.age * 7.0) as usize % 4;
        let white = e.flash > 0.0;
        if e.kind == Kind::Boss {
            blit(c, &art.bosses[look(g.sector)], e.x, e.y, white);
        } else {
            blit(
                c,
                &art.enemies[e.kind as usize * 4 + frame],
                e.x,
                e.y,
                white,
            );
        }
        if e.slow > 0.0 {
            c.rect(e.x as i32 - 5, (e.y + e.r) as i32 + 1, 10, 1, 0x8fe3ff);
        }
    }
    let tail = [WHITE, 0xfff6c0, 0xff9a2e, 0x8fe3ff][g.loadout.ammo];
    for s in &g.shots {
        let (x, y) = (s.x as i32, s.y as i32);
        if s.missile {
            c.rect(x - 4, y - 1, 7, 3, GREY);
            c.rect(x + 3, y, 2, 1, RED);
            c.rect(x - 7, y, 3, 1, 0xff9a2e);
        } else if s.laser {
            c.rect(x - 9, y - 1, 18, 3, 0xe2483d);
            c.rect(x - 8, y, 17, 1, tail);
        } else {
            c.rect(x - 3, y - 1, 6, 2, YELLOW);
            c.rect(x + 1, y - 1, 3, 2, tail);
        }
    }
    for o in &g.orbs {
        let (x, y) = (o.x as i32, o.y as i32);
        c.disc(x, y, 3, 0xff4fa0);
        c.rect(x - 1, y - 1, 2, 2, WHITE);
    }
    if g.hull > 0.0 {
        for i in 0..g.loadout.drones {
            let (x, y) = g.drone_at(i);
            blit(c, &art.drone, x, y, false);
        }
        // Blinks while it cannot be hurt.
        if !g.safe() || ((g.time * 14.0) as u32).is_multiple_of(2) {
            let pose = if g.tilt < 0.0 {
                1
            } else if g.tilt > 0.0 {
                2
            } else if ((g.time * 10.0) as u32).is_multiple_of(2) {
                3
            } else {
                0
            };
            blit(c, &art.ships[g.loadout.ship * 4 + pose], g.x, g.y, false);
        }
        if g.shield > 0.0 {
            let strength = g.shield / g.loadout.shield.max(1.0);
            for i in 0..24 {
                let a = i as f32 / 24.0 * std::f32::consts::TAU + g.time * 2.0;
                if (i as f32) < 24.0 * strength {
                    c.dot(
                        (g.x + a.cos() * 19.0) as i32,
                        (g.y + a.sin() * 15.0) as i32,
                        0x8fe3ff,
                    );
                }
            }
        }
    }
    for b in &g.blasts {
        let t = b.age / 0.4;
        let (x, y) = (b.x as i32, b.y as i32);
        c.disc(x, y, (b.r * (1.0 - t) * 0.7) as i32, 0xff9a2e);
        c.disc(x, y, (b.r * (1.0 - t) * 0.35) as i32, 0xfff6c0);
        for i in 0..8 {
            let a = i as f32 * 0.785 + b.r;
            let d = b.r * (0.4 + t);
            c.rect(
                x + (a.cos() * d) as i32,
                y + (a.sin() * d) as i32,
                2,
                2,
                YELLOW,
            );
        }
    }

    // The bar on top.
    c.rect(0, 0, W as i32, TOP as i32 - 1, 0x10131c);
    bar(
        c,
        2,
        "HP",
        g.hull,
        g.loadout.hull,
        if g.flash > 0.0 { RED } else { GREEN },
    );
    if g.loadout.shield > 0.0 {
        bar(
            c,
            64,
            lang.pick("PRS", "SHD"),
            g.shield,
            g.loadout.shield,
            0x2fb6d6,
        );
    }
    c.text(BOMB_AREA.0 + 4, 3, 1, WHITE, &format!("BOM {}", g.bombs));
    coin(c, 216, 6, 0.0);
    c.text(222, 3, 1, YELLOW, &g.credits.to_string());
    c.right(PAUSE_AREA.0 - 4, 3, 1, WHITE, &g.score.to_string());
    c.rect(PAUSE_AREA.0 + 4, 3, 2, 7, WHITE);
    c.rect(PAUSE_AREA.0 + 9, 3, 2, 7, WHITE);
    if let Some(boss) = g.boss() {
        c.rect(60, BOTTOM as i32 - 3, 200, 5, PANEL);
        let full = (198.0 * boss.hp / boss.max) as i32;
        c.rect(61, BOTTOM as i32 - 2, full.max(0), 3, RED);
    }
    if g.time < 2.0 {
        let name = SECTORS[look(g.sector)];
        c.centered(70, 2, WHITE, &format!("SEKTOR {}", g.sector));
        c.centered(92, 1, YELLOW, lang.pick(name.0, name.1));
    }
    if g.warning > 0.0 && ((g.warning * 4.0) as u32).is_multiple_of(2) {
        c.centered(104, 2, RED, lang.pick("BOS DATANG!", "BOSS AHEAD!"));
    }
}

fn button(c: &mut Canvas, out: &mut Vec<Button>, b: Button, label: &str, selected: usize) {
    canvas::button(c, b, label, out.len() == selected);
    out.push(b);
}

pub fn menu(
    c: &mut Canvas,
    art: &Art,
    lang: Lang,
    selected: usize,
    save: &Save,
    sector: u32,
) -> Vec<Button> {
    let mut out = Vec::new();
    c.centered(20, 3, YELLOW, "RUZTPI ANGKASA");
    blit(c, &art.ships[save.ship * 4 + 3], 90.0, 62.0, false);
    blit(c, &art.enemies[1], 205.0, 56.0, false);
    blit(c, &art.enemies[5], 232.0, 70.0, false);
    let name = SECTORS[look(sector)];
    let launch = format!("{} {sector}", lang.pick("TERBANG: SEKTOR", "FLY: SECTOR"));
    button(
        c,
        &mut out,
        (88, 90, 144, 22, Action::Launch),
        &launch,
        selected,
    );
    button(
        c,
        &mut out,
        (64, 90, 20, 22, Action::Earlier),
        "-",
        selected,
    );
    button(c, &mut out, (236, 90, 20, 22, Action::Later), "+", selected);
    c.centered(116, 1, GREY, lang.pick(name.0, name.1));
    button(
        c,
        &mut out,
        (88, 132, 144, 20, Action::Hangar),
        lang.pick("HANGAR (UPGRADE)", "HANGAR (UPGRADE)"),
        selected,
    );
    button(
        c,
        &mut out,
        (88, 156, 70, 18, Action::Language),
        lang.pick("ENGLISH", "INDONESIA"),
        selected,
    );
    button(
        c,
        &mut out,
        (162, 156, 70, 18, Action::Quit),
        lang.pick("KELUAR", "QUIT"),
        selected,
    );
    let money = format!(
        "{} {}   {} {}",
        lang.pick("KOIN", "COINS"),
        save.credits,
        lang.pick("REKOR", "BEST"),
        save.best
    );
    c.centered(184, 1, WHITE, &money);
    c.centered(
        200,
        1,
        GREY,
        lang.pick(
            "GERAK: PANAH/WASD ATAU MOUSE/PENA",
            "MOVE: ARROWS/WASD OR MOUSE/PEN",
        ),
    );
    c.centered(
        212,
        1,
        GREY,
        lang.pick(
            "TEMBAK OTOMATIS (T), BOM: X/KLIK KANAN",
            "AUTO FIRE (T), BOMB: X/RIGHT CLICK",
        ),
    );
    c.centered(224, 1, GREY, lang.pick("JEDA: ESC", "PAUSE: ESC"));
    out
}

pub fn hangar(
    c: &mut Canvas,
    art: &Art,
    lang: Lang,
    selected: usize,
    save: &Save,
    tab: usize,
) -> Vec<Button> {
    let mut out = Vec::new();
    canvas::dim(c);
    c.text(6, 6, 2, YELLOW, "HANGAR");
    coin(c, 236, 12, 0.0);
    c.text(244, 9, 1, YELLOW, &save.credits.to_string());
    blit(c, &art.ships[save.ship * 4], 130.0, 13.0, false);
    for (i, name) in TAB_NAMES.iter().enumerate() {
        let b = (4 + i as i32 * 79, 26, 75, 16, Action::Tab(i));
        button(c, &mut out, b, lang.pick(name.0, name.1), selected);
        if i == tab {
            c.rect(b.0 + 2, b.1 + b.3, b.2 - 4, 2, YELLOW);
        }
    }
    for (row, &item) in TABS[tab].iter().enumerate() {
        let y = 48 + row as i32 * 29;
        let level = save.level(item);
        let name = item.name();
        c.rect(
            4,
            y,
            312,
            26,
            if save.equipped(item) { 0x263a5e } else { PANEL },
        );
        c.text(9, y + 4, 1, WHITE, lang.pick(name.0, name.1));
        let text = item.about();
        c.text(9, y + 15, 1, GREY, lang.pick(text.0, text.1));
        if item.max_level() > 1 {
            for i in 0..item.max_level() {
                let lit = if i < level { GREEN } else { 0x424a60 };
                c.rect(166 + i32::from(i) * 9, y + 4, 7, 7, lit);
            }
        }
        let price = item.price(level);
        let label = if item.equips() && level > 0 && !save.equipped(item) {
            lang.pick("PAKAI", "USE").to_string()
        } else {
            match price {
                Some(p) if level == 0 => format!("{} {p}", lang.pick("BELI", "BUY")),
                Some(p) => format!("+1  {p}"),
                None if item.equips() => lang.pick("DIPAKAI", "IN USE").to_string(),
                None => lang.pick("PENUH", "MAX").to_string(),
            }
        };
        button(
            c,
            &mut out,
            (230, y + 4, 82, 18, Action::Choose(item)),
            &label,
            selected,
        );
    }
    button(
        c,
        &mut out,
        (60, 204, 96, 20, Action::Launch),
        lang.pick("TERBANG", "FLY"),
        selected,
    );
    button(
        c,
        &mut out,
        (164, 204, 96, 20, Action::Menu),
        lang.pick("KEMBALI", "BACK"),
        selected,
    );
    c.centered(
        229,
        1,
        GREY,
        lang.pick(
            "KOIN DARI MUSUH TETAP ANDA SIMPAN",
            "COINS YOU COLLECT ARE KEPT",
        ),
    );
    out
}

pub fn pause(c: &mut Canvas, lang: Lang, selected: usize) -> Vec<Button> {
    let mut out = Vec::new();
    canvas::dim(c);
    c.centered(70, 3, WHITE, lang.pick("JEDA", "PAUSED"));
    button(
        c,
        &mut out,
        (100, 110, 120, 20, Action::Resume),
        lang.pick("LANJUT", "RESUME"),
        selected,
    );
    button(
        c,
        &mut out,
        (100, 136, 120, 20, Action::Retry),
        lang.pick("ULANGI SEKTOR", "RETRY SECTOR"),
        selected,
    );
    button(
        c,
        &mut out,
        (100, 162, 120, 20, Action::Menu),
        "MENU",
        selected,
    );
    out
}

pub fn results(c: &mut Canvas, lang: Lang, g: &Game, record: bool, selected: usize) -> Vec<Button> {
    let mut out = Vec::new();
    canvas::dim(c);
    if g.won {
        c.centered(38, 2, GREEN, lang.pick("SEKTOR AMAN!", "SECTOR CLEAR!"));
    } else {
        c.centered(38, 2, RED, lang.pick("PESAWAT HANCUR", "SHIP LOST"));
    }
    let lines = [
        format!("{} {}", lang.pick("NILAI", "SCORE"), g.score),
        format!("{} {}", lang.pick("MUSUH JATUH", "ENEMIES DOWN"), g.kills),
        format!(
            "{} {}",
            lang.pick("KOIN DIDAPAT", "COINS EARNED"),
            g.credits
        ),
    ];
    for (i, line) in lines.iter().enumerate() {
        c.centered(70 + i as i32 * 14, 1, WHITE, line);
    }
    if record {
        c.centered(116, 1, YELLOW, lang.pick("REKOR BARU!", "NEW RECORD!"));
    }
    button(
        c,
        &mut out,
        (92, 134, 136, 20, Action::Hangar),
        lang.pick("HANGAR (UPGRADE)", "HANGAR (UPGRADE)"),
        selected,
    );
    let next = if g.won {
        (lang.pick("SEKTOR BERIKUT", "NEXT SECTOR"), Action::Launch)
    } else {
        (lang.pick("COBA LAGI", "TRY AGAIN"), Action::Retry)
    };
    button(c, &mut out, (92, 160, 136, 20, next.1), next.0, selected);
    button(
        c,
        &mut out,
        (92, 186, 136, 20, Action::Menu),
        "MENU",
        selected,
    );
    out
}
