//! The hunting game: venomous animals come out from cover and are worth points,
//! protected and harmless animals must be left alone. No X11 here, so it can
//! be tested.

use crate::art;
use ruztpi_common::picture::Picture;

/// The view in frame pixels; the HUD sits below it.
pub const VIEW_W: i32 = 320;
pub const VIEW_H: i32 = 208;
/// The arena is wider than the view; the pointer looks around in it.
pub const WORLD_W: i32 = 960;
pub const STAGES: usize = 5;
/// Seconds per round.
pub const ROUND: f32 = 60.0;
pub const CLIP: u32 = 6;
pub const PENALTY: u32 = 150;
pub const HARMLESS_PENALTY: u32 = 100;
const RELOAD: f32 = 0.8;
/// Seconds between shots while the button is held.
const REPEAT: f32 = 0.5;
const RISE: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Animal {
    Cobra,
    Scorpion,
    Viper,
    Wasp,
    Lionfish,
    Tiger,
    Orangutan,
    Rhino,
    Hornbill,
    Turtle,
    Cow,
    Goat,
    Sheep,
    Rooster,
    Pig,
    Penguin,
    Crab,
    Hermit,
    Gull,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Venomous,
    Protected,
    /// Livestock and the small life of the shore.
    Harmless,
}

impl Animal {
    #[cfg(test)]
    pub const ALL: [Animal; 19] = [
        Animal::Cobra,
        Animal::Scorpion,
        Animal::Viper,
        Animal::Wasp,
        Animal::Lionfish,
        Animal::Tiger,
        Animal::Orangutan,
        Animal::Rhino,
        Animal::Hornbill,
        Animal::Turtle,
        Animal::Cow,
        Animal::Goat,
        Animal::Sheep,
        Animal::Rooster,
        Animal::Pig,
        Animal::Penguin,
        Animal::Crab,
        Animal::Hermit,
        Animal::Gull,
    ];

    pub fn kind(self) -> Kind {
        match self as usize {
            0..5 => Kind::Venomous,
            5..10 | 15 => Kind::Protected,
            _ => Kind::Harmless,
        }
    }

    /// Pixels walked per second once out of cover.
    fn pace(self) -> f32 {
        match self {
            Animal::Penguin | Animal::Gull => 30.0,
            Animal::Crab => 36.0,
            Animal::Hermit => 22.0,
            _ => 12.0,
        }
    }

    fn flies(self) -> bool {
        matches!(self, Animal::Wasp | Animal::Hornbill)
    }

    /// Indonesian and English names.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Animal::Cobra => ("KOBRA", "COBRA"),
            Animal::Scorpion => ("KALAJENGKING", "SCORPION"),
            Animal::Viper => ("VIPER", "PIT VIPER"),
            Animal::Wasp => ("TAWON", "WASP"),
            Animal::Lionfish => ("IKAN SINGA", "LIONFISH"),
            Animal::Tiger => ("HARIMAU", "TIGER"),
            Animal::Orangutan => ("ORANGUTAN", "ORANGUTAN"),
            Animal::Rhino => ("BADAK", "RHINO"),
            Animal::Hornbill => ("RANGKONG", "HORNBILL"),
            Animal::Turtle => ("PENYU", "SEA TURTLE"),
            Animal::Cow => ("SAPI", "COW"),
            Animal::Goat => ("KAMBING", "GOAT"),
            Animal::Sheep => ("DOMBA", "SHEEP"),
            Animal::Rooster => ("AYAM", "ROOSTER"),
            Animal::Pig => ("BABI", "PIG"),
            Animal::Penguin => ("PINGUIN", "PENGUIN"),
            Animal::Crab => ("KEPITING", "CRAB"),
            Animal::Hermit => ("KELOMANG", "HERMIT"),
            Animal::Gull => ("CAMAR", "SEAGULL"),
        }
    }
}

pub struct Stage {
    pub name: (&'static str, &'static str),
    pub venomous: [Animal; 3],
    /// The animals to leave alone.
    pub spared: &'static [Animal],
    /// The tall thing animals step out from, and the low ones they hide behind,
    /// as numbers on the sheet of props.
    tall: usize,
    low: [usize; 4],
}

