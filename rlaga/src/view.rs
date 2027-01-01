//! Draws the fight and the menus.

use crate::ai::{Level, LEVELS};
use crate::art::{self, pose, Art, Tint};
use crate::fight::{
    Act, Fight, Fighter, Phase, Spark, ENERGY, SHOT_COST, SPECIAL_COST, TICKS, WINS,
};
use crate::great::{self, Hazard};
use crate::roster::{self, Element, Special, HEROES, ROSTER, STAGES};
use crate::save::{Journey, Save};
use crate::shield::Shield;
use ruztpi_common::canvas::{self, button, row_of, Canvas, BLUE, GREY, H, RED, W, WHITE, YELLOW};
use ruztpi_common::font;
use ruztpi_common::lang::Lang;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Continue,
    Story,
    Versus,
    Keys,
    Greats,
    Language,
    Sound,
    Quit,
    Hero(usize),
    Level(Level),
    Go,
    Again,
    Resume,
    Menu,
}

pub type Button = canvas::Button<Action>;

/// Screen row of the feet.
const GROUND: i32 = 224;

fn element(e: Element) -> usize {
    ROSTER.iter().position(|k| k.element == e).unwrap_or(0)
}

fn pose_of(f: &Fighter, ticks: u32) -> usize {
    let (before, during, _) = f.frames();
    let second = |slow: u32| (ticks / slow % 2) as usize;
    match f.act {
        _ if f.frozen > 0 => pose::HURT,
        Act::Free if f.y > 0.0 => pose::JUMP,
        Act::Free if f.crouch => pose::CROUCH,
        Act::Free if f.walking => pose::WALK + second(5),
        Act::Free => pose::STAND + second(14),
        Act::Jab => pose::JAB,
        Act::Heavy if f.kind().special == Special::Quake => {
            // The hammer blow: fist up, then down in front.
            if f.t < before {
                pose::HEAVY
            } else {
                pose::JAB
            }
        }
        Act::Heavy if f.t < 3 => pose::BENT,
        Act::Heavy => pose::HEAVY,
        Act::Special if f.t < before => pose::READY,
        Act::Special if f.kind().special == Special::Flurry && f.t < before + during => {
            pose::READY + (f.t / 2 % 2) as usize
        }
        Act::Special if f.t < before + during + 4 => pose::SPECIAL,
        Act::Special if f.y > 0.0 => pose::JUMP,
        Act::Special => pose::BENT,
        Act::Shoot => pose::CAST,
        Act::Shield => pose::GUARD,
        Act::Great if f.t < before => pose::CAST,
        Act::Great if f.kind().element == Element::Shadow => pose::SPECIAL,
        Act::Great => pose::CAST,
        Act::Hurt => pose::HURT,
        Act::Guard => pose::GUARD,
        Act::Fall => pose::FALL,
        Act::Down => pose::DOWN,
        Act::Win => pose::WIN,
    }
}

fn backdrop(c: &mut Canvas, art: &Art, arena: usize) {
    c.px.copy_from_slice(&art.arenas[arena].px);
}

/// A shield around or ahead of its owner.
fn defence(c: &mut Canvas, art: &Art, s: &Shield, f: &Fighter) {
    let pictures = &art.shields[element(s.element)];
    let t = s.t;
    let left = f.face < 0.0;
    // Goes without a jump at the end.
    let fade = ((s.life() - t) * 24).min(256);
    let (frame, x, opacity) = if s.element == Element::Shadow {
        // The cloak closes and is gone; now and then it glimmers.
        match t {
            0..=15 => (t / 4, f.x, 256 - t * 14),
            _ if t % 30 < 3 => (0, f.x, 60),
            _ => return,
        }
    } else if s.element == Element::Earth {
        // Rises once and stands.
        ((t / 2).min((s.life() - t) / 2).min(3), s.x, 256)
    } else if s.wall() {
        let frame = if t < 9 { t / 3 } else { 2 + t / 4 % 2 };
        (frame, s.x, fade)
    } else {
        (t / 3 % 4, f.x, fade.min(t * 50).min(230))
    };
    let p = &pictures[frame as usize];
    let top = if s.wall() || s.element == Element::Shadow {
        GROUND + 3 - p.h as i32 - if s.wall() { 0 } else { f.y as i32 }
    } else {
        GROUND - f.y as i32 - 38 - p.h as i32 / 2
    };
    art::blend(c, p, x as i32 - p.w as i32 / 2, top, left, opacity);
}

