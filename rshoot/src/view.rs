//! Draws the hunting game: the scene, the aim circle and its screens.

use crate::hunt::{
    Animal, Hunt, Kind, Outcome, CLIP, HARMLESS_PENALTY, PENALTY, PLACES, ROUND, STAGES, VIEW_H,
    VIEW_W, WORLD_W,
};
use crate::save::Save;
use ruztpi_common::canvas::{
    button, clock, dim, row_of, Canvas, GREEN, GREY, H, INK, PANEL, RED, W, WHITE, YELLOW,
};
use ruztpi_common::font;
use ruztpi_common::lang::Lang;
use ruztpi_common::picture::{Picture, CLEAR};

/// Touch areas of the status bar, so a pen needs no keyboard.
pub const PAUSE_AREA: (i32, i32, i32, i32) = (196, VIEW_H + 4, 28, 24);
pub const AMMO_AREA: (i32, i32, i32, i32) = (236, VIEW_H, 84, 32);

/// What a button of a menu screen does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Place(usize),
    Start,
    Resume,
    Retry,
    Menu,
    Language,
    Quit,
}

pub type Button = ruztpi_common::canvas::Button<Action>;

pub struct Report {
    pub outcome: Outcome,
    pub record: bool,
}

pub fn menu(c: &mut Canvas, lang: Lang, selected: usize, save: &Save) -> Vec<Button> {
    c.px.fill(INK);
    c.centered(8, 3, YELLOW, "RUZTPI SHOOT");
    c.centered(
        34,
        1,
        GREY,
        lang.pick("BERBURU HEWAN BERBISA", "VENOMOUS ANIMAL HUNT"),
    );
    let mut buttons = Vec::new();
    for (i, place) in PLACES.iter().enumerate().take(STAGES) {
        let b = (10, 46 + i as i32 * 31, 300, 28, Action::Place(i));
        button(c, b, "", i == selected);
        let title = format!("{}. {}", i + 1, lang.pick(place.name.0, place.name.1));
        let names = place.venomous.map(|a| lang.pick(a.name().0, a.name().1));
        c.text(18, b.1 + 5, 1, WHITE, &title);
        c.text(18, b.1 + 17, 1, GREY, &names.join(", "));
        for s in 0..3 {
            c.star(274 + s * 10, b.1 + 5, save.stars[i] > s as u8);
        }
        if save.best[i] > 0 {
            c.right(302, b.1 + 17, 1, GREY, &save.best[i].to_string());
        }
        buttons.push(b);
    }
    let y = 205;
    let small = [
        (
            (96, y, 58, 18, Action::Language),
            lang.pick("ENGLISH", "BAHASA"),
        ),
        ((166, y, 60, 18, Action::Quit), lang.pick("KELUAR", "QUIT")),
    ];
    for (b, label) in small {
        button(c, b, label, selected == buttons.len());
        buttons.push(b);
    }
    c.centered(
        229,
        1,
        0x5d657c,
        lang.pick("F11 LAYAR PENUH  F3 FPS", "F11 FULLSCREEN  F3 FPS"),
    );
    buttons
}

pub fn pause(c: &mut Canvas, lang: Lang, selected: usize) -> Vec<Button> {
    dim(c);
    c.centered(60, 3, YELLOW, lang.pick("JEDA", "PAUSED"));
    row_of(
        112,
        &[
            (lang.pick("LANJUT", "RESUME"), Action::Resume),
            (lang.pick("ULANGI", "RETRY"), Action::Retry),
            ("MENU", Action::Menu),
        ],
        selected,
        c,
    )
}

