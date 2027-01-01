//! The rules of a match. Runs in fixed ticks, 30 a second.

use crate::great::{self, Hazard};
use crate::roster::{Button, Element, Kind, Special, Step, ROSTER};
use crate::shield::{self, clash, Clash, Shield};
use crate::sound::Sfx;

pub const TICKS: u32 = 30;
pub const LEFT: f32 = 28.0;
pub const RIGHT: f32 = 292.0;
/// Height of a standing and of a crouching fighter.
const TALL: f32 = 74.0;
const LOW: f32 = 50.0;
const HALF: f32 = 13.0;
const GRAVITY: f32 = 1.5;
const JUMP: f32 = 13.5;
pub const ENERGY: f32 = 100.0;
pub const SPECIAL_COST: f32 = 25.0;
pub const SHOT_COST: f32 = 30.0;
const ROUND: u32 = 60 * TICKS;
const INTRO: u32 = 50;
const OUTRO: u32 = 75;
/// A combo ends with a fall after this many hits, so nobody stays locked.
const COMBO: u32 = 6;
pub const WINS: u8 = 2;
/// Ticks within which a command has to be finished, from its first tap.
const COMMAND: u32 = 24;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Free,
    Jab,
    Heavy,
    Special,
    Shoot,
    /// Calling up the great move.
    Great,
    /// Raising the shield.
    Shield,
    Hurt,
    Guard,
    /// In the air after a heavy hit, then lying down.
    Fall,
    Down,
    Win,
}

impl Act {
    fn attacks(self) -> bool {
        matches!(
            self,
            Act::Jab | Act::Heavy | Act::Special | Act::Shoot | Act::Great
        )
    }
}

/// What a player asks for in one tick; the four attacks are presses.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// -1 left, 1 right.
    pub x: f32,
    pub up: bool,
    pub down: bool,
    pub jab: bool,
    pub heavy: bool,
    pub special: bool,
    pub shot: bool,
}

#[derive(Clone, Copy)]
struct Hit {
    damage: f32,
    stun: u32,
    push: f32,
    knock: bool,
    /// Only a crouching guard stops it.
    low: bool,
    poison: bool,
    /// Ticks the one hit stays frozen.
    freeze: u32,
}

const PLAIN: Hit = Hit {
    damage: 0.0,
    stun: 9,
    push: 4.0,
    knock: false,
    low: false,
    poison: false,
    freeze: 0,
};

pub struct Fighter {
    pub kind: usize,
    pub x: f32,
    /// Height above the floor.
    pub y: f32,
    vx: f32,
    vy: f32,
    /// 1 looks right, -1 left.
    pub face: f32,
    pub hp: f32,
    pub max: f32,
    /// Follows `hp` slowly, for the health bar.
    pub shown: f32,
    pub energy: f32,
    pub act: Act,
    /// Ticks in this act; for `Hurt` and `Guard` the ticks left.
    pub t: u32,
    landed: u32,
    pub crouch: bool,
    pub shield: Option<Shield>,
    pub walking: bool,
    pub frozen: u32,
    pub poison: u32,
    pub flash: u32,
    /// Hits taken in a row.
    pub combo: u32,
    pub wins: u8,
    /// Damage dealt is multiplied by this (difficulty).
    pub power: f32,
    /// Asked for during another move; still counts for a few ticks.
    queued: Option<(Act, u32)>,
    away: bool,
    /// The last two direction taps and how many ticks ago they were.
    taps: [(Option<Step>, u32); 2],
    held: (bool, i8),
}

impl Fighter {
    fn new(kind: usize, side: usize) -> Self {
        let max = ROSTER[kind].health;
        let mut f = Self {
            kind,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            face: 1.0,
            hp: max,
            max,
            shown: max,
            energy: 0.0,
            act: Act::Free,
            t: 0,
            landed: 0,
            crouch: false,
            shield: None,
            walking: false,
            frozen: 0,
            poison: 0,
            flash: 0,
            combo: 0,
            wins: 0,
            power: 1.0,
            queued: None,
            away: false,
            taps: [(None, 0); 2],
            held: (false, 0),
        };
        f.reset(side);
        f
    }

    fn reset(&mut self, side: usize) {
        (self.x, self.face) = [(100.0, 1.0), (220.0, -1.0)][side];
        (self.y, self.vx, self.vy) = (0.0, 0.0, 0.0);
        (self.hp, self.shown, self.energy) = (self.max, self.max, 50.0);
        (self.frozen, self.poison, self.flash, self.combo) = (0, 0, 0, 0);
        (self.crouch, self.walking, self.away) = (false, false, false);
        self.queued = None;
        self.shield = None;
        self.taps = [(None, 0); 2];
        self.set(Act::Free);
    }

    fn set(&mut self, act: Act) {
        self.act = act;
        self.t = 0;
        self.landed = 0;
    }