/// The pictures of a great move on the stage.
fn great_move(c: &mut Canvas, art: &Art, h: &Hazard) {
    let pictures = &art.great[element(h.element)];
    let t = h.t;
    let x = h.x as i32;
    let left = h.dir < 0.0;
    // Standing on the floor, or centred on a height above it.
    let stand = |c: &mut Canvas, frame: u32, x: i32, left: bool, opacity: u32| {
        let p = &pictures[frame as usize];
        let (l, top) = (x - p.w as i32 / 2, GROUND + 3 - p.h as i32);
        art::blend(c, p, l, top, left, opacity);
    };
    let float = |c: &mut Canvas, frame: u32, x: i32, up: i32, opacity: u32| {
        let p = &pictures[frame as usize];
        let (l, top) = (x - p.w as i32 / 2, GROUND - up - p.h as i32 / 2);
        art::blend(c, p, l, top, left, opacity);
    };
    // Appears and goes without a jump.
    let fade = (t * 40).min((h.life() - t) * 24).min(256);
    match h.element {
        Element::Fire => {
            // Low and faint while there is still time to leave.
            let opacity = if t < great::FIRE_WARN { 90 } else { fade };
            for (i, dx) in [-30, 30, 0].into_iter().enumerate() {
                let frame = (t / 3 + i as u32) % 4;
                stand(c, frame, x + dx, i == 1, opacity);
            }
        }
        Element::Water => {
            for (_, wave) in h.waves() {
                let age = ((wave - h.x) / (h.dir * great::WAVE_SPEED)) as u32;
                let edge = !(20.0..300.0).contains(&wave) && age > 6;
                let frame = match age {
                    _ if edge => 3,
                    0..=2 => 0,
                    n => 1 + n / 4 % 2,
                };
                stand(c, frame, wave as i32, left, 256);
            }
        }
        Element::Wind => stand(c, t / 3 % 4, x, left, fade),
        Element::Earth => {
            let at = t % great::PILLAR_STEP;
            let frame = match at.checked_sub(great::PILLAR_WARN) {
                None => 0,
                Some(0..=1) => 1,
                Some(2..=6) => 2,
                Some(_) => 3,
            };
            stand(c, frame, x, left, 256);
        }
        Element::Lightning => {
            let at = t % great::BOLT_STEP;
            match at.checked_sub(great::BOLT_WARN) {
                None => c.rect(x - 12, GROUND - 1, 24, 2, YELLOW),
                Some(n) => stand(c, [1, 2, 2, 3, 3][n.min(4) as usize], x, left, 256),
            }
        }
        Element::Ice => {
            // Gusts fill the way from the caster to the front of the storm.
            let reach = (t as i32 * 12).min(W as i32);
            let step = pictures[2].w as i32 * 2 / 3;
            for i in 0.. {
                let along = reach - step / 2 - i * step;
                if along < 0 {
                    break;
                }
                let up = 36 + (i % 2) * 22;
                let frame = 1 + (t + i as u32) % 3;
                float(c, frame, x + h.dir as i32 * along, up, fade);
            }
        }
        Element::Poison => {
            let frame = if t < 8 { 0 } else { 1 + t / 6 % 3 };
            float(c, frame, x, 26, fade);
            float(c, 1 + (frame + 1) % 3, x + 6, 58, fade * 3 / 4);
        }
        Element::Shadow => {}
    }
}

/// Kelam's strikes out of the shadow: smoke as it goes, then the claws.
fn shadow(c: &mut Canvas, art: &Art, f: &Fighter, foe: &Fighter) {
    if f.act != Act::Great || f.kind().element != Element::Shadow {
        return;
    }
    let pictures = &art.great[element(Element::Shadow)];
    let (before, during, _) = f.frames();
    let at = match f.t.checked_sub(before) {
        None => None,
        Some(n) if n < during => Some(n % great::SHADOW_STEP),
        Some(_) => return,
    };
    let (frame, x, y) = match at {
        None => (0, f.x, f.y),
        Some(n @ 8..=15) => (1 + (n - 8) / 3, foe.x, foe.y),
        Some(_) => return,
    };
    let p = &pictures[frame.min(3) as usize];
    let (l, top) = (
        x as i32 - p.w as i32 / 2,
        GROUND - y as i32 - 40 - p.h as i32 / 2,
    );
    art::blend(c, p, l, top, f.face < 0.0, 256);
}