pub const PLACES: [Stage; STAGES] = [
    Stage {
        name: ("SABANA", "SAVANNA"),
        venomous: [Animal::Cobra, Animal::Scorpion, Animal::Wasp],
        spared: &[Animal::Tiger, Animal::Rhino],
        tall: 0,
        low: [1, 2, 3, 4],
    },
    Stage {
        name: ("HUTAN HUJAN", "RAIN FOREST"),
        venomous: [Animal::Viper, Animal::Cobra, Animal::Wasp],
        spared: &[Animal::Orangutan, Animal::Hornbill],
        tall: 5,
        low: [6, 7, 8, 9],
    },
    Stage {
        name: ("GURUN BATU", "ROCK DESERT"),
        venomous: [Animal::Scorpion, Animal::Cobra, Animal::Viper],
        spared: &[Animal::Rhino, Animal::Tiger],
        tall: 10,
        low: [11, 12, 13, 14],
    },
    Stage {
        name: ("PANTAI", "BEACH"),
        venomous: [Animal::Lionfish, Animal::Scorpion, Animal::Wasp],
        spared: &[
            Animal::Turtle,
            Animal::Penguin,
            Animal::Crab,
            Animal::Hermit,
            Animal::Gull,
        ],
        tall: 15,
        low: [16, 17, 18, 19],
    },
    Stage {
        name: ("DESA", "VILLAGE"),
        venomous: [Animal::Cobra, Animal::Viper, Animal::Wasp],
        spared: &[
            Animal::Cow,
            Animal::Goat,
            Animal::Sheep,
            Animal::Rooster,
            Animal::Pig,
        ],
        tall: 20,
        low: [21, 22, 23, 24],
    },
];

/// A hiding place: the cover and where the animal behind it comes out.
pub struct Spot {
    pub cover: Picture,
    pub left: i32,
    pub top: i32,
    /// Size of the animal here.
    pub size: f32,
    /// Where its feet are when hidden and when out.
    hidden: (f32, f32),
    shown: (f32, f32),
    /// 1 or -1 for a tall spot, 0 where the animal rises from behind.
    side: f32,
}