    pub fn kind(&self) -> &'static Kind {
        &ROSTER[self.kind]
    }

    /// Ticks before, during and after the part of a move that hits.
    pub fn frames(&self) -> (u32, u32, u32) {
        match self.act {
            Act::Jab => (2, 2, 3),
            Act::Heavy => (5, 3, 7),
            Act::Shoot => (6, 1, 8),
            Act::Great if self.kind().element == Element::Shadow => {
                (great::CAST, 3 * great::SHADOW_STEP, 8)
            }
            Act::Great => (great::CAST, 1, 12),
            Act::Shield => (5, 1, 5),
            Act::Special => match self.kind().special {
                Special::Uppercut => (3, 7, 12),
                Special::Spin => (4, 9, 6),
                Special::Dash => (5, 7, 9),
                Special::Quake => (9, 3, 10),
                Special::Flurry => (3, 14, 7),
                Special::Slide => (4, 8, 10),
                Special::Pounce => (5, 11, 7),
                Special::Vanish => (11, 5, 13),
            },
            _ => (0, 0, 0),
        }
    }

    /// Gone into the shadow: not drawn and cannot be hit.
    pub fn vanished(&self) -> bool {
        if self.act == Act::Great && self.kind().element == Element::Shadow {
            // Seen only at the moment of each strike.
            let (before, during, _) = self.frames();
            return (before / 2..before + during).contains(&self.t)
                && !(self.t >= before
                    && (8..14).contains(&((self.t - before) % great::SHADOW_STEP)));
        }
        self.act == Act::Special
            && self.kind().special == Special::Vanish
            && (6..11).contains(&self.t)
    }

    fn safe(&self) -> bool {
        let in_shadow = self.act == Act::Great
            && self.kind().element == Element::Shadow
            && self.t >= great::CAST / 2;
        in_shadow || self.vanished() || matches!(self.act, Act::Fall | Act::Down | Act::Win)
    }

    pub fn hidden(&self) -> bool {
        self.shield.is_some_and(|s| s.element == Element::Shadow)
    }

    fn height(&self) -> f32 {
        if self.crouch {
            LOW
        } else {
            TALL
        }
    }

    /// Notes a tap of a direction, seen from where the fighter looks.
    fn note(&mut self, input: Input, other: f32) {
        for tap in &mut self.taps {
            tap.1 = tap.1.saturating_add(1);
        }
        let toward = if other >= self.x { 1.0 } else { -1.0 };
        let side = (input.x * toward) as i8;
        let step = if side != self.held.1 && side != 0 {
            Some(if side > 0 { Step::Forward } else { Step::Back })
        } else if input.down && !self.held.0 {
            Some(Step::Down)
        } else {
            None
        };
        self.held = (input.down, side);
        if let Some(step) = step {
            self.taps = [self.taps[1], (Some(step), 0)];
        }
    }

    /// Down, down and the special button raise the shield.
    fn guards_up(&self, input: Input) -> bool {
        input.special && self.tapped([Step::Down, Step::Down])
    }

    fn tapped(&self, steps: [Step; 2]) -> bool {
        self.taps[0].0 == Some(steps[0])
            && self.taps[1].0 == Some(steps[1])
            && self.taps[0].1 <= COMMAND
    }

    /// Whether this press ends the command of the great move.
    fn commands(&self, input: Input) -> bool {
        let (steps, button) = self.kind().element.command();
        let pressed = match button {
            Button::Heavy => input.heavy,
            Button::Special => input.special,
            Button::Shot => input.shot,
        };
        pressed && self.tapped(steps)
    }

    /// Moves on its own for one tick. `free` is false while an earlier great
    /// move of this fighter is still on the stage.
    fn advance(&mut self, input: Input, other: f32, free: bool) {
        self.energy = (self.energy + 0.33).min(ENERGY);
        self.shown = (self.shown - 0.8).max(self.hp);
        self.flash = self.flash.saturating_sub(1);
        self.note(input, other);
        if self.poison > 0 {
            self.poison -= 1;
            // Poison weakens but never ends a round.
            self.hp = (self.hp - 0.08).max(self.hp.min(1.0));
        }
        if self.frozen > 0 {
            self.frozen -= 1;
            self.fly();
            return;
        }
        let wanted = [
            (input.shot, Act::Shoot),
            (input.special, Act::Special),
            (input.heavy, Act::Heavy),
            (input.jab, Act::Jab),
        ];
        let great = free && self.energy >= great::COST && self.commands(input);
        let cover = self.shield.is_none() && self.energy >= shield::COST && self.guards_up(input);
        if great || cover {
            self.taps = [(None, 0); 2];
        }
        self.queued = match wanted.iter().find(|w| w.0) {
            _ if great => Some((Act::Great, 8)),
            _ if cover => Some((Act::Shield, 8)),
            Some(w) => Some((w.1, 5)),
            None => self
                .queued
                .and_then(|(act, left)| (left > 0).then(|| (act, left - 1))),
        };
        self.away = input.x * (other - self.x) < 0.0;
        self.walking = false;
        let ground = self.y <= 0.0 && self.vy <= 0.0;
        match self.act {
            Act::Free => self.free(input, other, ground),
            Act::Hurt | Act::Guard => {
                self.vx *= 0.8;
                self.t = self.t.saturating_sub(1);
                if self.t == 0 {
                    self.set(Act::Free);
                    self.combo = 0;
                }
            }
            Act::Fall => {
                self.t += 1;
                if ground && self.t > 1 {
                    self.set(Act::Down);
                    self.vx = 0.0;
                }
            }
            Act::Down => {
                self.t += 1;
                if self.t > 16 && self.hp > 0.0 {
                    self.set(Act::Free);
                    self.combo = 0;
                }
            }
            Act::Win => self.vx = 0.0,
            _ => self.attack(ground),
        }
        self.fly();
    }

    fn free(&mut self, input: Input, other: f32, ground: bool) {
        if ground {
            self.face = if other >= self.x { 1.0 } else { -1.0 };
            self.crouch = input.down;
            self.vx = 0.0;
            if input.up {
                self.crouch = false;
                self.vy = JUMP;
                self.vx = input.x * self.kind().speed * 1.15;
            } else if !input.down && input.x != 0.0 {
                let pace = if self.away { 0.75 } else { 1.0 };
                self.vx = input.x * self.kind().speed * pace;
                self.walking = true;
            }
        }
        if let Some((act, _)) = self.queued {
            let cost = match act {
                Act::Special => SPECIAL_COST,
                Act::Shoot => SHOT_COST,
                Act::Great => great::COST,
                Act::Shield => shield::COST,
                _ => 0.0,
            };
            // In the air there are only punches and kicks.
            if (ground || cost == 0.0) && self.energy >= cost {
                self.energy -= cost;
                self.queued = None;
                self.crouch = false;
                if ground {
                    self.vx = 0.0;
                    // A jump started in this same tick is called off.
                    self.vy = 0.0;
                }
                self.set(act);
            }
        }
    }

    fn attack(&mut self, ground: bool) {
        self.t += 1;
        let (before, during, after) = self.frames();
        if self.act == Act::Special {
            let active = (before..before + during).contains(&self.t);
            match self.kind().special {
                Special::Uppercut if self.t == before => {
                    (self.vy, self.vx) = (12.0, self.face * 2.5)
                }
                Special::Spin => self.vx = if active { self.face * 3.5 } else { 0.0 },
                Special::Dash => self.vx = if active { self.face * 12.0 } else { 0.0 },
                Special::Slide => self.vx = if active { self.face * 8.5 } else { 0.0 },
                Special::Flurry => self.vx = if active { self.face * 1.5 } else { 0.0 },
                Special::Pounce if self.t == before => (self.vy, self.vx) = (8.0, self.face * 8.5),
                Special::Pounce if ground && self.t > before => self.vx = 0.0,
                _ => {}
            }
        }
        // A punch in the air ends on landing.
        let landed = ground && self.vx != 0.0 && matches!(self.act, Act::Jab | Act::Heavy);
        if landed || self.t >= before + during + after {
            self.vx = 0.0;
            self.set(Act::Free);
        }
    }

    fn fly(&mut self) {
        self.x = (self.x + self.vx).clamp(LEFT, RIGHT);
        if self.y > 0.0 || self.vy > 0.0 {
            self.y += self.vy;
            self.vy -= GRAVITY;
            if self.y <= 0.0 {
                (self.y, self.vy) = (0.0, 0.0);
            }
        }
    }

    /// The blow that lands on `other` in this tick, if any.
    fn strikes(&self, other: &Fighter) -> Option<Hit> {
        let shadow = self.act == Act::Great && self.kind().element == Element::Shadow;
        let thrown = matches!(self.act, Act::Shoot | Act::Great) && !shadow;
        if !self.act.attacks() || thrown || self.frozen > 0 || other.safe() {
            return None;
        }
        let (before, during, _) = self.frames();
        if !(before..before + during).contains(&self.t) {
            return None;
        }
        if shadow {
            // Three strikes, each in the middle of its step.
            let at = self.t - before;
            let due = (8..14).contains(&(at % great::SHADOW_STEP))
                && self.landed <= at / great::SHADOW_STEP;
            let ahead = (other.x - self.x) * self.face;
            return (due && (-10.0..=52.0).contains(&ahead)).then_some(Hit {
                damage: 3.0 * self.power,
                stun: 16,
                push: 1.0,
                knock: at / great::SHADOW_STEP == 2,
                ..PLAIN
            });
        }
        let kind = self.kind();
        let special = (self.act == Act::Special).then_some(kind.special);
        // Which ticks count for moves that hit more than once.
        let most = match special {
            Some(Special::Flurry) => 4,
            Some(Special::Spin) => 2,
            _ => 1,
        };
        if self.landed >= most || (most > 1 && (self.t - before) < self.landed * 4) {
            return None;
        }
        let air = self.y > 0.0;
        // Reach, lowest and highest point, damage and what it does.
        let (reach, bottom, top, hit) = match special {
            None if self.act == Act::Jab => (
                36.0,
                if air { 10.0 } else { 53.0 },
                62.0,
                Hit {
                    damage: 5.0,
                    stun: 7,
                    ..PLAIN
                },
            ),
            None => (
                kind.reach,
                if air { 0.0 } else { 34.0 },
                58.0,
                Hit {
                    damage: 10.0,
                    stun: 12,
                    push: 7.0,
                    ..PLAIN
                },
            ),
            Some(Special::Uppercut) => (
                32.0,
                20.0,
                88.0,
                Hit {
                    damage: 14.0,
                    push: 4.0,
                    knock: true,
                    ..PLAIN
                },
            ),
            Some(Special::Spin) => (
                44.0,
                30.0,
                62.0,
                Hit {
                    damage: 8.0,
                    stun: 11,
                    push: 3.0,
                    knock: self.landed == 1,
                    ..PLAIN
                },
            ),
            Some(Special::Dash) => (
                26.0,
                10.0,
                62.0,
                Hit {
                    damage: 12.0,
                    push: 8.0,
                    knock: true,
                    ..PLAIN
                },
            ),
            Some(Special::Quake) => (
                90.0,
                0.0,
                12.0,
                Hit {
                    damage: 13.0,
                    push: 3.0,
                    knock: true,
                    ..PLAIN
                },
            ),
            Some(Special::Flurry) => (
                40.0,
                30.0,
                62.0,
                Hit {
                    damage: 5.0,
                    stun: 9,
                    push: 1.5,
                    knock: self.landed == 3,
                    ..PLAIN
                },
            ),
            Some(Special::Slide) => (
                36.0,
                0.0,
                20.0,
                Hit {
                    damage: 12.0,
                    push: 4.0,
                    knock: true,
                    low: true,
                    ..PLAIN
                },
            ),
            Some(Special::Pounce) => (
                34.0,
                0.0,
                60.0,
                Hit {
                    damage: 9.0,
                    stun: 13,
                    push: 5.0,
                    poison: true,
                    ..PLAIN
                },
            ),
            Some(Special::Vanish) => (
                34.0,
                14.0,
                70.0,
                Hit {
                    damage: 11.0,
                    push: 5.0,
                    knock: true,
                    ..PLAIN
                },
            ),
        };
        let ahead = (other.x - self.x) * self.face;
        let both_sides = matches!(special, Some(Special::Spin | Special::Quake));
        let near = if both_sides { ahead.abs() } else { ahead };
        let least = if both_sides { 0.0 } else { -10.0 };
        let level = self.y + bottom < other.y + other.height() && self.y + top > other.y;
        (near >= least && near <= reach + HALF && level).then_some(Hit {
            damage: hit.damage * kind.strength * self.power,
            ..hit
        })
    }

    /// Takes a hit that comes from direction `from` (1: from the left).
    /// Returns true when it was guarded.
    fn take(&mut self, hit: Hit, from: f32) -> bool {
        let ready = matches!(self.act, Act::Free | Act::Guard) && self.frozen == 0;
        let guards = ready && self.away && self.y <= 0.0 && (!hit.low || self.crouch);
        self.vx = from * hit.push;
        if guards {
            self.hp = (self.hp - hit.damage * 0.2).max(0.0);
            self.set(Act::Guard);
            self.t = hit.stun / 2 + 2;
        } else {
            self.hp = (self.hp - hit.damage).max(0.0);
            self.combo += 1;
            self.flash = 2;
            if self.hidden() {
                self.shield = None;
            }
            self.crouch = false;
            self.frozen = hit.freeze;
            if hit.poison {
                self.poison = 90;
            }
            let falls = hit.knock || self.y > 0.0 || self.combo >= COMBO;
            if falls && hit.freeze == 0 {
                self.set(Act::Fall);
                self.vy = 8.0;
            } else {
                self.set(Act::Hurt);
                self.t = hit.stun;
            }
            self.energy = (self.energy + 3.0).min(ENERGY);
        }
        if self.hp <= 0.0 {
            self.frozen = 0;
            self.set(Act::Fall);
            (self.vy, self.vx) = (9.0, from * 5.0);
        }
        guards
    }
}