/// A bar whose full part stays next to the clock.
fn meter(c: &mut Canvas, (x, y, w, h): (i32, i32, i32, i32), share: f32, colour: u32, left: bool) {
    let full = (w as f32 * share.clamp(0.0, 1.0)).ceil() as i32;
    let at = if left { x + w - full } else { x };
    c.rect(at, y, full, h, colour);
}

fn hud(c: &mut Canvas, g: &Fight) {
    const WIDE: i32 = 130;
    for (i, f) in g.f.iter().enumerate() {
        let left = i == 0;
        let x = if left { 8 } else { W as i32 - 8 - WIDE };
        c.rect(x - 1, 7, WIDE + 2, 10, WHITE);
        c.rect(x, 8, WIDE, 8, 0x401418);
        meter(c, (x, 8, WIDE, 8), f.shown / f.max, RED, left);
        let colour = if f.poison > 0 { 0x7bd13c } else { YELLOW };
        meter(c, (x, 8, WIDE, 8), f.hp / f.max, colour, left);
        // Energy, with a mark at the price of a special move.
        let half = 70;
        let ex = if left { x + WIDE - half } else { x };
        c.rect(ex, 19, half, 4, 0x101828);
        let ready = f.energy >= SPECIAL_COST.max(SHOT_COST);
        let great = f.energy >= great::COST;
        meter(
            c,
            (ex, 19, half, 4),
            f.energy / ENERGY,
            if great {
                0xff7ad9
            } else if ready {
                0x3fd0ff
            } else {
                0x3a6090
            },
            left,
        );
        let mark = (half as f32 * great::COST / ENERGY) as i32;
        c.rect(
            if left { ex + half - mark } else { ex + mark },
            19,
            1,
            4,
            WHITE,
        );
        let name = f.kind().name;
        if left {
            c.text(x, 19, 1, WHITE, name);
        } else {
            c.right(x + WIDE, 19, 1, WHITE, name);
        }
        c.rect(
            if left { x + WIDE - 20 } else { x - 2 },
            25,
            22,
            9,
            0x141826,
        );
        for w in 0..WINS as i32 {
            let px = if left {
                x + WIDE - 8 - w * 10
            } else {
                x + w * 10
            };
            c.star(px, 26, w < i32::from(f.wins));
        }
    }
    let seconds = g.left.div_ceil(TICKS);
    c.centered(
        6,
        2,
        if seconds <= 10 { RED } else { WHITE },
        &format!("{seconds:02}"),
    );
}

