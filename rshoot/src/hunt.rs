//! The hunting game: venomous animals peek out from cover and are worth points,
//! protected ones must be left alone. No X11 here, so it can be tested.

use crate::hunt_art;
use ruztpi_common::picture::Picture;

/// The view in frame pixels; the HUD sits below it.
pub const VIEW_W: i32 = 320;
pub const VIEW_H: i32 = 208;

pub const STAGES: usize = 5;
/// The arena is wider than the view; the mouse looks around in it.
pub const WORLD_W: i32 = 720;
/// Seconds per round.
pub const ROUND: f32 = 60.0;
pub const CLIP: u32 = 6;
pub const PENALTY: u32 = 150;
const RELOAD: f32 = 0.8;
const RISE: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Animal {
    Viper,
    Cobra,
    Krait,
    Rattler,
    Scorpion,
    Tarantula,
    Centipede,
    Frog,
    Orangutan,
    Hornbill,
    Paradise,
    Pangolin,
    Tortoise,
    Fennec,
    Proboscis,
    Eagle,
}

impl Animal {
    pub const ALL: [Animal; 16] = [
        Animal::Viper,
        Animal::Cobra,
        Animal::Krait,
        Animal::Rattler,
        Animal::Scorpion,
        Animal::Tarantula,
        Animal::Centipede,
        Animal::Frog,
        Animal::Orangutan,
        Animal::Hornbill,
        Animal::Paradise,
        Animal::Pangolin,
        Animal::Tortoise,
        Animal::Fennec,
        Animal::Proboscis,
        Animal::Eagle,
    ];

    pub fn venomous(self) -> bool {
        (self as usize) < Animal::Orangutan as usize
    }

    /// Indonesian and English names.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Animal::Viper => ("VIPER", "PIT VIPER"),
            Animal::Cobra => ("KOBRA", "COBRA"),
            Animal::Krait => ("WELANG", "KRAIT"),
            Animal::Rattler => ("ULAR DERIK", "RATTLER"),
            Animal::Scorpion => ("KALAJENGKING", "SCORPION"),
            Animal::Tarantula => ("TARANTULA", "TARANTULA"),
            Animal::Centipede => ("KELABANG", "CENTIPEDE"),
            Animal::Frog => ("KATAK PANAH", "DART FROG"),
            Animal::Orangutan => ("ORANGUTAN", "ORANGUTAN"),
            Animal::Hornbill => ("RANGKONG", "HORNBILL"),
            Animal::Paradise => ("CENDERAWASIH", "BIRD OF PARADISE"),
            Animal::Pangolin => ("TRENGGILING", "PANGOLIN"),
            Animal::Tortoise => ("KURA-KURA", "TORTOISE"),
            Animal::Fennec => ("RUBAH FENNEC", "FENNEC FOX"),
            Animal::Proboscis => ("BEKANTAN", "PROBOSCIS MONKEY"),
            Animal::Eagle => ("ELANG JAWA", "HAWK-EAGLE"),
        }
    }
}

pub struct Stage {
    pub name: (&'static str, &'static str),
    pub venomous: [Animal; 3],
    pub protected: [Animal; 2],
}

pub const PLACES: [Stage; STAGES] = [
    Stage {
        name: ("HUTAN HUJAN", "RAIN FOREST"),
        venomous: [Animal::Viper, Animal::Tarantula, Animal::Frog],
        protected: [Animal::Orangutan, Animal::Hornbill],
    },
    Stage {
        name: ("SEMAK BELUKAR", "SCRUBLAND"),
        venomous: [Animal::Cobra, Animal::Centipede, Animal::Tarantula],
        protected: [Animal::Pangolin, Animal::Paradise],
    },
    Stage {
        name: ("GURUN PASIR", "SAND DESERT"),
        venomous: [Animal::Rattler, Animal::Scorpion, Animal::Tarantula],
        protected: [Animal::Fennec, Animal::Tortoise],
    },
    Stage {
        name: ("RAWA", "SWAMP"),
        venomous: [Animal::Krait, Animal::Cobra, Animal::Frog],
        protected: [Animal::Proboscis, Animal::Hornbill],
    },
    Stage {
        name: ("GUNUNG BERBATU", "ROCKY MOUNTAIN"),
        venomous: [Animal::Viper, Animal::Scorpion, Animal::Centipede],
        protected: [Animal::Eagle, Animal::Pangolin],
    },
];