/// Where the animals of a place come out, far spots first.
fn spots(stage: usize, props: &[Picture]) -> Vec<Spot> {
    let place = &PLACES[stage];
    let mut out = Vec::new();
    let mut next = 0;
    // Each row: feet of the covers, height of a low and a tall cover, size of
    // the animals, and the places (a tall one is marked with its side).
    type Row = (i32, i32, i32, f32, &'static [(i32, i8)]);
    let rows: [Row; 3] = [
        (
            166,
            26,
            84,
            36.0,
            &[
                (60, 0),
                (190, 1),
                (300, 0),
                (420, 0),
                (540, -1),
                (660, 0),
                (780, 0),
                (900, -1),
            ],
        ),
        (
            186,
            34,
            120,
            48.0,
            &[
                (26, 1),
                (130, 0),
                (250, 0),
                (362, -1),
                (482, 0),
                (600, 0),
                (716, 1),
                (830, 0),
                (934, -1),
            ],
        ),
        (
            210,
            42,
            0,
            60.0,
            &[
                (74, 0),
                (196, 0),
                (312, 0),
                (434, 0),
                (548, 0),
                (668, 0),
                (782, 0),
                (894, 0),
            ],
        ),
    ];
    for (foot, low, tall, size, places) in rows {
        for &(x, side) in places {
            let (which, height) = if side == 0 {
                next += 1;
                (place.low[next % 4], low)
            } else {
                (place.tall, tall)
            };
            let source = &props[which];
            let width = (source.w as i32 * height / source.h as i32).min(96);
            let cover = art::resized(source, width as usize, height as usize);
            let (x_f, foot_f) = (x as f32, foot as f32);
            let side = f32::from(side);
            let (hidden, shown) = if side == 0.0 {
                ((x_f, foot_f - 2.0), (x_f, foot_f - height as f32 * 0.75))
            } else {
                let reach = width as f32 * 0.18 + size * 0.45;
                ((x_f, foot_f - 3.0), (x_f + side * reach, foot_f - 3.0))
            };
            out.push(Spot {
                cover,
                left: x - width / 2,
                top: foot - height,
                size,
                hidden,
                shown,
                side,
            });
        }
    }
    out
}

#[derive(Clone, Copy)]
pub struct Actor {
    pub animal: Animal,
    pub spot: usize,
    pub age: f32,
    stay: f32,
    /// 1 walks to the right, -1 to the left.
    pub facing: f32,
}

/// The words that float up from a hit.
#[derive(Clone, Copy)]
pub struct Note {
    pub animal: Animal,
    /// Points gained, negative for an animal to leave alone.
    pub points: i32,
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

pub struct Outcome {
    pub won: bool,
    pub score: u32,
    pub stars: u8,
    /// Which advice to give: 0 look first, 1 accuracy, 2 speed, 3 praise.
    pub advice: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub shots: u32,
    pub hits: u32,
    /// Shots at animals to leave alone.
    pub wrong: u32,
}

impl Stats {
    pub fn accuracy(&self) -> u32 {
        (self.hits * 100).checked_div(self.shots).unwrap_or(0)
    }
}

/// Positions are in view pixels, so a pen tablet and a mouse work the same.
#[derive(Clone, Copy)]
pub struct Input {
    pub pointer: (f32, f32),
    /// Where the button or pen tip went down.
    pub click: Option<(f32, f32)>,
    /// The button or pen tip is still down.
    pub held: bool,
    pub reload: bool,
    /// Keeps the view where it is, however the pointer moves.
    pub lock: bool,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            pointer: (VIEW_W as f32 / 2.0, VIEW_H as f32 / 2.0),
            click: None,
            held: false,
            reload: false,
            lock: false,
        }
    }
}

pub struct Hunt {
    pub stage: usize,
    pub background: Picture,
    pub spots: Vec<Spot>,
    /// Four frames per animal, in the order of `Animal::ALL`.
    pub pictures: Vec<Picture>,
    pub actors: Vec<Actor>,
    pub notes: Vec<Note>,
    /// Left edge of the view in the arena.
    camera: f32,
    /// Where the last shot went, in the arena.
    pub shot: (f32, f32),
    pub ammo: u32,
    /// The press that is held started on the scene, so it keeps firing.
    firing: bool,
    /// Seconds until a held button fires again.
    wait: f32,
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
            background: art::background(stage),
            spots: spots(stage, &art::props()),
            pictures: art::animals(),
            actors: Vec::new(),
            notes: Vec::new(),
            camera: (WORLD_W - VIEW_W) as f32 / 2.0,
            shot: (0.0, 0.0),
            ammo: CLIP,
            firing: false,
            wait: 0.0,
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

    pub fn camera(&self) -> i32 {
        self.camera.round() as i32
    }

    /// Eases the view towards the side the pointer is on. It never jumps, so a
    /// pen put down somewhere else still shoots at what is under it.
    fn look(&mut self, x: f32, dt: f32) {
        let across = (x / (VIEW_W - 1) as f32).clamp(0.0, 1.0);
        let target = across * (WORLD_W - VIEW_W) as f32;
        let gap = target - self.camera;
        // Standing still costs nothing to draw, so ignore a trembling hand.
        if gap.abs() > 4.0 || across == 0.0 || across == 1.0 {
            let most = 520.0 * dt;
            self.camera += (gap * (dt * 6.0).min(1.0)).clamp(-most, most);
        }
    }

    /// Centre of an animal's square now, in the arena.
    pub fn place(&self, a: &Actor) -> (f32, f32) {
        let s = &self.spots[a.spot];
        let out = (a.age / RISE)
            .min((a.stay + RISE * 2.0 - a.age) / RISE)
            .clamp(0.0, 1.0);
        let walk = a.facing * (a.age - RISE).max(0.0) * a.animal.pace();
        let x = s.hidden.0 + (s.shown.0 - s.hidden.0) * out + walk;
        let mut y = s.hidden.1 + (s.shown.1 - s.hidden.1) * out - s.size / 2.0;
        if a.animal.flies() {
            y -= (14.0 + (a.age * 7.0).sin() * 4.0) * out;
        }
        (x, y)
    }