pub fn scene(c: &mut Canvas, art: &Art, g: &Fight, lang: Lang) {
    backdrop(c, art, g.arena);
    for f in &g.f {
        // A shadow on the floor would give a hidden fighter away.
        if f.hidden() {
            continue;
        }
        let half = 16 - (f.y / 8.0) as i32;
        for j in 0..3 {
            c.rect(
                f.x as i32 - half + j * 2,
                GROUND - 1 + j,
                half * 2 - j * 4,
                1,
                0x181420,
            );
        }
    }
    // The one who attacks is drawn in front.
    let front = usize::from(matches!(
        g.f[1].act,
        Act::Jab | Act::Heavy | Act::Special | Act::Shoot | Act::Great
    ));
    for i in [1 - front, front] {
        let f = &g.f[i];
        if f.vanished() {
            art::centred(c, &art.effects[art::DUST], f.x as i32, GROUND - 14, false);
            continue;
        }
        if f.hidden() {
            // Only the cloak gives a hidden fighter away, now and then.
            continue;
        }
        let tint = if f.flash > 0 {
            Tint::White
        } else if f.frozen > 0 {
            Tint::Ice
        } else if f.poison > 0 && f.poison % 8 < 4 {
            Tint::Poison
        } else if i == 1 && g.f[0].kind == f.kind {
            Tint::Other
        } else {
            Tint::None
        };
        let picture = &art.fighters[f.kind][pose_of(f, g.ticks)];
        let feet = GROUND - f.y as i32;
        art::stand(c, picture, f.x as i32, feet, f.face < 0.0, tint);
        if f.frozen > 0 {
            art::centred(
                c,
                &art.effects[art::STARS],
                f.x as i32,
                feet - 88,
                g.ticks % 8 < 4,
            );
        }
    }
    for f in &g.f {
        if let Some(s) = f.shield {
            defence(c, art, &s, f);
        }
    }
    for h in &g.hazards {
        great_move(c, art, h);
    }
    for i in 0..2 {
        shadow(c, art, &g.f[i], &g.f[1 - i]);
    }
    for s in &g.shots {
        // Grows once, then flickers between the two large frames.
        let frame = match s.t / 3 {
            0 => 0,
            n => 2 - (n % 2) as usize,
        };
        let p = &art.effects[element(s.element) * 4 + frame];
        art::centred(c, p, s.x as i32, GROUND - s.y as i32, s.vx < 0.0);
    }
    for e in &g.effects {
        if let Spark::React(r) = e.spark {
            let p = &art.reactions[r as usize][(e.t / 4).min(3) as usize];
            let (l, top) = (
                e.x as i32 - p.w as i32 / 2,
                GROUND - e.y as i32 - p.h as i32 / 2,
            );
            art::blend(c, p, l, top, e.left, 256);
            continue;
        }
        let p = match e.spark {
            Spark::Hit => art::HIT,
            Spark::Guard => art::GUARD,
            Spark::Dust => art::DUST,
            Spark::Burst(el) => element(el) * 4 + 3,
            Spark::React(_) => continue,
        };
        art::centred(c, &art.effects[p], e.x as i32, GROUND - e.y as i32, e.left);
    }
    hud(c, g);
    for (i, f) in g.f.iter().enumerate() {
        // The hits taken by one are the combo of the other.
        if f.combo >= 2 {
            let s = format!("{} {}", f.combo, lang.pick("PUKULAN", "HITS"));
            if i == 1 {
                c.text(8, 42, 1, YELLOW, &s);
            } else {
                c.right(W as i32 - 8, 42, 1, YELLOW, &s);
            }
        }
    }
    match g.phase {
        Phase::Intro(n) if n > 14 => {
            c.centered(
                90,
                3,
                YELLOW,
                &format!("{} {}", lang.pick("RONDE", "ROUND"), g.round),
            );
        }
        Phase::Intro(_) => c.centered(88, 4, YELLOW, lang.pick("LAGA!", "FIGHT!")),
        Phase::Outro(winner, n) => {
            let word = match winner {
                None => lang.pick("SERI", "DRAW"),
                Some(_) if g.left == 0 => lang.pick("WAKTU HABIS", "TIME UP"),
                Some(w) if g.f[w].hp >= g.f[w].max => lang.pick("SEMPURNA!", "PERFECT!"),
                Some(_) => "K.O.",
            };
            c.centered(76, 4 - i32::from(word.len() > 9), RED, word);
            if let Some(w) = winner.filter(|_| n < 45) {
                let s = format!("{} {}", g.f[w].kind().name, lang.pick("MENANG", "WINS"));
                c.centered(110, 2, WHITE, &s);
            }
        }
        _ => {}
    }
}

fn column(
    c: &mut Canvas,
    x: i32,
    y: i32,
    selected: usize,
    items: &[(&str, Action)],
) -> Vec<Button> {
    items
        .iter()
        .enumerate()
        .map(|(i, &(label, action))| {
            let b = (x, y + i as i32 * 19, 120, 16, action);
            button(c, b, label, i == selected);
            b
        })
        .collect()
}

