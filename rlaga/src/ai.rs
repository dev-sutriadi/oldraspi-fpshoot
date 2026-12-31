//! The computer opponent: it plays with the same inputs as a person.

use crate::fight::{Act, Fight, Input, SHOT_COST, SPECIAL_COST};
use crate::great;
use crate::roster::{Button, Element, Special, Step};
use crate::shield;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

pub const LEVELS: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

struct Skill {
    /// Ticks between two decisions.
    pace: u32,
    /// Chance to answer an attack with a guard or a jump.
    defend: f32,
    /// Chance to do something useful at each decision.
    attack: f32,
}

impl Level {
    fn skill(self) -> Skill {
        match self {
            Level::Easy => Skill {
                pace: 17,
                defend: 0.15,
                attack: 0.45,
            },
            Level::Medium => Skill {
                pace: 10,
                defend: 0.42,
                attack: 0.7,
            },
            Level::Hard => Skill {
                pace: 8,
                defend: 0.52,
                attack: 0.8,
            },
        }
    }

    /// Health and damage of story opponents.
    pub fn handicap(self) -> (f32, f32) {
        match self {
            Level::Easy => (0.8, 0.6),
            Level::Medium => (1.0, 0.9),
            Level::Hard => (0.95, 0.92),
        }
    }
}

pub struct Ai {
    level: Level,
    /// 0 for the first opponent, 1 for the boss.
    progress: f32,
    seed: u32,
    plan: Input,
    left: u32,
    /// The answer to the attack that is on its way, once decided.
    answer: Option<Input>,
    /// Inputs of a great move still to be given, last first.
    command: Vec<Input>,
    /// Whether it noticed the hazard on the stage.
    dodge: Option<bool>,
    /// Whether it already thought about a shield for this threat.
    covered: bool,
}

impl Ai {
    pub fn new(level: Level, progress: f32, seed: u32) -> Self {
        Self {
            level,
            progress,
            seed: seed | 1,
            plan: Input::default(),
            left: 0,
            answer: None,
            command: Vec::new(),
            dodge: None,
            covered: false,
        }
    }