    pub fn picture(&self, a: &Actor) -> &Picture {
        &self.pictures[a.animal as usize * 4 + (a.age * 7.0) as usize % 4]
    }

    /// Is the animal's picture solid at this arena pixel?
    fn covers(&self, a: &Actor, x: f32, y: f32) -> bool {
        let size = self.spots[a.spot].size;
        let (cx, cy) = self.place(a);
        let picture = self.picture(a);
        let k = picture.w as f32 / size;
        let mut u = (x - cx + size / 2.0) * k;
        if a.facing < 0.0 {
            u = picture.w as f32 - u;
        }
        let v = (y - cy + size / 2.0) * k;
        art::opaque(picture, u.floor() as i32, v.floor() as i32)
    }

    /// The animal that a shot at this pixel would reach; cover stops the shot.
    fn under(&self, x: f32, y: f32) -> Option<usize> {
        for (i, s) in self.spots.iter().enumerate().rev() {
            if art::opaque(&s.cover, x as i32 - s.left, y as i32 - s.top) {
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
        let seen = self.camera + 20.0..self.camera + VIEW_W as f32 - 20.0;
        let near: Vec<usize> = free
            .iter()
            .copied()
            .filter(|&i| seen.contains(&self.spots[i].shown.0))
            .collect();
        let from = if near.is_empty() || self.random() < 0.25 {
            free
        } else {
            near
        };
        let spot = from[self.pick(from.len())];
        let place = &PLACES[self.stage];
        let animal = if self.random() < 0.65 {
            place.venomous[self.pick(3)]
        } else {
            place.spared[self.pick(place.spared.len())]
        };
        let side = self.spots[spot].side;
        let facing = if side != 0.0 {
            side
        } else if self.random() < 0.5 {
            -1.0
        } else {
            1.0
        };
        // Later places and later seconds give less time.
        let stay = (2.4 - self.time / ROUND * 0.9) * (1.0 - self.stage as f32 * 0.06);
        self.actors.push(Actor {
            animal,
            spot,
            age: 0.0,
            stay,
            facing,
        });
    }

    fn shoot(&mut self, x: f32, y: f32) {
        self.ammo -= 1;
        self.flash = 0.1;
        self.stats.shots += 1;
        self.shot = (x, y);
        // The middle of the circle first, then just around it.
        let found = [(0.0, 0.0), (-3.0, 0.0), (3.0, 0.0), (0.0, -3.0), (0.0, 3.0)]
            .iter()
            .find_map(|&(dx, dy)| self.under(x + dx, y + dy));
        let Some(i) = found else { return };
        let actor = self.actors.swap_remove(i);
        let penalty = match actor.animal.kind() {
            Kind::Venomous => None,
            Kind::Protected => Some(PENALTY),
            Kind::Harmless => Some(HARMLESS_PENALTY),
        };
        let points = if let Some(lost) = penalty {
            self.stats.wrong += 1;
            self.score = self.score.saturating_sub(lost);
            -(lost as i32)
        } else {
            self.stats.hits += 1;
            let points = if actor.age < 0.9 { 150 } else { 100 };
            self.score += points;
            points as i32
        };
        self.notes.push(Note {
            animal: actor.animal,
            points,
            x,
            y,
            age: 0.0,
        });
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        if self.over {
            return;
        }
        self.time += dt;
        self.flash = (self.flash - dt).max(0.0);
        self.wait = (self.wait - dt).max(0.0);
        self.firing = input.click.is_some() || self.firing && input.held;
        if self.reloading > 0.0 {
            self.reloading = (self.reloading - dt).max(0.0);
            if self.reloading == 0.0 {
                self.ammo = CLIP;
            }
        } else if input.reload && self.ammo < CLIP {
            self.reloading = RELOAD;
        } else if self.ammo > 0 {
            // A new click fires at once; holding on fires at a steady pace.
            let again = (self.firing && self.wait == 0.0).then_some(input.pointer);
            if let Some((x, y)) = input.click.or(again) {
                self.wait = REPEAT;
                // Against the picture the player saw: before anything moves.
                self.shoot(x + self.camera() as f32, y);
            }
        }
        for n in &mut self.notes {
            n.age += dt;
        }
        self.notes.retain(|n| n.age < 1.0);
        for a in &mut self.actors {
            a.age += dt;
        }
        self.actors.retain(|a| a.age < a.stay + RISE * 2.0);
        if !input.lock {
            self.look(input.pointer.0, dt);
        }
        self.next -= dt;
        if self.next <= 0.0 {
            self.spawn();
            self.next = 1.0 - self.time / ROUND * 0.4;
        }
        self.over = self.time >= ROUND;
    }

    pub fn outcome(&self) -> Outcome {
        let s = &self.stats;
        let won = self.score >= 1000;
        let two = self.score >= 2500;
        let three = self.score >= 4000 && s.wrong <= 1;
        let stars = if won {
            1 + u8::from(two) + u8::from(three)
        } else {
            0
        };
        let advice = match () {
            _ if stars == 3 => 3,
            _ if s.wrong > 1 => 0,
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

    /// A pixel of the animal, in view pixels, that nothing hides.
    fn open_pixel(h: &Hunt, i: usize) -> Option<(f32, f32)> {
        let a = h.actors[i];
        let (cx, cy) = h.place(&a);
        let r = h.spots[a.spot].size as i32 / 2;
        let cam = h.camera() as f32;
        (-r..r)
            .flat_map(|y| (-r..r).map(move |x| (cx + x as f32 - cam, cy + y as f32)))
            .map(|(x, y)| (x.floor(), y.floor()))
            .filter(|&(x, y)| x >= 0.0 && y >= 0.0 && x < VIEW_W as f32 && y < VIEW_H as f32)
            .find(|&(x, y)| h.under(x + cam, y) == Some(i))
    }

    /// Plays a round, looking around the arena and shooting what `wants` says.
    fn play(stage: usize, wants: impl Fn(Animal) -> bool) -> Hunt {
        let mut h = Hunt::new(stage, 11);
        let mut pointer = (160.0, 100.0);
        while !h.over {
            let wanted: Vec<usize> = (0..h.actors.len())
                .filter(|&i| wants(h.actors[i].animal) && h.actors[i].age > RISE)
                .collect();
            let target = wanted.iter().find_map(|&i| open_pixel(&h, i));
            // Nothing in view: move the pointer towards one that is not.
            pointer = match (target, wanted.first()) {
                (Some(at), _) => at,
                (None, Some(&i)) => {
                    let x = h.place(&h.actors[i]).0;
                    let across = ((x - 160.0) / (WORLD_W - VIEW_W) as f32).clamp(0.0, 1.0);
                    (across * 319.0, 100.0)
                }
                _ => pointer,
            };
            let reload = h.ammo == 0;
            h.step(
                &Input {
                    pointer,
                    click: target.filter(|_| !reload),
                    reload,
                    ..Default::default()
                },
                DT,
            );
        }
        h
    }

    #[test]
    fn every_place_can_earn_three_stars() {
        for stage in 0..STAGES {
            let h = play(stage, |a| a.kind() == Kind::Venomous);
            let o = h.outcome();
            assert!(o.won && o.stars == 3, "stage {stage}: {}", o.score);
        }
    }

    #[test]
    fn animals_to_leave_alone_cost_points() {
        for stage in [0, 4] {
            let all = play(stage, |_| true);
            assert!(all.stats.wrong > 0);
            assert!(all.score < play(stage, |a| a.kind() == Kind::Venomous).score);
            assert_eq!(play(stage, |a| a.kind() != Kind::Venomous).score, 0);
        }
    }

    #[test]
    fn an_idle_player_fails() {
        let h = play(0, |_| false);
        assert!(!h.outcome().won && h.outcome().stars == 0);
    }

    #[test]
    fn places_keep_the_kinds_apart() {
        for p in &PLACES {
            assert!(p.venomous.iter().all(|a| a.kind() == Kind::Venomous));
            assert!(p.spared.iter().all(|a| a.kind() != Kind::Venomous));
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
                let x = h.spots[spot].shown.0;
                h.camera = (x - 160.0).clamp(0.0, (WORLD_W - VIEW_W) as f32);
                for &animal in place.venomous.iter().chain(place.spared) {
                    h.actors = vec![Actor {
                        animal,
                        spot,
                        age: 0.6,
                        stay: 2.0,
                        facing: 1.0,
                    }];
                    assert!(open_pixel(&h, 0).is_some(), "{stage} {animal:?} at {spot}");
                }
            }
        }
    }

    #[test]
    fn shore_animals_walk_both_ways() {
        let h = Hunt::new(3, 1);
        for facing in [-1.0, 1.0] {
            let at = |age| Actor {
                animal: Animal::Crab,
                spot: 0,
                age,
                stay: 2.0,
                facing,
            };
            let walked = h.place(&at(1.3)).0 - h.place(&at(0.3)).0;
            assert!((walked - facing * 36.0).abs() < 0.1, "{walked}");
        }
    }

    #[test]
    fn the_view_follows_the_pointer_without_jumping() {
        let mut h = Hunt::new(0, 1);
        let middle = h.camera();
        let at = |x| Input {
            pointer: (x, 100.0),
            ..Default::default()
        };
        h.step(&at(319.0), DT);
        assert!(h.camera() > middle && h.camera() <= middle + 18);
        for _ in 0..90 {
            h.step(&at(319.0), DT);
        }
        assert_eq!(h.camera(), WORLD_W - VIEW_W);
        for _ in 0..90 {
            h.step(&at(0.0), DT);
        }
        assert_eq!(h.camera(), 0);
    }

    #[test]
    fn a_shot_lands_where_the_pen_touches() {
        let mut h = Hunt::new(0, 1);
        let cam = h.camera() as f32;
        h.step(
            &Input {
                pointer: (10.0, 50.0),
                click: Some((10.0, 50.0)),
                ..Default::default()
            },
            DT,
        );
        assert_eq!(h.shot, (cam + 10.0, 50.0));
    }

    #[test]
    fn an_empty_gun_waits_for_a_reload() {
        let mut h = Hunt::new(0, 1);
        let click = Input {
            click: Some((5.0, 5.0)),
            ..Default::default()
        };
        for _ in 0..40 {
            h.step(&click, DT);
        }
        assert_eq!((h.stats.shots, h.ammo, h.reloading), (6, 0, 0.0));
        h.step(
            &Input {
                reload: true,
                ..Default::default()
            },
            DT,
        );
        for _ in 0..30 {
            h.step(&Input::default(), DT);
        }
        assert_eq!(h.ammo, CLIP);
    }

    #[test]
    fn holding_the_button_fires_two_shots_a_second() {
        let mut h = Hunt::new(0, 1);
        let held = Input {
            held: true,
            ..Default::default()
        };
        // A button held since a menu does nothing.
        h.step(&held, DT);
        assert_eq!(h.stats.shots, 0);
        h.step(
            &Input {
                click: Some(held.pointer),
                ..held
            },
            DT,
        );
        for _ in 0..60 {
            h.step(&held, DT);
        }
        // The click and then one every half second for two seconds.
        assert!((4..=5).contains(&h.stats.shots), "{}", h.stats.shots);
        h.step(&Input::default(), DT);
        let shots = h.stats.shots;
        for _ in 0..30 {
            h.step(&held, DT);
        }
        assert_eq!(h.stats.shots, shots);
    }

    #[test]
    fn a_locked_view_stays_put() {
        let mut h = Hunt::new(0, 1);
        let before = h.camera();
        for _ in 0..30 {
            h.step(
                &Input {
                    pointer: (319.0, 100.0),
                    lock: true,
                    ..Default::default()
                },
                DT,
            );
        }
        assert_eq!(h.camera(), before);
    }
}