/// A picture stretched to a `size` wide square at (left, top), cut at `bottom`.
fn blit(c: &mut Canvas, p: &Picture, left: i32, top: i32, size: i32, mirror: bool, bottom: i32) {
    for y in top.max(0)..(top + size).min(bottom) {
        let v = ((y - top) * p.h as i32 / size) as usize;
        for x in left.max(0)..(left + size).min(W as i32) {
            let mut u = ((x - left) * p.w as i32 / size) as usize;
            if mirror {
                u = p.w - 1 - u;
            }
            let color = p.px[v * p.w + u];
            if color != CLEAR {
                c.px[y as usize * W + x as usize] = color;
            }
        }
    }
}

fn cover(c: &mut Canvas, p: &Picture, left: i32, top: i32) {
    for y in top.max(0)..(top + p.h as i32).min(VIEW_H) {
        for x in left.max(0)..(left + p.w as i32).min(VIEW_W) {
            let color = p.px[(y - top) as usize * p.w + (x - left) as usize];
            if color != CLEAR {
                c.px[y as usize * W + x as usize] = color;
            }
        }
    }
}

pub fn scene(c: &mut Canvas, h: &Hunt, lang: Lang) {
    let cam = h.camera();
    let rows = h.background.px.chunks(WORLD_W as usize);
    for (row, line) in rows.enumerate() {
        c.px[row * W..][..W].copy_from_slice(&line[cam as usize..][..W]);
    }
    for (i, spot) in h.spots.iter().enumerate() {
        for actor in h.actors.iter().filter(|a| a.spot == i) {
            let (x, y) = h.place(actor);
            let half = spot.size / 2.0;
            blit(
                c,
                h.picture(actor),
                (x - half).round() as i32 - cam,
                (y - half).round() as i32,
                spot.size as i32,
                actor.facing < 0.0,
                VIEW_H,
            );
        }
        cover(c, &spot.cover, spot.left - cam, spot.top);
    }
    if h.flash > 0.0 {
        let (x, y) = (h.shot.0 as i32 - cam, (h.shot.1 as i32).min(VIEW_H - 6));
        c.disc(x, y, 5, YELLOW);
        c.disc(x, y, 2, WHITE);
    }
    // Arrows for animals out of view. One colour: they say where, not what.
    for actor in &h.actors {
        let (x, y) = h.place(actor);
        let x = x as i32 - cam;
        let y = (y as i32).clamp(20, VIEW_H - 8);
        for i in 0..6 {
            let (w, tall) = (1, i * 2 + 1);
            if x < 0 {
                c.rect(3 + i, y - i - 1, w, tall + 2, INK);
                c.rect(3 + i, y - i, w, tall, WHITE);
            } else if x >= VIEW_W {
                c.rect(VIEW_W - 4 - i, y - i - 1, w, tall + 2, INK);
                c.rect(VIEW_W - 4 - i, y - i, w, tall, WHITE);
            }
        }
    }
    for n in &h.notes {
        let name = lang.pick(n.animal.name().0, n.animal.name().1);
        let (text, color) = if n.points > 0 {
            (format!("+{} {name}", n.points), YELLOW)
        } else {
            (format!("{} {name}!", n.points), RED)
        };
        let width = font::width(&text, 1);
        let x = (n.x as i32 - cam - width / 2).clamp(2, (VIEW_W - width - 2).max(2));
        let y = (n.y - 14.0 - n.age * 18.0).max(2.0) as i32;
        c.text(x, y, 1, color, &text);
    }
}