pub fn menu(
    c: &mut Canvas,
    art: &Art,
    lang: Lang,
    selected: usize,
    save: &Save,
    ticks: u32,
) -> Vec<Button> {
    backdrop(c, art, 0);
    let breath = (ticks / 14 % 2) as usize;
    art::stand(c, &art.fighters[0][breath], 48, GROUND, false, Tint::None);
    art::stand(c, &art.fighters[1][breath], 272, GROUND, true, Tint::None);
    c.centered(18, 4, YELLOW, "RUZTPI LAGA");
    c.centered(
        52,
        1,
        WHITE,
        lang.pick("PERTARUNGAN DELAPAN ELEMEN", "BATTLE OF EIGHT ELEMENTS"),
    );
    let mut items = Vec::new();
    if save.journey.is_some() {
        items.push((lang.pick("LANJUTKAN", "CONTINUE"), Action::Continue));
    }
    items.extend([
        (lang.pick("PERJALANAN", "JOURNEY"), Action::Story),
        (lang.pick("DUA PEMAIN", "TWO PLAYERS"), Action::Versus),
        (lang.pick("KENDALI", "CONTROLS"), Action::Keys),
        (lang.pick("BAHASA: ID", "LANGUAGE: EN"), Action::Language),
        (
            if save.sound {
                lang.pick("SUARA: YA", "SOUND: ON")
            } else {
                lang.pick("SUARA: TIDAK", "SOUND: OFF")
            },
            Action::Sound,
        ),
        (lang.pick("KELUAR", "QUIT"), Action::Quit),
    ]);
    column(c, 100, 72, selected, &items)
}

pub fn heroes(
    c: &mut Canvas,
    art: &Art,
    lang: Lang,
    selected: usize,
    save: &Save,
    ticks: u32,
) -> Vec<Button> {
    backdrop(c, art, 0);
    c.centered(
        12,
        2,
        YELLOW,
        lang.pick("PILIH TOKOH UTAMA", "CHOOSE YOUR HERO"),
    );
    (0..HEROES)
        .map(|k| {
            let x = 14 + k as i32 * 150;
            let kind = &ROSTER[k];
            let b = (x, 36, 142, 194, Action::Hero(k));
            button(c, b, "", k == selected);
            c.text(x + 8, 44, 2, kind.color, kind.name);
            let who = [("PRIA", "MALE"), ("WANITA", "FEMALE")][k];
            c.right(x + 134, 48, 1, GREY, lang.pick(who.0, who.1));
            let p = if k == selected {
                pose::STAND + (ticks / 14 % 2) as usize
            } else {
                pose::STAND
            };
            art::stand(c, &art.fighters[k][p], x + 68, 168, false, Tint::None);
            c.text(x + 8, 178, 1, WHITE, kind.move_name(lang));
            c.text(x + 8, 190, 1, WHITE, kind.shot_name(lang));
            for (l, &done) in save.done[k].iter().enumerate() {
                c.star(x + 8 + l as i32 * 12, 208, done);
            }
            b
        })
        .collect()
}

fn level_name(level: Level, lang: Lang) -> &'static str {
    match level {
        Level::Easy => lang.pick("MUDAH", "EASY"),
        Level::Medium => lang.pick("SEDANG", "MEDIUM"),
        Level::Hard => lang.pick("SULIT", "HARD"),
    }
}

pub fn levels(c: &mut Canvas, art: &Art, lang: Lang, selected: usize, hero: usize) -> Vec<Button> {
    backdrop(c, art, 0);
    c.centered(
        12,
        2,
        YELLOW,
        lang.pick("PILIH KESULITAN", "CHOOSE DIFFICULTY"),
    );
    art::stand(
        c,
        &art.fighters[hero][pose::STAND],
        48,
        GROUND,
        false,
        Tint::None,
    );
    let items = LEVELS.map(|l| (level_name(l, lang), Action::Level(l)));
    let buttons = column(c, 100, 80, selected, &items);
    let hint = match LEVELS[selected.min(2)] {
        Level::Easy => lang.pick(
            "MUSUH LAMBAT DAN PUKULANNYA RINGAN",
            "SLOW OPPONENTS, LIGHT BLOWS",
        ),
        Level::Medium => lang.pick("MUSUH MENANGKIS DAN MEMBALAS", "OPPONENTS GUARD AND ANSWER"),
        Level::Hard => lang.pick("MUSUH CEPAT, KUAT, DAN WASPADA", "FAST, STRONG AND ALERT"),
    };
    c.centered(148, 1, WHITE, hint);
    buttons
}