pub struct Shot {
    pub owner: usize,
    pub element: Element,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    vy: f32,
    pub t: u32,
    spent: bool,
}

impl Shot {
    fn of(f: &Fighter, owner: usize) -> Self {
        let (speed, y, vy) = match f.kind().element {
            Element::Fire => (7.0, 46.0, 0.0),
            Element::Water => (5.0, 15.0, 0.0),
            Element::Wind => (8.5, 46.0, 0.0),
            Element::Earth => (6.0, 58.0, 9.0),
            Element::Lightning => (12.0, 46.0, 0.0),
            Element::Ice => (6.0, 44.0, 0.0),
            Element::Poison => (6.0, 48.0, 8.0),
            Element::Shadow => (3.2, 50.0, 0.0),
        };
        Self {
            owner,
            element: f.kind().element,
            x: f.x + f.face * 30.0,
            y,
            vx: f.face * speed,
            vy,
            t: 0,
            spent: false,
        }
    }

    fn hit(&self) -> Hit {
        match self.element {
            Element::Fire => Hit {
                damage: 11.0,
                stun: 11,
                push: 6.0,
                ..PLAIN
            },
            Element::Water => Hit {
                damage: 9.0,
                stun: 10,
                push: 12.0,
                ..PLAIN
            },
            Element::Wind => Hit {
                damage: 8.0,
                stun: 9,
                push: 5.0,
                ..PLAIN
            },
            Element::Earth => Hit {
                damage: 12.0,
                push: 4.0,
                knock: true,
                ..PLAIN
            },
            Element::Lightning => Hit {
                damage: 8.0,
                stun: 17,
                push: 2.0,
                ..PLAIN
            },
            Element::Ice => Hit {
                damage: 6.0,
                stun: 6,
                push: 0.0,
                freeze: 28,
                ..PLAIN
            },
            Element::Poison => Hit {
                damage: 5.0,
                stun: 9,
                poison: true,
                ..PLAIN
            },
            Element::Shadow => Hit {
                damage: 11.0,
                stun: 12,
                push: 5.0,
                ..PLAIN
            },
        }
    }

    fn advance(&mut self, target: &Fighter) {
        self.t += 1;
        self.x += self.vx;
        self.y += self.vy;
        match self.element {
            Element::Earth | Element::Poison => self.vy -= 1.1,
            // The blade turns back like a boomerang.
            Element::Wind if self.t > 14 => {
                let back = -self.vx.signum();
                if self.t < 32 {
                    self.vx += back * 1.0;
                }
            }
            Element::Shadow if self.t < 70 => {
                let pull = (target.y + 40.0 - self.y).clamp(-1.6, 1.6);
                self.y += pull;
                let toward = (target.x - self.x).signum() * 0.35;
                self.vx = (self.vx + toward).clamp(-4.2, 4.2);
            }
            _ => {}
        }
        if !(-10.0..330.0).contains(&self.x) || self.y < 6.0 || self.t > 110 {
            self.spent = true;
        }
    }