/// A hiding place: the cover and where the animal behind it moves.
pub struct Spot {
    pub cover: Picture,
    pub left: i32,
    pub top: i32,
    /// Centre of the animal when hidden and when fully out.
    pub hidden: (f32, f32),
    pub shown: (f32, f32),
    pub size: f32,
    pub mirror: bool,
}

#[derive(Clone, Copy)]
pub struct Actor {
    pub animal: Animal,
    pub spot: usize,
    pub age: f32,
    stay: f32,
}

/// The words that float up from a hit.
#[derive(Clone, Copy)]
pub struct Note {
    pub animal: Animal,
    /// Points gained, negative for a protected animal.
    pub points: i32,
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

pub struct Outcome {
    pub won: bool,
    pub score: u32,
    pub stars: u8,
    /// Which advice to give: 0 protected, 1 accuracy, 2 speed, 3 praise.
    pub advice: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub shots: u32,
    pub hits: u32,
    pub protected: u32,
}

impl Stats {
    pub fn accuracy(&self) -> u32 {
        (self.hits * 100).checked_div(self.shots).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    /// Mouse movement in pixels since the last step.
    pub dx: f32,
    pub dy: f32,
    pub click: bool,
    pub reload: bool,
}

pub struct Hunt {
    pub stage: usize,
    pub background: Vec<u32>,
    pub spots: Vec<Spot>,
    /// One picture per `Animal`, in the order of `Animal::ALL`.
    pub pictures: Vec<Picture>,
    pub actors: Vec<Actor>,
    pub notes: Vec<Note>,
    /// Centre of the aim circle, in arena pixels.
    pub aim: (f32, f32),
    pub ammo: u32,
    pub reloading: f32,
    pub flash: f32,
    pub time: f32,
    pub score: u32,
    pub stats: Stats,
    next: f32,
    seed: u32,
    pub over: bool,
}

impl Hunt {
    pub fn new(stage: usize, seed: u32) -> Self {
        let stage = stage.min(STAGES - 1);
        Self {
            stage,
            background: hunt_art::background(stage, WORLD_W as usize, VIEW_H as usize),
            spots: hunt_art::spots(stage),
            pictures: Animal::ALL.iter().map(|&a| hunt_art::animal(a)).collect(),
            actors: Vec::new(),
            notes: Vec::new(),
            aim: (WORLD_W as f32 / 2.0, VIEW_H as f32 / 2.0),
            ammo: CLIP,
            reloading: 0.0,
            flash: 0.0,
            time: 0.0,
            score: 0,
            stats: Stats::default(),
            next: 0.4,
            seed: seed | 1,
            over: false,
        }
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn pick(&mut self, n: usize) -> usize {
        ((self.random() * n as f32) as usize).min(n - 1)
    }

    /// The left edge of the view. The aim circle stays in the middle of the
    /// screen until the view reaches an end of the arena.
    pub fn camera(&self) -> i32 {
        (self.aim.0 as i32 - VIEW_W / 2).clamp(0, WORLD_W - VIEW_W)
    }

    /// Centre of an animal now.
    pub fn place(&self, a: &Actor) -> (f32, f32) {
        let s = &self.spots[a.spot];
        let out = (a.age / RISE)
            .min((a.stay + RISE * 2.0 - a.age) / RISE)
            .clamp(0.0, 1.0);
        (
            s.hidden.0 + (s.shown.0 - s.hidden.0) * out,
            s.hidden.1 + (s.shown.1 - s.hidden.1) * out,
        )
    }

    /// Is the animal's picture solid at this screen pixel?
    fn covers(&self, a: &Actor, x: f32, y: f32) -> bool {
        let s = &self.spots[a.spot];
        let (cx, cy) = self.place(a);
        let picture = &self.pictures[a.animal as usize];
        let k = picture.w as f32 / s.size;
        let mut u = (x - cx + s.size / 2.0) * k;
        if s.mirror {
            u = picture.w as f32 - u;
        }
        let v = (y - cy + s.size / 2.0) * k;
        hunt_art::opaque(picture, u.floor() as i32, v.floor() as i32)
    }

    /// The animal that a shot at this pixel would reach; cover stops the shot.
    fn under(&self, x: f32, y: f32) -> Option<usize> {
        for (i, s) in self.spots.iter().enumerate().rev() {
            if hunt_art::opaque(&s.cover, x as i32 - s.left, y as i32 - s.top) {
                return None;
            }
            let found = self
                .actors
                .iter()
                .position(|a| a.spot == i && self.covers(a, x, y));
            if found.is_some() {
                return found;
            }
        }
        None
    }

    fn spawn(&mut self) {
        let free: Vec<usize> = (0..self.spots.len())
            .filter(|i| self.actors.iter().all(|a| a.spot != *i))
            .collect();
        if self.actors.len() >= 6 || free.is_empty() {
            return;
        }
        // Mostly where the player is looking, so there is always something to do.
        let left = self.camera() as f32;
        let near: Vec<usize> = free
            .iter()
            .copied()
            .filter(|&i| (left..left + VIEW_W as f32).contains(&self.spots[i].shown.0))
            .collect();
        let from = if near.is_empty() || self.random() < 0.3 {
            free
        } else {
            near
        };
        let spot = from[self.pick(from.len())];
        let place = &PLACES[self.stage];
        let animal = if self.random() < 0.65 {
            place.venomous[self.pick(3)]
        } else {
            place.protected[self.pick(2)]
        };
        // Later places and later seconds give less time.
        let stay = (2.3 - self.time / ROUND * 0.9) * (1.0 - self.stage as f32 * 0.07);
        self.actors.push(Actor {
            animal,
            spot,
            age: 0.0,
            stay,
        });
    }

    fn shoot(&mut self) {
        self.ammo -= 1;
        self.flash = 0.08;
        self.stats.shots += 1;
        let (x, y) = self.aim;
        // The middle of the circle first, then just around it.
        let found = [(0.0, 0.0), (-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)]
            .iter()
            .find_map(|&(dx, dy)| self.under(x + dx, y + dy));
        let Some(i) = found else { return };
        let actor = self.actors.swap_remove(i);
        let points = if actor.animal.venomous() {
            self.stats.hits += 1;
            let points = if actor.age < 0.9 { 150 } else { 100 };
            self.score += points;
            points as i32
        } else {
            self.stats.protected += 1;
            self.score = self.score.saturating_sub(PENALTY);
            -(PENALTY as i32)
        };
        self.notes.push(Note {
            animal: actor.animal,
            points,
            x,
            y,
            age: 0.0,
        });
    }

    pub fn step(&mut self, input: &Input, dt: f32, sensitivity: u32) {
        if self.over {
            return;
        }
        let k = sensitivity as f32 / 16.0;
        self.aim.0 = (self.aim.0 + input.dx * k).clamp(0.0, WORLD_W as f32 - 1.0);
        self.aim.1 = (self.aim.1 + input.dy * k).clamp(0.0, VIEW_H as f32 - 1.0);
        self.time += dt;
        self.flash = (self.flash - dt).max(0.0);
        for n in &mut self.notes {
            n.age += dt;
        }
        self.notes.retain(|n| n.age < 1.0);
        for a in &mut self.actors {
            a.age += dt;
        }
        self.actors.retain(|a| a.age < a.stay + RISE * 2.0);
        self.next -= dt;
        if self.next <= 0.0 {
            self.spawn();
            self.next = 1.0 - self.time / ROUND * 0.4;
        }
        if self.reloading > 0.0 {
            self.reloading = (self.reloading - dt).max(0.0);
            if self.reloading == 0.0 {
                self.ammo = CLIP;
            }
        } else if input.reload && self.ammo < CLIP || input.click && self.ammo == 0 {
            self.reloading = RELOAD;
        } else if input.click {
            self.shoot();
        }
        self.over = self.time >= ROUND;
    }

    pub fn outcome(&self) -> Outcome {
        let s = &self.stats;
        let won = self.score >= 1000;
        let two = self.score >= 2500;
        let three = self.score >= 4000 && s.protected <= 1;
        let stars = if won {
            1 + u8::from(two) + u8::from(three)
        } else {
            0
        };
        let advice = match () {
            _ if stars == 3 => 3,
            _ if s.protected > 1 => 0,
            _ if s.accuracy() < 70 => 1,
            _ => 2,
        };
        Outcome {
            won,
            score: self.score,
            stars,
            advice,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    /// A pixel of the animal that no cover hides.
    fn open_pixel(h: &Hunt, i: usize) -> Option<(f32, f32)> {
        let a = h.actors[i];
        let (cx, cy) = h.place(&a);
        let r = h.spots[a.spot].size as i32 / 2;
        (-r..r)
            .flat_map(|y| (-r..r).map(move |x| (cx + x as f32, cy + y as f32)))
            .filter(|&(x, y)| x >= 0.0 && y >= 0.0 && x < WORLD_W as f32 && y < VIEW_H as f32)
            .find(|&(x, y)| h.under(x, y) == Some(i))
    }

    fn play(stage: usize, wants: impl Fn(Animal) -> bool) -> Hunt {
        let mut h = Hunt::new(stage, 11);
        while !h.over {
            let target = (0..h.actors.len())
                .filter(|&i| wants(h.actors[i].animal) && h.actors[i].age > RISE)
                .find_map(|i| open_pixel(&h, i));
            if let Some(aim) = target {
                h.aim = aim;
            }
            let reload = h.ammo == 0;
            h.step(
                &Input {
                    click: target.is_some() && !reload,
                    reload,
                    ..Default::default()
                },
                DT,
                8,
            );
        }
        h
    }

    #[test]
    fn every_place_can_earn_three_stars() {
        for stage in 0..STAGES {
            let h = play(stage, Animal::venomous);
            let o = h.outcome();
            assert!(o.won && o.stars == 3, "stage {stage}: {}", o.score);
        }
    }

    #[test]
    fn protected_animals_cost_points() {
        let h = play(0, |_| true);
        assert!(h.stats.protected > 0);
        assert!(h.score < play(0, Animal::venomous).score);
        assert_eq!(play(0, |a| !a.venomous()).score, 0);
    }

    #[test]
    fn an_idle_player_fails() {
        let h = play(0, |_| false);
        assert!(!h.outcome().won && h.outcome().stars == 0);
    }

    #[test]
    fn places_keep_the_two_kinds_apart() {
        for p in &PLACES {
            assert!(p.venomous.iter().all(|a| a.venomous()));
            assert!(p.protected.iter().all(|a| !a.venomous()));
        }
        assert!(Animal::ALL
            .iter()
            .enumerate()
            .all(|(i, &a)| a as usize == i));
    }

    #[test]
    fn every_animal_can_be_hit_at_every_spot() {
        for (stage, place) in PLACES.iter().enumerate() {
            let mut h = Hunt::new(stage, 1);
            for spot in 0..h.spots.len() {
                for &animal in place.venomous.iter().chain(&place.protected) {
                    h.actors = vec![Actor {
                        animal,
                        spot,
                        age: 1.0,
                        stay: 2.0,
                    }];
                    assert!(open_pixel(&h, 0).is_some(), "{animal:?} at {spot}");
                }
            }
        }
    }

    #[test]
    fn the_mouse_pans_the_view_and_keeps_the_circle_in_the_middle() {
        let mut h = Hunt::new(0, 1);
        let middle = h.aim.0 as i32 - h.camera();
        assert_eq!(middle, VIEW_W / 2);
        let right = Input {
            dx: 100.0,
            ..Default::default()
        };
        let before = h.camera();
        h.step(&right, DT, 8);
        assert!(h.camera() > before);
        assert_eq!(h.aim.0 as i32 - h.camera(), middle);
        // At the end of the arena the circle goes on to the edge.
        for _ in 0..40 {
            h.step(&right, DT, 8);
        }
        assert_eq!(h.camera(), WORLD_W - VIEW_W);
        assert_eq!(h.aim.0 as i32, WORLD_W - 1);
    }

    #[test]
    fn the_sixth_shot_needs_a_reload() {
        let mut h = Hunt::new(0, 1);
        let click = Input {
            click: true,
            ..Default::default()
        };
        for _ in 0..7 {
            h.step(&click, DT, 8);
        }
        assert_eq!((h.stats.shots, h.ammo), (6, 0));
        for _ in 0..30 {
            h.step(&Input::default(), DT, 8);
        }
        assert_eq!(h.ammo, CLIP);
    }
}