/// The page before each fight of the story.
pub fn card(c: &mut Canvas, art: &Art, lang: Lang, selected: usize, j: Journey) -> Vec<Button> {
    backdrop(c, art, j.stage);
    let foe = HEROES + j.stage;
    let title = if j.stage + 1 == STAGES {
        lang.pick("PERTARUNGAN TERAKHIR", "THE LAST FIGHT")
            .to_string()
    } else {
        format!(
            "{} {}/{STAGES}",
            lang.pick("PERTARUNGAN", "FIGHT"),
            j.stage + 1
        )
    };
    c.centered(10, 2, YELLOW, &title);
    c.centered(30, 1, WHITE, roster::arena(j.stage, lang));
    c.rect(8, 42, 304, 30, 0x141826);
    for (i, line) in roster::story(j.stage, lang).into_iter().enumerate() {
        c.centered(47 + i as i32 * 12, 1, WHITE, line);
    }
    art::stand(
        c,
        &art.fighters[j.hero][pose::STAND],
        70,
        186,
        false,
        Tint::None,
    );
    art::stand(
        c,
        &art.fighters[foe][pose::STAND],
        250,
        186,
        true,
        Tint::None,
    );
    c.centered(120, 4, YELLOW, "VS");
    c.rect(8, 190, 304, 15, 0x141826);
    c.text(40, 194, 1, ROSTER[j.hero].color, ROSTER[j.hero].name);
    c.right(282, 194, 1, ROSTER[foe].color, ROSTER[foe].name);
    row_of(
        214,
        &[
            (lang.pick("MULAI", "START"), Action::Go),
            ("MENU", Action::Menu),
        ],
        selected,
        c,
    )
}

/// Both players choose at the same time.
pub fn pick(c: &mut Canvas, art: &Art, lang: Lang, at: [usize; 2], locked: [bool; 2], ticks: u32) {
    backdrop(c, art, 5);
    c.centered(
        8,
        2,
        YELLOW,
        lang.pick("PILIH PETARUNG", "CHOOSE YOUR FIGHTER"),
    );
    const COLOURS: [u32; 2] = [RED, BLUE];
    const PINK: u32 = 0xff7ad9;
    for (k, kind) in ROSTER.iter().enumerate() {
        let (x, y) = (76 + (k as i32 % 4) * 43, 34 + (k as i32 / 4) * 22);
        c.rect(x, y, 40, 19, 0x1c2233);
        c.text(
            x + (40 - font::width(kind.name, 1)) / 2,
            y + 6,
            1,
            kind.color,
            kind.name,
        );
        for p in 0..2 {
            if at[p] == k {
                let half = if at[0] == at[1] { 20 } else { 40 };
                let from = x + if at[0] == at[1] { p as i32 * 20 } else { 0 };
                c.rect(from, y - 2, half, 2, COLOURS[p]);
                c.rect(from, y + 19, half, 2, COLOURS[p]);
            }
        }
    }
    c.rect(0, 196, W as i32, H as i32 - 196, 0x141826);
    for p in 0..2 {
        let kind = &ROSTER[at[p]];
        let x = [64, 256][p];
        let posed = if locked[p] {
            pose::WIN
        } else {
            pose::STAND + (ticks / 14 % 2) as usize
        };
        let tint = if p == 1 && at[0] == at[1] {
            Tint::Other
        } else {
            Tint::None
        };
        art::stand(c, &art.fighters[at[p]][posed], x, 194, p == 1, tint);
        let lines = [
            (
                format!("{} {}", lang.pick("PEMAIN", "PLAYER"), p + 1),
                COLOURS[p],
            ),
            (kind.move_name(lang).to_string(), WHITE),
            (kind.element.command_text(p, lang), PINK),
            if locked[p] {
                (lang.pick("SIAP!", "READY!").to_string(), YELLOW)
            } else {
                let keys = [["F", "K"][p], lang.pick("MEMILIH", "CHOOSES")];
                (keys.join(" "), GREY)
            },
        ];
        for (i, (s, colour)) in lines.iter().enumerate() {
            let y = 199 + i as i32 * 10;
            if p == 0 {
                c.text(8, y, 1, *colour, s);
            } else {
                c.right(W as i32 - 8, y, 1, *colour, s);
            }
        }
    }
}