    fn touches(&self, f: &Fighter) -> bool {
        !f.safe()
            && (self.x - f.x).abs() < HALF + 8.0
            && self.y + 7.0 > f.y
            && self.y - 7.0 < f.y + f.height()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spark {
    Hit,
    Guard,
    Dust,
    Burst(Element),
    React(Reaction),
}

/// What elements leave behind when they run into each other.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reaction {
    Steam,
    Blast,
    Shock,
    Shatter,
}

impl Spark {
    /// Ticks it stays.
    fn life(self) -> u32 {
        match self {
            Spark::React(_) => 16,
            _ => 8,
        }
    }
}

pub struct Effect {
    pub spark: Spark,
    pub x: f32,
    pub y: f32,
    /// Came from the right, so it is drawn mirrored.
    pub left: bool,
    pub t: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Counts down to the start of the round.
    Intro(u32),
    Fight,
    /// Winner of the round, or a draw; ticks left.
    Outro(Option<usize>, u32),
    /// Winner of the match.
    Over(usize),
}

pub struct Fight {
    pub f: [Fighter; 2],
    pub shots: Vec<Shot>,
    pub hazards: Vec<Hazard>,
    pub effects: Vec<Effect>,
    /// What is to be heard of the last tick.
    pub sounds: Vec<Sfx>,
    pub phase: Phase,
    pub round: u32,
    pub left: u32,
    pub ticks: u32,
    pub arena: usize,
}

impl Fight {
    pub fn new(kinds: [usize; 2], arena: usize) -> Self {
        Self {
            f: [Fighter::new(kinds[0], 0), Fighter::new(kinds[1], 1)],
            shots: Vec::new(),
            hazards: Vec::new(),
            effects: Vec::new(),
            sounds: Vec::new(),
            phase: Phase::Intro(INTRO),
            round: 1,
            left: ROUND,
            ticks: 0,
            arena,
        }
    }

    /// Makes one fighter tougher or weaker for the whole match.
    pub fn handicap(&mut self, side: usize, health: f32, power: f32) {
        let f = &mut self.f[side];
        f.max *= health;
        (f.hp, f.shown, f.power) = (f.max, f.max, power);
    }

    fn effect(&mut self, spark: Spark, x: f32, y: f32, left: bool) {
        self.effects.push(Effect {
            spark,
            x,
            y,
            left,
            t: 0,
        });
    }

    pub fn step(&mut self, inputs: [Input; 2]) {
        self.ticks += 1;
        self.sounds.clear();
        for e in &mut self.effects {
            e.t += 1;
        }
        self.effects.retain(|e| e.t < e.spark.life());
        match self.phase {
            Phase::Intro(0) => {
                self.phase = Phase::Fight;
                self.sounds.push(Sfx::Gong);
            }
            Phase::Intro(n) => self.phase = Phase::Intro(n - 1),
            Phase::Fight => {
                self.left -= 1;
                self.act(inputs);
                let out = [self.f[0].hp <= 0.0, self.f[1].hp <= 0.0];
                if out[0] || out[1] || self.left == 0 {
                    self.end_round();
                }
            }
            Phase::Outro(winner, 0) => self.next_round(winner),
            Phase::Outro(winner, n) => {
                self.phase = Phase::Outro(winner, n - 1);
                self.act([Input::default(); 2]);
                if let (Some(w), true) = (winner, n < OUTRO - 25) {
                    if self.f[w].act == Act::Free && self.f[w].y <= 0.0 {
                        self.f[w].crouch = false;
                        self.f[w].set(Act::Win);
                    }
                }
            }
            Phase::Over(_) => {}
        }
    }

    fn end_round(&mut self) {
        // The share of health left decides when time runs out.
        let share = |i: usize| self.f[i].hp / self.f[i].max;
        let (a, b) = (share(0), share(1));
        let winner = if (a - b).abs() < 0.001 {
            None
        } else {
            Some(usize::from(b > a))
        };
        if let Some(w) = winner {
            self.f[w].wins += 1;
        }
        // The last blow, or the gong when time ran out.
        let out = a <= 0.0 || b <= 0.0;
        self.sounds.push(if out { Sfx::Ko } else { Sfx::Gong });
        self.shots.clear();
        self.hazards.clear();
        self.phase = Phase::Outro(winner, OUTRO);
    }

    fn next_round(&mut self, winner: Option<usize>) {
        if let Some(w) = winner.filter(|&w| self.f[w].wins >= WINS) {
            self.phase = Phase::Over(w);
            return;
        }
        self.f[0].reset(0);
        self.f[1].reset(1);
        self.shots.clear();
        self.hazards.clear();
        self.round += 1;
        self.left = ROUND;
        self.phase = Phase::Intro(INTRO);
    }

    fn act(&mut self, inputs: [Input; 2]) {
        let at = [self.f[0].x, self.f[1].x];
        for i in 0..2 {
            let was_up = self.f[i].y > 0.0;
            let was = self.f[i].act;
            let free = self.hazards.iter().all(|h| h.owner != i);
            self.f[i].advance(inputs[i], at[1 - i], free);
            if was_up && self.f[i].y <= 0.0 {
                self.effect(Spark::Dust, self.f[i].x, 6.0, false);
            }
            if was == Act::Fall && self.f[i].act == Act::Down {
                self.sounds.push(Sfx::Fall);
            }
            self.moves(i);
        }
        self.shields(at);
        self.separate();

        // Both blows are found first, so that two at once both land.
        let blows = [self.f[0].strikes(&self.f[1]), self.f[1].strikes(&self.f[0])];
        for (i, blow) in blows.into_iter().enumerate() {
            if let Some(mut hit) = blow {
                let shadows = self.f[i].act == Act::Great;
                if shadows && self.meet(1 - i, Element::Shadow, true) {
                    self.f[i].landed += 1;
                    continue;
                }
                if !shadows && self.shielded(i, &mut hit) {
                    self.f[i].landed += 1;
                    continue;
                }
                let from = if self.f[1 - i].x >= self.f[i].x {
                    1.0
                } else {
                    -1.0
                };
                let (x, y) = (
                    self.f[1 - i].x - from * 8.0,
                    self.f[1 - i].y + if hit.low { 12.0 } else { 48.0 },
                );
                self.f[i].landed += 1;
                self.f[i].energy = (self.f[i].energy + 6.0).min(ENERGY);
                let guarded = self.f[1 - i].take(hit, from);
                self.sounds.push(if guarded {
                    Sfx::Guard
                } else if hit.damage < 7.0 {
                    Sfx::Jab
                } else {
                    Sfx::Heavy
                });
                self.effect(
                    if guarded { Spark::Guard } else { Spark::Hit },
                    x,
                    y,
                    from < 0.0,
                );
            }
        }
        self.fly_shots();
        self.run_hazards();
    }