/// The status bar. The aim circle itself is the X pointer, so it moves as fast
/// as the pen does however long a frame takes.
pub fn hud(c: &mut Canvas, h: &Hunt, lang: Lang) {
    if h.reloading > 0.0 {
        c.centered(8, 1, WHITE, lang.pick("MENGISI PELURU...", "RELOADING..."));
    } else if h.ammo == 0 {
        c.centered(
            8,
            1,
            RED,
            lang.pick("PELURU HABIS: KLIK KANAN / R", "EMPTY: RIGHT CLICK OR R"),
        );
    }
    c.rect(0, VIEW_H, W as i32, H as i32 - VIEW_H, PANEL);
    c.rect(0, VIEW_H, W as i32, 1, 0x4a5575);
    let top = VIEW_H + 4;
    let bottom = VIEW_H + 18;
    c.text(6, top, 1, GREY, lang.pick("SISA", "TIME"));
    let left = (ROUND - h.time).max(0.0).ceil();
    let color = if left <= 10.0 { RED } else { WHITE };
    c.text(6, bottom, 1, color, &clock(left));
    c.text(52, top, 1, GREY, lang.pick("NILAI", "SCORE"));
    c.text(52, bottom, 1, WHITE, &h.score.to_string());
    c.text(100, top, 1, GREY, lang.pick("SALAH TEMBAK", "WRONG SHOTS"));
    let color = if h.stats.wrong > 0 { RED } else { GREEN };
    c.text(100, bottom, 1, color, &h.stats.wrong.to_string());
    let (x, y, w, height) = PAUSE_AREA;
    c.rect(x, y, w, height, 0x4a5575);
    c.rect(x + 9, y + 6, 3, 12, WHITE);
    c.rect(x + 16, y + 6, 3, 12, WHITE);
    c.right(314, top, 1, GREY, lang.pick("ISI ULANG (R)", "RELOAD (R)"));
    for i in 0..CLIP {
        let x = 314 - (CLIP - i) as i32 * 9;
        let color = if i < h.ammo { YELLOW } else { 0x424a60 };
        c.rect(x + 1, bottom - 1, 3, 2, color);
        c.rect(x, bottom + 1, 5, 7, color);
    }
}

fn portraits(c: &mut Canvas, h: &Hunt, lang: Lang, y: i32, animals: &[Animal], color: u32) {
    let step = W as i32 / animals.len() as i32;
    for (i, &a) in animals.iter().enumerate() {
        let mid = step * i as i32 + step / 2;
        c.rect(mid - 25, y - 1, 50, 42, color);
        c.rect(mid - 24, y, 48, 40, 0xdce8d0);
        blit(
            c,
            &h.pictures[a as usize * 4],
            mid - 20,
            y,
            40,
            false,
            H as i32,
        );
        let name = lang.pick(a.name().0, a.name().1);
        c.text(mid - font::width(name, 1) / 2, y + 44, 1, WHITE, name);
    }
}

pub fn briefing(c: &mut Canvas, lang: Lang, h: &Hunt, selected: usize) -> Vec<Button> {
    dim(c);
    let place = &PLACES[h.stage];
    c.centered(6, 2, YELLOW, lang.pick(place.name.0, place.name.1));
    c.centered(
        28,
        1,
        GREEN,
        lang.pick("TEMBAK YANG BERBISA: +100", "SHOOT THE VENOMOUS: +100"),
    );
    portraits(c, h, lang, 40, &place.venomous, GREEN);
    let all = |kind| place.spared.iter().all(|a| a.kind() == kind);
    let warning = if all(Kind::Harmless) {
        format!(
            "{} -{HARMLESS_PENALTY}",
            lang.pick("JANGAN TEMBAK, TERNAK WARGA:", "HOLD FIRE, FARM ANIMALS:")
        )
    } else if all(Kind::Protected) {
        format!(
            "{} -{PENALTY}",
            lang.pick("JANGAN TEMBAK, DILINDUNGI:", "HOLD FIRE, PROTECTED:")
        )
    } else {
        format!(
            "{} -{HARMLESS_PENALTY}, {} -{PENALTY}",
            lang.pick("JANGAN TEMBAK:", "HOLD FIRE:"),
            lang.pick("PENYU DAN PINGUIN", "TURTLE AND PENGUIN")
        )
    };
    debug_assert!(font::width(&warning, 1) <= W as i32, "{warning}");
    c.centered(98, 1, RED, &warning);
    portraits(c, h, lang, 110, place.spared, RED);
    c.centered(
        180,
        1,
        GREY,
        lang.pick(
            "KLIK KANAN/R: ISI. SHIFT: KUNCI LAYAR.",
            "RIGHT CLICK/R: RELOAD. SHIFT: LOCK VIEW.",
        ),
    );
    c.centered(
        170,
        1,
        GREY,
        lang.pick(
            "60 DETIK. CEPAT = +50. PENA ATAU MOUSE.",
            "60 SECONDS. QUICK = +50. PEN OR MOUSE.",
        ),
    );
    row_of(
        192,
        &[
            (lang.pick("MULAI", "START"), Action::Start),
            (lang.pick("KEMBALI", "BACK"), Action::Menu),
        ],
        selected,
        c,
    )
}