    fn roll(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn think(&mut self, g: &Fight, me: usize) -> Input {
        let (own, foe) = (&g.f[me], &g.f[1 - me]);
        let toward = if foe.x >= own.x { 1.0 } else { -1.0 };
        let gap = (foe.x - own.x).abs();
        let skill = self.level.skill();

        if let Some(next) = self.command.pop() {
            return next;
        }
        // Now and then a shield goes up against what is on the way.
        let threat = g.shots.iter().any(|s| s.owner != me) || foe.act == Act::Great;
        if !threat {
            self.covered = false;
        } else if !self.covered {
            self.covered = true;
            if own.shield.is_none()
                && own.energy >= shield::COST
                && own.act == Act::Free
                && self.roll() < skill.defend * 0.5
            {
                let down = Input {
                    down: true,
                    ..Default::default()
                };
                let idle = Input::default();
                let last = Input {
                    special: true,
                    ..idle
                };
                self.command = vec![last, idle, down, idle, down];
                return self.command.pop().unwrap_or_default();
            }
        }
        // Nothing to aim at: it wanders.
        if foe.hidden() {
            let x = if (g.ticks / 30).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            return Input {
                x,
                ..Default::default()
            };
        }
        // Fire is walked out of; wind and water are jumped or guarded.
        let danger = g.hazards.iter().find(|h| h.owner != me).copied();
        match danger {
            None => self.dodge = None,
            Some(h) => {
                let noticed = match self.dodge {
                    Some(yes) => yes,
                    None => {
                        let yes = self.roll() < skill.defend + self.progress * 0.12;
                        self.dodge = Some(yes);
                        yes
                    }
                };
                let near = (h.x - own.x).abs();
                let away = if own.x >= h.x { 1.0 } else { -1.0 };
                // Against a wall the way out is past the middle.
                let out = if !(60.0..260.0).contains(&own.x) {
                    (160.0 - own.x).signum()
                } else {
                    away
                };
                if noticed {
                    match h.element {
                        Element::Fire if near < 60.0 => {
                            return Input {
                                x: out,
                                ..Default::default()
                            }
                        }
                        Element::Lightning | Element::Earth if near < 30.0 => {
                            return Input {
                                x: out,
                                ..Default::default()
                            }
                        }
                        Element::Wind | Element::Water if near < 70.0 => {
                            return Input {
                                x: -toward,
                                up: near < 55.0,
                                ..Default::default()
                            }
                        }
                        Element::Ice => {
                            return Input {
                                x: -toward,
                                ..Default::default()
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        let shadow = foe.act == Act::Great && foe.kind().element == Element::Shadow;
        let blow = (matches!(foe.act, Act::Jab | Act::Heavy | Act::Special) || shadow)
            && gap < if foe.act == Act::Special { 110.0 } else { 62.0 };
        let shot = g
            .shots
            .iter()
            .find(|s| s.owner != me && (own.x - s.x) * s.vx > 0.0 && (own.x - s.x).abs() < 70.0);
        if blow || shot.is_some() {
            if self.answer.is_none() {
                let chance = skill.defend + self.progress * 0.12;
                let special = foe.kind().special;
                let jump = shot.is_some() && self.roll() < 0.4
                    || foe.act == Act::Special && special == Special::Quake;
                self.answer = Some(if self.roll() > chance {
                    // Not noticed: carries on with the plan.
                    self.plan
                } else if jump {
                    Input {
                        x: toward,
                        up: true,
                        ..Default::default()
                    }
                } else {
                    Input {
                        x: -toward,
                        down: foe.act == Act::Special && special == Special::Slide,
                        ..Default::default()
                    }
                });
            }
            let answer = self.answer.unwrap_or_default();
            // Presses count once.
            self.answer = Some(Input {
                x: answer.x,
                down: answer.down,
                ..Default::default()
            });
            return answer;
        }
        self.answer = None;

        if self.left > 0 {
            self.left -= 1;
            // In the air, kick on the way down.
            let kick = own.y > 0.0 && own.act == Act::Free && gap < 48.0 && own.y < 45.0;
            return Input {
                heavy: kick,
                ..self.plan
            };
        }
        let r = self.roll();
        self.left = skill.pace + (r * 5.0) as u32;
        let go = self.roll() < skill.attack + self.progress * 0.08;
        let choice = self.roll();
        let rich = |cost: f32| own.energy >= cost;
        let idle = Input::default();
        let walk = Input { x: toward, ..idle };
        let ready = rich(great::COST) && g.hazards.iter().all(|h| h.owner != me);
        if go && ready && self.roll() < 0.35 {
            let element = own.kind().element;
            let near = match element {
                Element::Shadow | Element::Fire | Element::Poison => true,
                Element::Lightning | Element::Earth => true,
                _ => gap > 50.0,
            };
            if near {
                self.command = command_inputs(element, toward);
                return self.command.pop().unwrap_or_default();
            }
        }
        let press = if !go {
            // Waits, or steps back a little.
            if choice < 0.3 {
                Input { x: -toward, ..idle }
            } else {
                idle
            }
        } else if gap < 52.0 {
            if rich(SPECIAL_COST) && choice < 0.3 {
                Input {
                    special: true,
                    ..idle
                }
            } else if choice < 0.6 {
                Input { jab: true, ..idle }
            } else if choice < 0.88 {
                Input {
                    heavy: true,
                    ..idle
                }
            } else {
                Input { x: -toward, ..idle }
            }
        } else {
            let leaps = match own.kind().special {
                Special::Dash | Special::Pounce => gap < 95.0,
                Special::Quake | Special::Slide => gap < 85.0,
                Special::Vanish => true,
                _ => false,
            };
            let fits = match own.kind().element {
                Element::Earth | Element::Poison => (80.0..170.0).contains(&gap),
                _ => gap > 75.0,
            };
            if leaps && rich(SPECIAL_COST) && choice < 0.3 {
                Input {
                    special: true,
                    ..idle
                }
            } else if fits && rich(SHOT_COST) && choice < 0.55 {
                Input { shot: true, ..idle }
            } else if gap < 130.0 && choice > 0.88 {
                Input { up: true, ..walk }
            } else {
                walk
            }
        };
        // Attacks and jumps are pressed once, walking is held.
        let held = !(press.jab || press.heavy || press.special || press.shot || press.up);
        self.plan = if held { press } else { idle };
        press
    }
}

/// What has to be pressed for a great move, last first.
fn command_inputs(element: Element, toward: f32) -> Vec<Input> {
    let ([a, b], button) = element.command();
    let idle = Input::default();
    let tap = |s: Step| Input {
        x: match s {
            Step::Forward => toward,
            Step::Back => -toward,
            Step::Down => 0.0,
        },
        down: s == Step::Down,
        ..idle
    };
    let last = Input {
        heavy: button == Button::Heavy,
        special: button == Button::Special,
        shot: button == Button::Shot,
        ..idle
    };
    vec![last, idle, tap(b), idle, tap(a), idle]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fight::Phase;
    use crate::roster::{COUNT, ROSTER};

    /// Winner of one match between two computers.
    fn duel(kinds: [usize; 2], levels: [Level; 2], seed: u32) -> usize {
        let mut g = Fight::new(kinds, 0);
        let mut ai = [
            Ai::new(levels[0], 0.5, seed * 7919 + 13),
            Ai::new(levels[1], 0.5, seed * 104_729 + 5),
        ];
        for _ in 0..30 * 60 * 8 {
            let inputs = [ai[0].think(&g, 0), ai[1].think(&g, 1)];
            g.step(inputs);
            assert!(g
                .f
                .iter()
                .all(|f| (0.0..=320.0).contains(&f.x) && f.y >= 0.0));
            if let Phase::Over(w) = g.phase {
                return w;
            }
        }
        panic!("no winner between {kinds:?}");
    }

    #[test]
    fn harder_levels_play_better() {
        for (better, worse) in [(Level::Medium, Level::Easy), (Level::Hard, Level::Medium)] {
            let wins: usize = (1..60)
                .map(|s| {
                    let k = [s as usize % COUNT, (s as usize / 3) % COUNT];
                    usize::from(duel(k, [better, worse], s) == 0)
                })
                .sum();
            assert!(wins > 37, "{better:?} won only {wins} of 59");
        }
    }

    /// The same player wins less often on every level up.
    #[test]
    fn the_story_gets_harder_with_the_level() {
        let share = LEVELS.map(|level| {
            let (mut won, mut played) = (0, 0);
            for stage in 0..6 {
                for seed in 1..=12 {
                    let mut g = Fight::new([seed as usize % 2, 2 + stage], 0);
                    let (health, power) = level.handicap();
                    g.handicap(1, health, power);
                    let mut you = Ai::new(Level::Medium, 0.0, seed * 7919);
                    let mut foe = Ai::new(level, stage as f32 / 5.0, seed * 31 + 7);
                    while !matches!(g.phase, Phase::Over(_)) {
                        let inputs = [you.think(&g, 0), foe.think(&g, 1)];
                        g.step(inputs);
                    }
                    won += u32::from(g.phase == Phase::Over(0));
                    played += 1;
                }
            }
            won * 100 / played
        });
        println!("{share:?}");
        assert!(
            share[0] > 80 && share[0] > share[1] + 15 && share[1] > share[2] + 15,
            "{share:?}"
        );
        assert!(share[2] >= 5, "{share:?}");
    }

    #[test]
    fn nobody_is_hopeless_or_unbeatable() {
        let mut won = [0u32; COUNT];
        let mut played = [0u32; COUNT];
        for a in 0..COUNT {
            for b in 0..COUNT {
                for s in 1..=6 {
                    if a != b {
                        let w = duel([a, b], [Level::Medium; 2], s + (a * 8 + b) as u32 * 10);
                        won[[a, b][w]] += 1;
                        played[a] += 1;
                        played[b] += 1;
                    }
                }
            }
        }
        let share: Vec<_> = (0..COUNT)
            .map(|k| (ROSTER[k].name, won[k] * 100 / played[k]))
            .collect();
        assert!(share.iter().all(|s| (35..=65).contains(&s.1)), "{share:?}");
    }
}