    /// What a move does besides hitting.
    fn moves(&mut self, i: usize) {
        let f = &self.f[i];
        // The start of a blow is heard whether it lands or not.
        if f.frozen == 0 && f.t == 1 {
            match (f.act, f.kind().special) {
                (Act::Special, Special::Vanish) => self.sounds.push(Sfx::Shadow),
                (Act::Jab | Act::Heavy | Act::Special, _) => self.sounds.push(Sfx::Swing),
                (Act::Great, _) => self.sounds.push(Sfx::Gong),
                (Act::Shield, _) => self.sounds.push(Sfx::of(f.kind().element)),
                _ => {}
            }
        }
        if f.frozen > 0 {
            return;
        }
        if f.act == Act::Great && f.kind().element == Element::Shadow {
            return self.shadow_step(i);
        }
        if f.t != f.frames().0 {
            return;
        }
        match f.act {
            Act::Shield => {
                let element = f.kind().element;
                let x = (f.x + f.face * shield::AHEAD).clamp(LEFT, RIGHT);
                self.f[i].shield = Some(Shield { element, x, t: 0 });
            }
            Act::Shoot => {
                self.sounds.push(Sfx::launch(f.kind().element));
                self.shots.push(Shot::of(f, i));
            }
            Act::Great => {
                let element = f.kind().element;
                let other = self.f[1 - i].x;
                let x = match element {
                    Element::Wind | Element::Water => f.x + f.face * 24.0,
                    Element::Ice => f.x,
                    _ => other,
                };
                let dir = f.face;
                if !matches!(element, Element::Earth | Element::Lightning) {
                    self.sounds.push(Sfx::great(element));
                }
                self.hazards.push(Hazard::new(i, element, x, dir));
            }
            Act::Special if f.kind().special == Special::Quake => {
                self.sounds.push(Sfx::Earth);
                for d in [-70.0, -35.0, 35.0, 70.0] {
                    self.effect(Spark::Dust, self.f[i].x + d, 8.0, d < 0.0);
                }
            }
            Act::Special if f.kind().special == Special::Vanish => {
                let other = self.f[1 - i].x;
                let side = if other >= f.x { 1.0 } else { -1.0 };
                // No room behind someone at the wall: come out in front.
                let mut x = other + side * 30.0;
                if !(LEFT..=RIGHT).contains(&x) {
                    x = other - side * 30.0;
                }
                let f = &mut self.f[i];
                f.x = x;
                f.face = if other >= x { 1.0 } else { -1.0 };
            }
            _ => {}
        }
    }

    /// Ages the shields and lets the walls act on the one they face.
    fn shields(&mut self, before: [f32; 2]) {
        for f in &mut self.f {
            if f.hidden() && f.act.attacks() && f.act != Act::Shield {
                f.shield = None;
            }
            if let Some(s) = &mut f.shield {
                s.t += 1;
                if s.t >= s.life() {
                    f.shield = None;
                }
            }
        }
        for i in 0..2 {
            let Some(wall) = self.f[i].shield.filter(Shield::wall) else {
                continue;
            };
            let ticks = self.ticks;
            let foe = &mut self.f[1 - i];
            if foe.y >= shield::HIGH || foe.safe() {
                continue;
            }
            let near = (foe.x - wall.x).abs() < HALF + 6.0;
            match wall.element {
                // Stone cannot be walked through.
                Element::Earth => {
                    let was = before[1 - i] - wall.x;
                    let side = if was == 0.0 { 1.0 } else { was.signum() };
                    if (foe.x - wall.x) * side < HALF && was.abs() >= HALF - 0.1 {
                        foe.x = (wall.x + side * HALF).clamp(LEFT, RIGHT);
                    }
                }
                Element::Fire if near && ticks.is_multiple_of(12) => {
                    let from = if foe.x >= wall.x { 1.0 } else { -1.0 };
                    foe.away = false;
                    foe.take(
                        Hit {
                            damage: 4.0,
                            stun: 5,
                            push: 7.0,
                            ..PLAIN
                        },
                        from,
                    );
                    self.sounds.push(Sfx::Fire);
                }
                Element::Poison if near => foe.poison = foe.poison.max(45),
                _ => {}
            }
        }
    }

    /// A punch or kick of `i` meets the opponent's defence. True when a wall
    /// stops it; a round shield softens it and answers.
    fn shielded(&mut self, i: usize, hit: &mut Hit) -> bool {
        let (own, other) = (self.f[i].x, self.f[1 - i].x);
        let Some(s) = self.f[1 - i].shield else {
            return false;
        };
        if s.element == Element::Earth {
            let between = (own - s.x) * (other - s.x) < 0.0;
            if between && self.f[i].y < shield::HIGH {
                self.sounds.push(Sfx::Guard);
                self.effect(Spark::Guard, s.x, 40.0, own > s.x);
                return true;
            }
        }
        if !s.round() {
            return false;
        }
        hit.damage *= 0.3;
        hit.knock = false;
        let back = if own >= other { 1.0 } else { -1.0 };
        let f = &mut self.f[i];
        match s.element {
            Element::Water => f.x = (f.x + back * 24.0).clamp(LEFT, RIGHT),
            Element::Wind => f.x = (f.x + back * 44.0).clamp(LEFT, RIGHT),
            Element::Lightning => {
                f.away = false;
                f.take(
                    Hit {
                        damage: 6.0,
                        stun: 14,
                        ..PLAIN
                    },
                    back,
                );
                self.sounds.push(Sfx::Shock);
                let (x, y) = (f.x, f.y + 44.0);
                self.effect(Spark::React(Reaction::Shock), x, y, false);
            }
            Element::Ice => f.frozen = 24,
            _ => {}
        }
        false
    }

    /// An element reaches the shield of `target`. True when it goes no further.
    fn meet(&mut self, target: usize, attack: Element, great: bool) -> bool {
        let Some(s) = self.f[target].shield else {
            return false;
        };
        let outcome = clash(attack, s.element, great);
        let x = if s.wall() { s.x } else { self.f[target].x };
        let left = self.f[target].face > 0.0;
        match outcome {
            Clash::Through => return false,
            Clash::Block => {
                // Water on fire and stone under a bolt are heard their own way.
                self.sounds.push(match (attack, s.element) {
                    (Element::Fire, Element::Water) => Sfx::Steam,
                    _ => Sfx::Guard,
                });
                let spark = match (attack, s.element) {
                    (Element::Fire, Element::Water) => Spark::React(Reaction::Steam),
                    _ => Spark::Guard,
                };
                self.effect(spark, x, 40.0, left);
                return true;
            }
            _ => self.f[target].shield = None,
        }
        let sound = match (outcome, attack, s.element) {
            (Clash::Backfire, Element::Fire, _) => Sfx::Blast,
            (Clash::Backfire, Element::Water | Element::Lightning, _) => Sfx::Shock,
            (_, Element::Water, Element::Fire) => Sfx::Steam,
            _ => Sfx::Shatter,
        };
        self.sounds.push(sound);
        let reaction = match sound {
            Sfx::Steam => Reaction::Steam,
            Sfx::Blast => Reaction::Blast,
            Sfx::Shock => Reaction::Shock,
            _ => Reaction::Shatter,
        };
        self.effect(Spark::React(reaction), x, 44.0, left);
        if outcome == Clash::Backfire {
            let f = &mut self.f[target];
            f.away = false;
            let from = -f.face;
            f.take(
                Hit {
                    damage: if great { 14.0 } else { 9.0 },
                    stun: 16,
                    knock: great,
                    freeze: if attack == Element::Ice { 45 } else { 0 },
                    ..PLAIN
                },
                from,
            );
        }
        outcome != Clash::Pierce
    }

    /// Comes out of the shadow beside the opponent, one side after the other.
    fn shadow_step(&mut self, i: usize) {
        let (before, during, _) = self.f[i].frames();
        let t = self.f[i].t;
        // The claws are heard a moment after the shadow comes out.
        if (before..before + during).contains(&t) && (t - before) % great::SHADOW_STEP == 8 {
            self.sounds.push(Sfx::GreatShadow);
        }
        if !(before..before + during).contains(&t)
            || !(t - before).is_multiple_of(great::SHADOW_STEP)
        {
            return;
        }
        let n = (t - before) / great::SHADOW_STEP;
        let other = self.f[1 - i].x;
        let side = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
        let mut x = other + side * 30.0;
        if !(LEFT..=RIGHT).contains(&x) {
            x = other - side * 30.0;
        }
        let f = &mut self.f[i];
        f.x = x;
        f.face = if other >= x { 1.0 } else { -1.0 };
        self.sounds.push(Sfx::Shadow);
    }