pub fn results(c: &mut Canvas, lang: Lang, h: &Hunt, r: &Report, selected: usize) -> Vec<Button> {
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
    let s = &h.stats;
    let lines = [
        (lang.pick("NILAI", "SCORE"), o.score.to_string()),
        (
            lang.pick("BERBISA KENA", "VENOMOUS HIT"),
            s.hits.to_string(),
        ),
        (
            lang.pick("SALAH TEMBAK", "WRONG SHOTS"),
            s.wrong.to_string(),
        ),
        (
            lang.pick("AKURASI", "ACCURACY"),
            format!("{}% ({}/{})", s.accuracy(), s.hits, s.shots),
        ),
    ];
    for (i, (name, value)) in lines.iter().enumerate() {
        let y = 72 + i as i32 * 14;
        c.text(60, y, 1, GREY, name);
        c.right(260, y, 1, WHITE, value);
    }
    if r.record {
        c.centered(
            140,
            1,
            YELLOW,
            lang.pick("* REKOR BARU! *", "* NEW RECORD! *"),
        );
    }
    let advice = [
        lang.pick(
            "LIHAT DULU HEWANNYA, BARU TEMBAK.",
            "LOOK AT THE ANIMAL BEFORE YOU SHOOT.",
        ),
        lang.pick(
            "BERHENTI SEJENAK DI SASARAN, BARU KLIK.",
            "SETTLE ON THE TARGET, THEN CLICK.",
        ),
        lang.pick(
            "SUDAH TEPAT. SEKARANG COBA LEBIH CEPAT.",
            "GOOD. NOW TRY TO BE FASTER.",
        ),
        lang.pick(
            "LUAR BIASA! KEJAR REKOR BARU.",
            "EXCELLENT! GO FOR A NEW RECORD.",
        ),
    ];
    c.centered(162, 1, WHITE, advice[o.advice]);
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

    /// Every screen of every place draws, and the names have glyphs and fit.
    #[test]
    fn all_screens_draw_in_both_languages() {
        for lang in [Lang::Id, Lang::En] {
            let mut c = Canvas::new();
            for (stage, place) in PLACES.iter().enumerate() {
                let mut h = Hunt::new(stage, 3);
                for _ in 0..90 {
                    h.step(&Default::default(), 1.0 / 30.0);
                }
                scene(&mut c, &h, lang);
                hud(&mut c, &h, lang);
                briefing(&mut c, lang, &h, 0);
                pause(&mut c, lang, 0);
                assert_eq!(menu(&mut c, lang, 0, &Default::default()).len(), 7);
                let report = Report {
                    outcome: h.outcome(),
                    record: true,
                };
                results(&mut c, lang, &h, &report, 0);
                let names = place.venomous.map(|a| lang.pick(a.name().0, a.name().1));
                assert!(font::width(&names.join(", "), 1) <= 250, "{names:?}");
                // Each row of portraits shares the width of the screen.
                for row in [&place.venomous[..], place.spared] {
                    for a in row {
                        let name = lang.pick(a.name().0, a.name().1);
                        assert!(name.bytes().all(font::has), "no glyph in {name:?}");
                        let room = 320 / row.len().max(3) as i32;
                        assert!(font::width(name, 1) <= room, "{name} is too wide");
                    }
                }
            }
        }
    }
}
