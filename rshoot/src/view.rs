//! Draws the hunting game: the scene, the aim circle and its screens.

use crate::hunt::{
    Animal, Hunt, Outcome, CLIP, PENALTY, PLACES, ROUND, STAGES, VIEW_H, VIEW_W, WORLD_W,
};
use crate::save::Save;
use ruztpi_common::canvas::{
    button, clock, dim, row_of, Canvas, GREEN, GREY, H, INK, PANEL, RED, W, WHITE, YELLOW,
};
use ruztpi_common::font;
use ruztpi_common::lang::Lang;
use ruztpi_common::picture::{Picture, CLEAR};

/// What a button of a menu screen does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Place(usize),
    Start,
    Resume,
    Retry,
    Menu,
    Softer,
    Sharper,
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
    c.centered(
        229,
        1,
        0x5d657c,
        lang.pick("F11 LAYAR PENUH  F3 FPS", "F11 FULLSCREEN  F3 FPS"),
    );
    buttons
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
    for (row, line) in h.background.chunks(WORLD_W as usize).enumerate() {
        c.px[row * W..][..W].copy_from_slice(&line[cam as usize..][..W]);
    }
    for (i, spot) in h.spots.iter().enumerate() {
        for actor in h.actors.iter().filter(|a| a.spot == i) {
            let (x, y) = h.place(actor);
            let half = spot.size / 2.0;
            blit(
                c,
                &h.pictures[actor.animal as usize],
                (x - half).round() as i32 - cam,
                (y - half).round() as i32,
                spot.size as i32,
                spot.mirror,
                VIEW_H,
            );
        }
        cover(c, &spot.cover, spot.left - cam, spot.top);
    }
    // Arrows for animals out of view. One colour: they say where, not what.
    for actor in &h.actors {
        let (x, y) = h.place(actor);
        let x = x as i32 - cam;
        let y = (y as i32).clamp(20, VIEW_H - 8);
        for i in 0..6 {
            if x < 0 {
                c.rect(3 + i, y - i, 1, i * 2 + 1, WHITE);
            } else if x >= VIEW_W {
                c.rect(VIEW_W - 4 - i, y - i, 1, i * 2 + 1, WHITE);
            }
        }
    }
    for n in &h.notes {
        let name = lang.pick(n.animal.name().0, n.animal.name().1);
        let (text, color) = if n.points > 0 {
            (format!("+{} {name}", n.points), YELLOW)
        } else {
            let kept = lang.pick("DILINDUNGI!", "PROTECTED!");
            (format!("{} {name} {kept}", n.points), RED)
        };
        let width = font::width(&text, 1);
        let x = (n.x as i32 - cam - width / 2).clamp(2, (VIEW_W - width - 2).max(2));
        let y = (n.y - 14.0 - n.age * 18.0).max(2.0) as i32;
        c.text(x, y, 1, color, &text);
    }
}

/// A ring with a dot, without hands or a weapon. It never changes colour over
/// an animal, so it does not tell venomous and protected apart.
fn circle(c: &mut Canvas, x: i32, y: i32, radius: f32, color: u32) {
    let r = radius as i32 + 2;
    for j in -r..=r {
        for i in -r..=r {
            let d = ((i * i + j * j) as f32).sqrt();
            let ring = (d - radius).abs();
            let tick = (i == 0 || j == 0) && d > radius - 3.0 && d <= radius + 2.0;
            if y + j >= VIEW_H {
                continue;
            }
            if ring < 0.7 || tick || (i == 0 && j == 0) {
                c.dot(x + i, y + j, color);
            } else if ring < 1.6 {
                c.dot(x + i, y + j, INK);
            }
        }
    }
}

pub fn hud(c: &mut Canvas, h: &Hunt, lang: Lang) {
    let (x, y) = (h.aim.0 as i32 - h.camera(), h.aim.1 as i32);
    if h.flash > 0.0 {
        c.disc(x, y, 4, YELLOW);
    }
    let radius = if h.flash > 0.0 { 12.0 } else { 9.0 };
    circle(c, x, y, radius, WHITE);
    if h.reloading > 0.0 {
        c.centered(8, 1, YELLOW, lang.pick("MENGISI PELURU...", "RELOADING..."));
    } else if h.ammo == 0 {
        c.centered(
            8,
            1,
            RED,
            lang.pick("TEKAN R: ISI PELURU", "PRESS R TO RELOAD"),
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
    c.text(58, top, 1, GREY, lang.pick("NILAI", "SCORE"));
    c.text(58, bottom, 1, WHITE, &h.score.to_string());
    c.text(
        126,
        top,
        1,
        GREY,
        lang.pick("DILINDUNGI KENA", "PROTECTED HIT"),
    );
    let color = if h.stats.protected > 0 { RED } else { GREEN };
    c.text(126, bottom, 1, color, &h.stats.protected.to_string());
    c.right(314, top, 1, GREY, lang.pick("PELURU (R)", "AMMO (R)"));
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
        c.rect(mid - 24, y, 48, 40, 0xb8c8b0);
        blit(c, &h.pictures[a as usize], mid - 20, y, 40, false, H as i32);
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
    let warning = lang.pick("JANGAN TEMBAK, DILINDUNGI:", "HOLD FIRE, PROTECTED:");
    c.centered(98, 1, RED, &format!("{warning} -{PENALTY}"));
    portraits(c, h, lang, 110, &place.protected, RED);
    c.centered(
        170,
        1,
        GREY,
        lang.pick(
            "60 DETIK. CEPAT = +50. R ISI PELURU.",
            "60 SECONDS. QUICK = +50. R RELOADS.",
        ),
    );
    row_of(
        190,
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
            lang.pick("DILINDUNGI KENA", "PROTECTED HIT"),
            s.protected.to_string(),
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
                    h.step(&Default::default(), 1.0 / 30.0, 8);
                }
                scene(&mut c, &h, lang);
                hud(&mut c, &h, lang);
                briefing(&mut c, lang, &h, 0);
                pause(&mut c, lang, 0, 8);
                assert_eq!(menu(&mut c, lang, 0, &Default::default()).len(), 9);
                let report = Report {
                    outcome: h.outcome(),
                    record: true,
                };
                results(&mut c, lang, &h, &report, 0);
                let names = place.venomous.map(|a| lang.pick(a.name().0, a.name().1));
                assert!(font::width(&names.join(", "), 1) <= 250, "{names:?}");
                for a in place.venomous.iter().chain(&place.protected) {
                    let name = lang.pick(a.name().0, a.name().1);
                    assert!(name.bytes().all(font::has), "no glyph in {name:?}");
                    assert!(font::width(name, 1) <= 104, "{name} is too wide");
                }
            }
        }
    }
}