    /// A blow from something on the stage.
    fn hazard_hit(&mut self, owner: usize, from: f32, mut hit: Hit) {
        let target = 1 - owner;
        hit.damage *= self.f[owner].power;
        let y = self.f[target].y + 40.0;
        let x = self.f[target].x;
        let guarded = self.f[target].take(hit, from);
        self.sounds
            .push(if guarded { Sfx::Guard } else { Sfx::Heavy });
        let spark = if guarded { Spark::Guard } else { Spark::Hit };
        self.effect(spark, x, y, from < 0.0);
    }

    fn run_hazards(&mut self) {
        let mut hazards = std::mem::take(&mut self.hazards);
        for h in &mut hazards {
            h.t += 1;
            let strikes = match h.element {
                Element::Lightning => h.t % great::BOLT_STEP == great::BOLT_WARN,
                Element::Earth => h.t % great::PILLAR_STEP == great::PILLAR_WARN,
                _ => false,
            };
            if strikes {
                self.sounds.push(Sfx::great(h.element));
            }
            let foe = &self.f[1 - h.owner];
            let (x, y, safe) = (foe.x, foe.y, foe.safe());
            let gap = x - h.x;
            let from = if gap * h.dir >= 0.0 { h.dir } else { -h.dir };
            let mut blow = None;
            match h.element {
                // Flames on the floor: walk or jump out.
                Element::Fire => {
                    if h.t >= great::FIRE_WARN
                        && (h.t - great::FIRE_WARN).is_multiple_of(12)
                        && gap.abs() < 40.0 + HALF
                        && y < 24.0
                    {
                        blow = Some(Hit {
                            damage: 6.0,
                            stun: 4,
                            push: 0.0,
                            low: false,
                            ..PLAIN
                        });
                    }
                }
                // Travels to the opponent and strikes again and again.
                Element::Wind => {
                    h.x += h.dir * if gap.abs() < 6.0 { 0.0 } else { 3.5 };
                    if h.t % 6 == 0 && gap.abs() < 20.0 + HALF && y < 80.0 && h.hits < 5 {
                        blow = Some(Hit {
                            damage: 4.0,
                            stun: 9,
                            push: 1.0,
                            knock: h.hits == 4,
                            ..PLAIN
                        });
                    }
                    if h.hits >= 5 || !(-30.0..350.0).contains(&h.x) {
                        h.t = h.life();
                    }
                }
                // Each bolt picks its spot a moment before it falls.
                Element::Lightning => {
                    let at = h.t % great::BOLT_STEP;
                    if at == 1 {
                        // A stone wall nearby draws the bolt to itself.
                        h.x = match self.f[1 - h.owner].shield {
                            Some(s) if s.element == Element::Earth && (s.x - x).abs() < 70.0 => s.x,
                            _ => x,
                        };
                    }
                    if strikes {
                        let wall = self.f[1 - h.owner].shield;
                        if wall.is_some_and(|s| s.element == Element::Earth && s.x == h.x) {
                            self.meet(1 - h.owner, Element::Lightning, true);
                        }
                    }
                    if at == great::BOLT_WARN && (x - h.x).abs() < 12.0 + HALF {
                        blow = Some(Hit {
                            damage: 5.0,
                            stun: 8,
                            push: 0.0,
                            knock: h.t > 4 * great::BOLT_STEP,
                            ..PLAIN
                        });
                    }
                }
                Element::Earth => {
                    let at = h.t % great::PILLAR_STEP;
                    if at == 1 {
                        h.x = x;
                    }
                    if at == great::PILLAR_WARN && (x - h.x).abs() < 14.0 + HALF && y < 50.0 {
                        blow = Some(Hit {
                            damage: 11.0,
                            stun: 12,
                            push: 0.0,
                            knock: h.t > 2 * great::PILLAR_STEP,
                            ..PLAIN
                        });
                    }
                }
                // Three waves; each strikes once, a high jump clears them.
                Element::Water => {
                    let waves: Vec<_> = h.waves().collect();
                    for (i, wave) in waves {
                        if h.hits & (1 << i) == 0
                            && (x - wave).abs() < 10.0 + HALF
                            && y < 40.0
                            && !safe
                        {
                            h.hits |= 1 << i;
                            blow = Some(Hit {
                                damage: 4.0,
                                stun: 10,
                                push: 8.0,
                                knock: i == 2,
                                ..PLAIN
                            });
                        }
                    }
                }
                // Sweeps the stage ahead of the caster and freezes.
                Element::Ice => {
                    let reach = h.t as f32 * 12.0;
                    let ahead = gap * h.dir;
                    if h.hits == 0 && (-10.0..reach).contains(&ahead) {
                        blow = Some(Hit {
                            damage: 12.0,
                            stun: 8,
                            push: 0.0,
                            freeze: 75,
                            ..PLAIN
                        });
                    }
                }
                // A cloud that drifts after the opponent; it weakens but
                // does not stop anyone.
                Element::Poison => {
                    h.x += (x - h.x).clamp(-0.8, 0.8);
                    if (x - h.x).abs() < 30.0 && y < 60.0 && !safe {
                        let target = &mut self.f[1 - h.owner];
                        target.poison = target.poison.max(20);
                        if h.t % 6 == 0 {
                            target.hp = (target.hp - 1.4).max(target.hp.min(1.0));
                        }
                    }
                }
                Element::Shadow => {}
            }
            // What travels meets the defence on the way; what rises or falls
            // on the spot meets only a shield all around.
            let target = 1 - h.owner;
            let met = self.f[target].shield.is_some_and(|s| {
                let travels = matches!(h.element, Element::Water | Element::Wind | Element::Ice);
                let front = match h.element {
                    Element::Water => h.waves().next().map(|w| w.1),
                    Element::Wind => Some(h.x),
                    Element::Ice => Some(h.x + h.dir * h.t as f32 * 12.0),
                    _ => None,
                };
                if s.wall() {
                    // It has passed the wall, coming from the caster's side.
                    travels
                        && h.dir * (s.x - h.x) > -30.0
                        && front.is_some_and(|at| h.dir * (at - s.x) >= 0.0)
                } else if !s.round() {
                    false
                } else if travels {
                    front.is_some_and(|at| h.dir * (at - x) >= -shield::RADIUS)
                } else if h.element == Element::Poison {
                    (x - h.x).abs() < shield::RADIUS
                } else {
                    blow.is_some()
                }
            });
            if met && self.meet(target, h.element, true) {
                h.t = h.life();
                continue;
            }
            if let (Some(hit), false) = (blow, safe) {
                if h.element != Element::Water {
                    h.hits += 1;
                }
                self.hazard_hit(h.owner, from, hit);
            }
        }
        hazards.retain(|h| h.t < h.life());
        self.hazards = hazards;
    }