pub fn keys(c: &mut Canvas, art: &Art, lang: Lang, selected: usize) -> Vec<Button> {
    backdrop(c, art, 0);
    canvas::dim(c);
    c.centered(8, 2, YELLOW, lang.pick("KENDALI", "CONTROLS"));
    let rows = [
        (
            "",
            lang.pick("PEMAIN 1", "PLAYER 1"),
            lang.pick("PEMAIN 2", "PLAYER 2"),
        ),
        (
            lang.pick("GERAK", "MOVE"),
            "A D",
            lang.pick("PANAH", "ARROWS"),
        ),
        (lang.pick("LOMPAT", "JUMP"), "W", lang.pick("ATAS", "UP")),
        (
            lang.pick("JONGKOK", "CROUCH"),
            "S",
            lang.pick("BAWAH", "DOWN"),
        ),
        (lang.pick("PUKULAN CEPAT", "QUICK BLOW"), "F", "K / NUM 1"),
        (lang.pick("PUKULAN KERAS", "HEAVY BLOW"), "G", "L / NUM 2"),
        (lang.pick("JURUS KHAS", "SPECIAL MOVE"), "R", "I / NUM 4"),
        (
            lang.pick("SERANGAN ELEMEN", "ELEMENT SHOT"),
            "T",
            "O / NUM 5",
        ),
    ];
    for (i, (what, one, two)) in rows.iter().enumerate() {
        let y = 34 + i as i32 * 13;
        let colour = if i == 0 { GREY } else { WHITE };
        c.text(20, y, 1, colour, what);
        c.text(136, y, 1, if i == 0 { RED } else { WHITE }, one);
        c.text(222, y, 1, if i == 0 { BLUE } else { WHITE }, two);
    }
    let notes = [
        lang.pick(
            "TANGKIS: TAHAN ARAH MENJAUHI LAWAN.",
            "GUARD: HOLD AWAY FROM THE OPPONENT.",
        ),
        lang.pick(
            "SAPUAN RENDAH DITANGKIS SAMBIL JONGKOK.",
            "GUARD LOW SLIDES WHILE CROUCHING.",
        ),
        lang.pick(
            "JURUS DAN ELEMEN MEMAKAI ENERGI BIRU.",
            "SPECIALS AND SHOTS USE BLUE ENERGY.",
        ),
        lang.pick(
            "SENDIRIAN: KEDUA SET TOMBOL BISA DIPAKAI.",
            "ALONE: BOTH SETS OF KEYS WORK.",
        ),
        lang.pick(
            "ESC JEDA, M SUARA, F11 LAYAR PENUH, F7 ID/EN",
            "ESC PAUSE, M SOUND, F11 FULL SCREEN, F7 ID/EN",
        ),
    ];
    for (i, line) in notes.iter().enumerate() {
        c.text(20, 146 + i as i32 * 12, 1, 0xc8d4ff, line);
    }
    let items = [
        (lang.pick("JURUS BESAR", "GREAT MOVES"), Action::Greats),
        ("MENU", Action::Menu),
    ];
    row_of(214, &items, selected, c)
}

pub fn greats(c: &mut Canvas, art: &Art, lang: Lang, selected: usize) -> Vec<Button> {
    backdrop(c, art, 0);
    canvas::dim(c);
    c.centered(8, 2, YELLOW, lang.pick("JURUS BESAR", "GREAT MOVES"));
    for (i, kind) in ROSTER.iter().enumerate() {
        let y = 34 + i as i32 * 17;
        c.text(10, y, 1, kind.color, kind.name);
        c.text(58, y, 1, WHITE, kind.element.great_name(lang));
        c.text(166, y, 1, YELLOW, &kind.element.command_text(0, lang));
    }
    let notes = [
        lang.pick(
            "KETUK ARAH SATU PER SATU, LALU TOMBOLNYA.",
            "TAP THE DIRECTIONS IN TURN, THEN THE BUTTON.",
        ),
        lang.pick(
            "BUTUH ENERGI MELEWATI GARIS PUTIH.",
            "NEEDS ENERGY PAST THE WHITE MARK.",
        ),
        lang.pick(
            "PERISAI: BAWAH BAWAH R. P2: G=L R=I T=O",
            "SHIELD: DOWN DOWN R. P2: G=L R=I T=O",
        ),
    ];
    for (i, line) in notes.iter().enumerate() {
        c.text(10, 174 + i as i32 * 12, 1, 0xc8d4ff, line);
    }
    let items = [
        (lang.pick("KENDALI", "CONTROLS"), Action::Keys),
        ("MENU", Action::Menu),
    ];
    row_of(214, &items, selected, c)
}