    /// Fighters on the same height cannot stand inside each other.
    fn separate(&mut self) {
        let [a, b] = &mut self.f;
        let lying = |f: &Fighter| matches!(f.act, Act::Fall | Act::Down) || f.vanished();
        if lying(a) || lying(b) || (a.y - b.y).abs() > 45.0 {
            return;
        }
        let gap = b.x - a.x;
        let overlap = HALF * 2.0 - gap.abs();
        if overlap > 0.0 {
            let side = if gap == 0.0 { a.face } else { gap.signum() };
            a.x = (a.x - side * overlap / 2.0).clamp(LEFT, RIGHT);
            b.x = (b.x + side * overlap / 2.0).clamp(LEFT, RIGHT);
            // Against a wall the other one gives way.
            let rest = HALF * 2.0 - (b.x - a.x).abs();
            if rest > 0.0 {
                if a.x <= LEFT || a.x >= RIGHT {
                    b.x += side * rest;
                } else {
                    a.x -= side * rest;
                }
            }
        }
    }

    fn fly_shots(&mut self) {
        let mut sparks = Vec::new();
        let mut shots = std::mem::take(&mut self.shots);
        for s in &mut shots {
            let target = 1 - s.owner;
            s.advance(&self.f[target]);
            if s.spent {
                // A flask or boulder breaks on the floor.
                if s.y < 6.0 {
                    self.sounds.push(Sfx::impact(s.element));
                    sparks.push((Spark::Burst(s.element), s.x, 12.0, s.vx < 0.0));
                }
                continue;
            }
            let f = &self.f[target];
            let arrived = f.shield.is_some_and(|w| {
                if w.wall() {
                    s.y < shield::HIGH + 20.0 && (s.x - s.vx - w.x) * (s.x - w.x) <= 0.0
                } else {
                    w.round() && (s.x - f.x).abs() < shield::RADIUS && s.y < f.y + TALL + 10.0
                }
            });
            if arrived && self.meet(target, s.element, false) {
                s.spent = true;
                continue;
            }
            if s.touches(&self.f[target]) {
                s.spent = true;
                let from = s.vx.signum();
                let mut hit = s.hit();
                hit.damage *= self.f[s.owner].power;
                self.f[s.owner].energy = (self.f[s.owner].energy + 4.0).min(ENERGY);
                let guarded = self.f[target].take(hit, from);
                self.sounds.push(if guarded {
                    Sfx::Guard
                } else {
                    Sfx::impact(s.element)
                });
                if guarded {
                    sparks.push((Spark::Guard, s.x, s.y, from < 0.0));
                }
                sparks.push((Spark::Burst(s.element), s.x, s.y, from < 0.0));
            }
        }
        self.shots = shots;
        // Two shots that meet cancel each other.
        for i in 0..self.shots.len() {
            for j in i + 1..self.shots.len() {
                let (a, b) = (&self.shots[i], &self.shots[j]);
                if a.owner != b.owner
                    && !a.spent
                    && !b.spent
                    && (a.x - b.x).abs() < 14.0
                    && (a.y - b.y).abs() < 16.0
                {
                    sparks.push((Spark::Hit, (a.x + b.x) / 2.0, a.y, false));
                    self.shots[i].spent = true;
                    self.shots[j].spent = true;
                }
            }
        }
        self.shots.retain(|s| !s.spent);
        for (spark, x, y, left) in sparks {
            self.effect(spark, x, y, left);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(a: usize, b: usize, gap: f32) -> Fight {
        let mut g = Fight::new([a, b], 0);
        g.phase = Phase::Fight;
        g.f[0].x = 120.0;
        g.f[1].x = 120.0 + gap;
        g.f[0].energy = ENERGY;
        g
    }

    fn run(g: &mut Fight, first: Input, second: Input, ticks: u32) {
        g.step([first, second]);
        let held = |i: Input| Input {
            x: i.x,
            down: i.down,
            ..Default::default()
        };
        for _ in 1..ticks {
            g.step([Input::default(), held(second)]);
        }
    }

    const JAB: Input = Input {
        x: 0.0,
        up: false,
        down: false,
        jab: true,
        heavy: false,
        special: false,
        shot: false,
    };
    const IDLE: Input = Input { jab: false, ..JAB };
    const GUARD: Input = Input { x: 1.0, ..IDLE };

    #[test]
    fn every_move_of_everyone_hurts() {
        for (k, kind) in ROSTER.iter().enumerate() {
            for (input, gap) in [
                (JAB, 36.0),
                (
                    Input {
                        heavy: true,
                        ..IDLE
                    },
                    40.0,
                ),
                (
                    Input {
                        special: true,
                        ..IDLE
                    },
                    40.0,
                ),
                (Input { shot: true, ..IDLE }, 120.0),
            ] {
                let mut g = ready(k, 0, gap);
                run(&mut g, input, IDLE, 45);
                assert!(g.f[1].hp < g.f[1].max, "{} {input:?}", kind.name);
                assert_eq!(g.f[0].hp, g.f[0].max);
            }
        }
    }

    #[test]
    fn blows_are_heard() {
        let mut g = ready(0, 3, 36.0);
        let mut heard = Vec::new();
        for t in 0..60 {
            let shot = Input {
                shot: t == 20,
                ..IDLE
            };
            let first = if t == 0 { JAB } else { shot };
            g.step([first, IDLE]);
            heard.extend(g.sounds.iter().copied());
        }
        assert_eq!(heard, [Sfx::Swing, Sfx::Jab, Sfx::Fire, Sfx::Heavy]);
    }

    #[test]
    fn holding_away_guards() {
        for (k, kind) in ROSTER.iter().enumerate() {
            let mut open = ready(k, 0, 38.0);
            run(
                &mut open,
                Input {
                    heavy: true,
                    ..IDLE
                },
                IDLE,
                20,
            );
            let mut shut = ready(k, 0, 38.0);
            run(
                &mut shut,
                Input {
                    heavy: true,
                    ..IDLE
                },
                GUARD,
                20,
            );
            let lost = |g: &Fight| g.f[1].max - g.f[1].hp;
            assert!(lost(&shut) < lost(&open) * 0.3, "{}", kind.name);
        }
    }

    #[test]
    fn a_slide_goes_under_a_standing_guard() {
        let slide = Input {
            special: true,
            ..IDLE
        };
        let mut standing = ready(5, 0, 50.0);
        run(&mut standing, slide, GUARD, 20);
        let mut low = ready(5, 0, 50.0);
        run(
            &mut low,
            slide,
            Input {
                down: true,
                ..GUARD
            },
            20,
        );
        let lost = |g: &Fight| g.f[1].max - g.f[1].hp;
        assert!(lost(&standing) > 10.0 && lost(&low) < 5.0);
    }

    #[test]
    fn a_jump_avoids_the_quake() {
        let mut g = ready(3, 0, 80.0);
        g.step([IDLE, IDLE]);
        g.f[0].queued = Some((Act::Special, 5));
        for t in 0..20 {
            g.step([IDLE, Input { up: t == 3, ..IDLE }]);
        }
        assert_eq!(g.f[1].hp, g.f[1].max);
    }

    #[test]
    fn ice_freezes_and_poison_lingers() {
        let shot = Input { shot: true, ..IDLE };
        let mut g = ready(5, 0, 100.0);
        run(&mut g, shot, IDLE, 25);
        assert!(g.f[1].frozen > 0);
        let mut g = ready(6, 0, 110.0);
        run(&mut g, shot, IDLE, 28);
        let early = g.f[1].hp;
        assert!(g.f[1].poison > 0);
        run(&mut g, IDLE, IDLE, 60);
        assert!(g.f[1].hp < early - 3.0);
    }

    #[test]
    fn nobody_is_locked_in_jabs() {
        for (k, kind) in ROSTER.iter().enumerate() {
            let mut g = ready(k, 0, 28.0);
            g.f[1].x = RIGHT;
            g.f[0].x = RIGHT - 28.0;
            let (mut hit, mut out) = (false, false);
            for _ in 0..90 {
                g.step([JAB, IDLE]);
                hit |= g.f[1].act == Act::Hurt;
                // Either there is a moment to act, or the fall ends it.
                out |= hit && matches!(g.f[1].act, Act::Free | Act::Down);
            }
            assert!(out, "{}", kind.name);
        }
    }

    #[test]
    fn two_rounds_win_the_match() {
        let mut g = ready(0, 1, 60.0);
        for _ in 0..2 {
            g.phase = Phase::Fight;
            g.f[1].hp = 0.0;
            for _ in 0..OUTRO + 3 {
                g.step([IDLE, IDLE]);
            }
        }
        assert_eq!(g.phase, Phase::Over(0));
    }

    /// Taps the two directions of the command and its button.
    fn command(g: &mut Fight) {
        let ([a, b], button) = g.f[0].kind().element.command();
        let tap = |s: Step| Input {
            x: match s {
                Step::Forward => 1.0,
                Step::Back => -1.0,
                Step::Down => 0.0,
            },
            down: s == Step::Down,
            ..IDLE
        };
        for input in [tap(a), IDLE, tap(b), IDLE] {
            g.step([input, IDLE]);
        }
        g.step([
            Input {
                heavy: button == Button::Heavy,
                special: button == Button::Special,
                shot: button == Button::Shot,
                ..IDLE
            },
            IDLE,
        ]);
    }

    #[test]
    fn every_great_move_comes_out_and_hurts() {
        for (k, kind) in ROSTER.iter().enumerate() {
            let mut g = ready(k, (k + 1) % 8, 100.0);
            command(&mut g);
            assert_eq!(g.f[0].act, Act::Great, "{}", kind.name);
            let mut froze = false;
            for _ in 0..160 {
                g.step([IDLE, IDLE]);
                froze |= g.f[1].frozen > 40;
            }
            let lost = g.f[1].max - g.f[1].hp;
            println!("{} {lost:.1}", kind.name);
            assert!((7.0..45.0).contains(&lost), "{} {lost}", kind.name);
            assert_eq!(froze, kind.element == Element::Ice);
            assert!(g.hazards.is_empty());
        }
    }

    #[test]
    fn every_great_move_is_heard() {
        for (k, kind) in ROSTER.iter().enumerate() {
            let mut g = ready(k, (k + 1) % 8, 100.0);
            command(&mut g);
            let mut heard = 0;
            for _ in 0..160 {
                g.step([IDLE, IDLE]);
                let own = Sfx::great(kind.element);
                heard += g.sounds.iter().filter(|&&s| s == own).count();
            }
            let times = match kind.element {
                Element::Lightning => 5,
                Element::Earth | Element::Shadow => 3,
                _ => 1,
            };
            assert_eq!(heard, times, "{}", kind.name);
        }
    }

    fn raise(g: &mut Fight, i: usize) {
        let down = Input { down: true, ..IDLE };
        let last = Input {
            special: true,
            ..IDLE
        };
        g.f[i].energy = ENERGY;
        for input in [down, IDLE, down, IDLE, last] {
            let mut both = [IDLE, IDLE];
            both[i] = input;
            g.step(both);
        }
        for _ in 0..14 {
            g.step([IDLE, IDLE]);
        }
        assert!(g.f[i].shield.is_some(), "{}", g.f[i].kind().name);
    }

    fn shoot(a: usize, b: usize) -> Fight {
        let mut g = ready(a, b, 150.0);
        raise(&mut g, 1);
        g.f[0].energy = ENERGY;
        run(&mut g, Input { shot: true, ..IDLE }, IDLE, 50);
        g
    }

    #[test]
    fn everyone_can_raise_a_shield_and_it_fades() {
        for k in 0..ROSTER.len() {
            let mut g = ready(0, k, 150.0);
            raise(&mut g, 1);
            for _ in 0..160 {
                g.step([IDLE, IDLE]);
            }
            assert!(g.f[1].shield.is_none());
        }
    }

    #[test]
    fn shields_meet_shots() {
        // Fire on water: gone, and the water stays.
        let g = shoot(0, 1);
        assert!(g.f[1].hp == g.f[1].max && g.f[1].shield.is_some());
        // Water on a fire wall: the wall goes out and the wave arrives.
        let g = shoot(1, 0);
        assert!(g.f[1].hp < g.f[1].max && g.f[1].shield.is_none());
        // Water on lightning and lightning on water turn on the owner.
        for (a, b) in [(1, 4), (4, 1)] {
            let g = shoot(a, b);
            assert!(g.f[1].hp < g.f[1].max && g.f[1].shield.is_none());
        }
    }

    #[test]
    fn shields_meet_great_moves() {
        let great = |a: usize, b: usize| {
            let mut g = ready(a, b, 110.0);
            raise(&mut g, 1);
            g.f[0].energy = ENERGY;
            command(&mut g);
            for _ in 0..150 {
                g.step([IDLE, IDLE]);
            }
            (g.f[1].max - g.f[1].hp, g.f[1].shield.map(|s| s.element))
        };
        // A sea of fire dies on water and breaks through wind.
        assert_eq!(great(0, 1).0, 0.0);
        assert!(great(0, 2).0 > 6.0);
        // Three waves on a lightning shield.
        assert!(great(1, 4).0 >= 9.0);
    }

    #[test]
    fn a_stone_wall_is_solid() {
        let mut g = ready(0, 3, 150.0);
        raise(&mut g, 1);
        let wall = g.f[1].shield.unwrap().x;
        for _ in 0..60 {
            g.step([Input { x: 1.0, ..IDLE }, IDLE]);
        }
        assert!(g.f[0].x < wall);
    }

    #[test]
    fn a_great_move_needs_energy() {
        let mut g = ready(0, 1, 100.0);
        g.f[0].energy = SHOT_COST + 5.0;
        command(&mut g);
        assert_eq!(g.f[0].act, Act::Shoot);
    }

    #[test]
    fn a_jump_clears_the_whirlwind_and_a_step_the_bolt() {
        let mut g = ready(4, 0, 120.0);
        command(&mut g);
        for _ in 0..90 {
            // Walks on as soon as a bolt has picked its spot.
            let x = if g.f[1].x > 160.0 { -1.0 } else { 1.0 };
            let moving = g
                .hazards
                .first()
                .is_some_and(|h| h.t % great::BOLT_STEP > 0);
            g.step([
                IDLE,
                Input {
                    x: if moving { x } else { 0.0 },
                    ..IDLE
                },
            ]);
        }
        assert!(g.f[1].max - g.f[1].hp < 20.0);
    }

    #[test]
    fn time_up_goes_to_the_healthier_one() {
        let mut g = ready(0, 3, 60.0);
        g.left = 1;
        // More points but a smaller share.
        g.f[1].hp = g.f[1].max * 0.92;
        g.f[0].hp = g.f[0].max * 0.95;
        assert!(g.f[1].hp > g.f[0].hp);
        g.step([IDLE, IDLE]);
        assert!(matches!(g.phase, Phase::Outro(Some(0), _)));
    }
}