pub fn pause(c: &mut Canvas, lang: Lang, selected: usize) -> Vec<Button> {
    canvas::dim(c);
    c.centered(70, 3, YELLOW, lang.pick("JEDA", "PAUSED"));
    let items = [
        (lang.pick("LANJUT", "RESUME"), Action::Resume),
        ("MENU", Action::Menu),
    ];
    column(c, 100, 110, selected, &items)
}

/// After a match. `won` is for the story: whether the player goes on.
pub fn result(
    c: &mut Canvas,
    lang: Lang,
    selected: usize,
    g: &Fight,
    winner: usize,
    story: bool,
) -> Vec<Button> {
    canvas::dim(c);
    let (title, items) = if !story {
        (
            format!(
                "{} {} {}",
                lang.pick("PEMAIN", "PLAYER"),
                winner + 1,
                lang.pick("MENANG", "WINS")
            ),
            [
                (lang.pick("MAIN LAGI", "REMATCH"), Action::Again),
                (lang.pick("GANTI PETARUNG", "NEW FIGHTERS"), Action::Versus),
                ("MENU", Action::Menu),
            ]
            .to_vec(),
        )
    } else if winner == 0 {
        (
            format!(
                "{} {}",
                g.f[1].kind().name,
                lang.pick("TUMBANG", "DEFEATED")
            ),
            [
                (lang.pick("LANJUT", "GO ON"), Action::Go),
                ("MENU", Action::Menu),
            ]
            .to_vec(),
        )
    } else {
        (
            lang.pick("ANDA KALAH", "YOU LOSE").to_string(),
            [
                (lang.pick("COBA LAGI", "TRY AGAIN"), Action::Again),
                ("MENU", Action::Menu),
            ]
            .to_vec(),
        )
    };
    c.centered(64, 2, YELLOW, &title);
    let score = format!("{} - {}", g.f[0].wins, g.f[1].wins);
    c.centered(86, 2, WHITE, &score);
    column(c, 100, 112, selected, &items)
}

pub fn ending(
    c: &mut Canvas,
    art: &Art,
    lang: Lang,
    selected: usize,
    hero: usize,
    level: Level,
) -> Vec<Button> {
    backdrop(c, art, 0);
    c.centered(12, 3, YELLOW, lang.pick("TAMAT", "THE END"));
    c.rect(8, 42, 304, 54, 0x141826);
    for (i, line) in roster::ending(hero, lang).into_iter().enumerate() {
        c.centered(47 + i as i32 * 12, 1, WHITE, line);
    }
    let s = format!(
        "{}: {}",
        lang.pick("KESULITAN", "DIFFICULTY"),
        level_name(level, lang)
    );
    c.centered(102, 1, GREY, &s);
    let freed = &art.fighters[HEROES..ROSTER.len() - 1];
    for (i, poses) in freed.iter().enumerate() {
        let x = 30 + i as i32 * 65;
        art::stand(c, &poses[pose::STAND], x, 200, x > 160, Tint::None);
    }
    art::stand(
        c,
        &art.fighters[hero][pose::WIN],
        160,
        208,
        false,
        Tint::None,
    );
    row_of(H as i32 - 24, &[("MENU", Action::Menu)], selected, c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything the game writes can be drawn and fits the frame.
    #[test]
    fn words_fit() {
        for lang in [Lang::Id, Lang::En] {
            let mut all: Vec<&str> = (0..STAGES).flat_map(|s| roster::story(s, lang)).collect();
            all.extend((0..HEROES).flat_map(|h| roster::ending(h, lang)));
            all.extend((0..STAGES).map(|s| roster::arena(s, lang)));
            for s in all {
                assert!(font::width(s, 1) <= 300, "{s}");
                assert!(s.bytes().all(font::has), "{s}");
            }
            for k in &ROSTER {
                assert!(font::width(k.element.great_name(lang), 1) <= 104);
                for p in 0..2 {
                    let text = k.element.command_text(p, lang);
                    assert!(font::width(&text, 1) <= 126, "{text}");
                }
                assert!(
                    font::width(k.move_name(lang), 1) <= 126,
                    "{}",
                    k.move_name(lang)
                );
            }
        }
    }
}
