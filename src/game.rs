//! The world and the five missions. No X11 here, so it can be tested.

use crate::maps;

pub const MISSIONS: usize = 5;
/// The 3D view in frame pixels; the HUD sits below it.
pub const VIEW_W: i32 = 320;
pub const VIEW_H: i32 = 208;
/// Camera plane length for a view direction of length 1 (about 66 degrees).
pub const PLANE: f32 = 0.66;
/// Distance to the screen in pixels.
pub const FOCAL: f32 = (VIEW_W as f32 / 2.0) / PLANE;

const BODY: f32 = 0.2;
const MAX_PITCH: f32 = 90.0;
const AIM_TARGETS: u32 = 25;
const TRACK_DRONES: u32 = 8;
const KEY_DRONES: u32 = 20;
const WAVES: u32 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mission {
    Aim,
    Move,
    Track,
    Keys,
    Arena,
}

impl Mission {
    pub const ALL: [Mission; MISSIONS] = [
        Mission::Aim,
        Mission::Move,
        Mission::Track,
        Mission::Keys,
        Mission::Arena,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub run: bool,
    /// Mouse movement in pixels since the last step.
    pub dx: f32,
    pub dy: f32,
    pub click: bool,
    pub held: bool,
    pub reload: bool,
    pub interact: bool,
    pub weapon: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Target,
    Drone,
    RedDrone,
    BlueDrone,
    /// The walking soldier of the arena.
    Grunt,
    Orb,
    Kit,
    Beacon,
    Burst,
}

#[derive(Clone, Copy)]
pub struct Thing {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    /// Height of the centre: 0 is the floor, 1 the ceiling.
    pub z: f32,
    pub radius: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    pub health: i32,
    pub timer: f32,
    pub hurt: f32,
}

impl Thing {
    fn new(kind: Kind, x: f32, y: f32, z: f32) -> Self {
        let (radius, health) = match kind {
            Kind::Target => (0.17, 1),
            Kind::Drone => (0.32, 10),
            Kind::RedDrone => (0.34, 2),
            Kind::BlueDrone => (0.34, 4),
            Kind::Grunt => (0.42, 3),
            Kind::Orb => (0.09, 1),
            Kind::Kit => (0.16, 1),
            Kind::Beacon => (0.2, 1),
            Kind::Burst => (0.18, 0),
        };
        Self {
            kind,
            x,
            y,
            z,
            radius,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            health,
            timer: 0.0,
            hurt: 0.0,
        }
    }

    pub fn shootable(&self) -> bool {
        matches!(
            self.kind,
            Kind::Target | Kind::Drone | Kind::RedDrone | Kind::BlueDrone | Kind::Grunt
        )
    }
}

pub struct Weapon {
    pub ammo: u32,
    pub size: u32,
    pause: f32,
    automatic: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    pub shots: u32,
    pub hits: u32,
    pub bullseyes: u32,
    pub kills: u32,
    pub wrong: u32,
}

impl Stats {
    pub fn accuracy(&self) -> u32 {
        (self.hits * 100).checked_div(self.shots).unwrap_or(0)
    }
}

pub struct Outcome {
    pub won: bool,
    pub score: u32,
    pub stars: u8,
    /// Which advice to give: 0 accuracy, 1 speed, 2 wrong weapon, 3 dodge, 4 praise.
    pub advice: usize,
}

pub struct Game {
    pub mission: Mission,
    map: Vec<Vec<u8>>,
    pub x: f32,
    pub y: f32,
    /// View direction in radians; 0 is east, positive turns right (south).
    pub angle: f32,
    /// Horizon shift in pixels; positive looks up.
    pub pitch: f32,
    pub things: Vec<Thing>,
    pub weapons: [Weapon; 2],
    pub weapon: usize,
    cooldown: f32,
    pub reloading: f32,
    pub flash: f32,
    pub marker: f32,
    pub pain: f32,
    pub health: i32,
    pub time: f32,
    pub wave: u32,
    pub beacon: usize,
    beacons: Vec<(f32, f32)>,
    pub stats: Stats,
    spawned: u32,
    seed: u32,
    pub over: bool,
    won: bool,
}

impl Game {
    pub fn new(mission: Mission, seed: u32) -> Self {
        let rows = match mission {
            Mission::Move => maps::MAZE,
            Mission::Arena => maps::ARENA,
            _ => maps::RANGE,
        };
        let mut map: Vec<Vec<u8>> = rows.iter().map(|r| r.bytes().collect()).collect();
        let (mut x, mut y) = (1.5, 1.5);
        let mut beacons = vec![(0.0, 0.0); 8];
        let mut found = 0;
        for (j, row) in map.iter_mut().enumerate() {
            for (i, c) in row.iter_mut().enumerate() {
                let here = (i as f32 + 0.5, j as f32 + 0.5);
                match *c {
                    b'P' => (x, y) = here,
                    b'1'..=b'8' => {
                        beacons[(*c - b'1') as usize] = here;
                        found += 1;
                    }
                    _ => continue,
                }
                *c = b'.';
            }
        }
        beacons.truncate(found);
        let (size_a, size_b) = if mission == Mission::Keys {
            (6, 16)
        } else {
            (8, 30)
        };
        let mut game = Game {
            mission,
            map,
            x,
            y,
            angle: if mission == Mission::Move {
                0.0
            } else {
                -std::f32::consts::FRAC_PI_2
            },
            pitch: 0.0,
            things: Vec::new(),
            weapons: [
                Weapon {
                    ammo: size_a,
                    size: size_a,
                    pause: 0.22,
                    automatic: false,
                },
                Weapon {
                    ammo: size_b,
                    size: size_b,
                    pause: 0.1,
                    automatic: true,
                },
            ],
            weapon: usize::from(mission == Mission::Track),
            cooldown: 0.0,
            reloading: 0.0,
            flash: 0.0,
            marker: 0.0,
            pain: 0.0,
            health: 100,
            time: 0.0,
            wave: 0,
            beacon: 0,
            beacons,
            stats: Stats::default(),
            spawned: 0,
            seed: seed | 1,
            over: false,
            won: false,
        };
        match mission {
            Mission::Aim => game.spawn_target(),
            Mission::Track => game.spawn_drone(Kind::Drone),
            Mission::Keys => game.spawn_colored(),
            Mission::Arena => game.next_wave(),
            Mission::Move => game.place_beacon(),
        }
        game
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.random()
    }

    pub fn cell(&self, x: i32, y: i32) -> u8 {
        if y < 0 || x < 0 {
            return b'#';
        }
        self.map
            .get(y as usize)
            .and_then(|r| r.get(x as usize))
            .copied()
            .unwrap_or(b'#')
    }

    fn solid(&self, x: f32, y: f32) -> bool {
        self.cell(x.floor() as i32, y.floor() as i32) != b'.'
    }

    fn blocked(&self, x: f32, y: f32, r: f32) -> bool {
        self.solid(x - r, y - r)
            || self.solid(x + r, y - r)
            || self.solid(x - r, y + r)
            || self.solid(x + r, y + r)
    }

    /// Distance along (dx, dy) to the first wall, the wall kind, the side hit
    /// (true for a north or south face) and where on the face (0 to 1).
    /// With a direction of length 1 the distance is in map units.
    pub fn cast(&self, dx: f32, dy: f32) -> (f32, u8, bool, f32) {
        let (mut mx, mut my) = (self.x.floor() as i32, self.y.floor() as i32);
        let (tx, ty) = ((1.0 / dx).abs(), (1.0 / dy).abs());
        let (sx, mut nx) = if dx < 0.0 {
            (-1, (self.x - mx as f32) * tx)
        } else {
            (1, (mx as f32 + 1.0 - self.x) * tx)
        };
        let (sy, mut ny) = if dy < 0.0 {
            (-1, (self.y - my as f32) * ty)
        } else {
            (1, (my as f32 + 1.0 - self.y) * ty)
        };
        loop {
            let side = ny < nx;
            if side {
                ny += ty;
                my += sy;
            } else {
                nx += tx;
                mx += sx;
            }
            let c = self.cell(mx, my);
            if c != b'.' {
                let d = if side { ny - ty } else { nx - tx };
                let at = if side {
                    self.x + d * dx
                } else {
                    self.y + d * dy
                };
                return (d, c, side, at - at.floor());
            }
        }
    }

    /// Where a thing appears: screen x, screen y, radius in pixels and depth.
    pub fn project(&self, t: &Thing) -> Option<(f32, f32, f32, f32)> {
        let (sin, cos) = self.angle.sin_cos();
        let (rx, ry) = (t.x - self.x, t.y - self.y);
        let depth = rx * cos + ry * sin;
        if depth < 0.15 {
            return None;
        }
        let across = -rx * sin + ry * cos;
        let k = FOCAL / depth;
        let sx = VIEW_W as f32 / 2.0 + across * k;
        let sy = VIEW_H as f32 / 2.0 + self.pitch - (t.z - 0.5) * k;
        Some((sx, sy, t.radius * k, depth))
    }

    /// The nearest target under the crosshair, and whether it is a bullseye.
    pub fn aimed(&self) -> Option<(usize, bool)> {
        let (sin, cos) = self.angle.sin_cos();
        let wall = self.cast(cos, sin).0;
        let (cx, cy) = (VIEW_W as f32 / 2.0, VIEW_H as f32 / 2.0);
        self.things
            .iter()
            .enumerate()
            .filter(|(_, t)| t.shootable())
            .filter_map(|(i, t)| {
                let (sx, sy, r, depth) = self.project(t)?;
                // Sideways and upwards distance in radii.
                let (u, v) = ((cx - sx) / r.max(2.0), (cy - sy) / r.max(2.0));
                let (inside, bull) = if t.kind == Kind::Grunt {
                    let head = (u / 0.36).powi(2) + ((v + 0.55) / 0.34).powi(2) <= 1.0;
                    (
                        head || (u / 0.7).powi(2) + ((v - 0.2) / 0.8).powi(2) <= 1.0,
                        head,
                    )
                } else {
                    (u * u + v * v <= 1.0, u * u + v * v <= 0.1225)
                };
                (inside && depth < wall).then_some((i, bull, depth))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(i, bull, _)| (i, bull))
    }

    /// An open spot north of the player on the firing range.
    fn range_spot(&mut self) -> (f32, f32, f32) {
        let x = self.between(1.6, 11.4);
        let y = self.between(1.6, 7.0);
        let z = self.between(0.2, 0.8);
        (x, y, z)
    }

    fn spawn_target(&mut self) {
        let (x, y, z) = self.range_spot();
        self.things.push(Thing::new(Kind::Target, x, y, z));
        self.spawned += 1;
    }

    fn spawn_drone(&mut self, kind: Kind) {
        let (x, y, z) = self.range_spot();
        let mut t = Thing::new(kind, x, y, z);
        let speed = if self.mission == Mission::Track {
            1.6 + self.spawned as f32 * 0.15
        } else {
            0.7
        };
        let a = self.between(0.0, std::f32::consts::TAU);
        (t.vx, t.vy) = (a.cos() * speed, a.sin() * speed * 0.6);
        t.vz = self.between(-0.25, 0.25);
        self.things.push(t);
        self.spawned += 1;
    }

    fn spawn_colored(&mut self) {
        let kind = if self.random() < 0.5 {
            Kind::RedDrone
        } else {
            Kind::BlueDrone
        };
        self.spawn_drone(kind);
    }

    fn next_wave(&mut self) {
        self.wave += 1;
        let mut placed = 0;
        while placed < self.wave + 1 {
            let x = self.between(1.5, self.map[0].len() as f32 - 1.5);
            let y = self.between(1.5, self.map.len() as f32 - 1.5);
            let far = (x - self.x).powi(2) + (y - self.y).powi(2) > 20.0;
            if far && !self.blocked(x, y, 0.3) {
                let mut t = Thing::new(Kind::Grunt, x, y, 0.42);
                t.timer = self.between(1.0, 3.0);
                self.things.push(t);
                placed += 1;
            }
        }
    }

    fn place_beacon(&mut self) {
        if let Some(&(x, y)) = self.beacons.get(self.beacon) {
            self.things.push(Thing::new(Kind::Beacon, x, y, 0.3));
        }
    }

    /// The direction of the next beacon relative to the view, for the arrow.
    pub fn heading(&self) -> Option<f32> {
        if self.mission != Mission::Move {
            return None;
        }
        let &(x, y) = self.beacons.get(self.beacon)?;
        let a = (y - self.y).atan2(x - self.x) - self.angle;
        Some(a.sin().atan2(a.cos()))
    }

    pub fn progress(&self) -> (u32, u32) {
        match self.mission {
            Mission::Aim => (self.stats.kills, AIM_TARGETS),
            Mission::Move => (self.beacon as u32, self.beacons.len() as u32),
            Mission::Track => (self.stats.kills, TRACK_DRONES),
            Mission::Keys => (self.stats.kills, KEY_DRONES),
            Mission::Arena => (self.wave, WAVES),
        }
    }

    pub fn step(&mut self, input: &Input, dt: f32, sensitivity: u32) {
        if self.over {
            return;
        }
        self.time += dt;
        for v in [
            &mut self.cooldown,
            &mut self.flash,
            &mut self.marker,
            &mut self.pain,
        ] {
            *v = (*v - dt).max(0.0);
        }
        self.look(input, sensitivity);
        self.walk(input, dt);
        if input.interact {
            self.open_door();
        }
        self.handle_weapon(input, dt);
        self.move_things(dt);
        self.check_end();
    }

    fn look(&mut self, input: &Input, sensitivity: u32) {
        let k = sensitivity as f32 * 0.0004;
        self.angle = (self.angle + input.dx * k).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - input.dy * k * FOCAL).clamp(-MAX_PITCH, MAX_PITCH);
    }

    fn walk(&mut self, input: &Input, dt: f32) {
        let ahead = f32::from(u8::from(input.forward)) - f32::from(u8::from(input.back));
        let side = f32::from(u8::from(input.right)) - f32::from(u8::from(input.left));
        let length = (ahead * ahead + side * side).sqrt();
        if length == 0.0 {
            return;
        }
        let speed = if input.run { 3.6 } else { 2.2 } * dt / length;
        let (sin, cos) = self.angle.sin_cos();
        let dx = (cos * ahead - sin * side) * speed;
        let dy = (sin * ahead + cos * side) * speed;
        // One axis at a time, so a wall can be slid along.
        if !self.blocked(self.x + dx, self.y, BODY) {
            self.x += dx;
        }
        if !self.blocked(self.x, self.y + dy, BODY) {
            self.y += dy;
        }
    }

    fn open_door(&mut self) {
        let (sin, cos) = self.angle.sin_cos();
        for reach in [0.5, 1.0, 1.4] {
            let (x, y) = (
                (self.x + cos * reach) as usize,
                (self.y + sin * reach) as usize,
            );
            if self.cell(x as i32, y as i32) == b'D' {
                self.map[y][x] = b'.';
                return;
            }
        }
    }

    fn handle_weapon(&mut self, input: &Input, dt: f32) {
        if self.mission == Mission::Move {
            return;
        }
        if let Some(w) = input.weapon.filter(|&w| w < 2 && w != self.weapon) {
            self.weapon = w;
            self.reloading = 0.0;
            self.cooldown = 0.15;
        }
        let w = self.weapon;
        if self.reloading > 0.0 {
            self.reloading = (self.reloading - dt).max(0.0);
            if self.reloading == 0.0 {
                self.weapons[w].ammo = self.weapons[w].size;
            }
            return;
        }
        let empty = self.weapons[w].ammo == 0;
        if input.reload && self.weapons[w].ammo < self.weapons[w].size || empty && input.click {
            self.reloading = 1.0;
            return;
        }
        let trigger = input.click || input.held && self.weapons[w].automatic;
        if trigger && !empty && self.cooldown == 0.0 {
            self.fire();
        }
    }

    fn fire(&mut self) {
        let w = self.weapon;
        self.weapons[w].ammo -= 1;
        self.cooldown = self.weapons[w].pause;
        self.flash = 0.07;
        self.stats.shots += 1;
        let Some((i, bull)) = self.aimed() else {
            return;
        };
        let kind = self.things[i].kind;
        if (kind == Kind::RedDrone && w != 0) || (kind == Kind::BlueDrone && w != 1) {
            self.stats.wrong += 1;
            return;
        }
        self.stats.hits += 1;
        self.stats.bullseyes += u32::from(bull);
        self.marker = 0.12;
        let t = &mut self.things[i];
        t.health -= if bull && kind == Kind::Grunt { 2 } else { 1 };
        t.hurt = 0.08;
        if t.health > 0 {
            return;
        }
        let (x, y, z) = (t.x, t.y, t.z);
        self.things.swap_remove(i);
        let mut burst = Thing::new(Kind::Burst, x, y, z);
        burst.timer = 0.2;
        self.things.push(burst);
        self.stats.kills += 1;
        match self.mission {
            Mission::Aim if self.spawned < AIM_TARGETS => self.spawn_target(),
            Mission::Track if self.spawned < TRACK_DRONES => self.spawn_drone(Kind::Drone),
            Mission::Keys if self.spawned < KEY_DRONES => self.spawn_colored(),
            Mission::Arena if self.stats.kills.is_multiple_of(4) => {
                self.things.push(Thing::new(Kind::Kit, x, y, 0.15));
            }
            _ => {}
        }
    }

    fn move_things(&mut self, dt: f32) {
        let (px, py) = (self.x, self.y);
        let mut orbs = Vec::new();
        let mut taken = false;
        let mut i = 0;
        while i < self.things.len() {
            let mut t = self.things[i];
            t.hurt = (t.hurt - dt).max(0.0);
            let (dx, dy) = (px - t.x, py - t.y);
            let far = (dx * dx + dy * dy).sqrt().max(0.01);
            let mut keep = true;
            match t.kind {
                Kind::Grunt => {
                    // Come closer, circle, and shoot now and then.
                    let (ux, uy) = (dx / far, dy / far);
                    // Nothing in the way, seen from the player.
                    let sees = self.cast(-ux, -uy).0 > far;
                    let near = if far > 3.0 || !sees { 0.9 } else { 0.0 };
                    let turn = if i % 2 == 0 { 0.6 } else { -0.6 };
                    let (mx, my) = ((ux * near - uy * turn) * dt, (uy * near + ux * turn) * dt);
                    if !self.blocked(t.x + mx, t.y, t.radius) {
                        t.x += mx;
                    }
                    if !self.blocked(t.x, t.y + my, t.radius) {
                        t.y += my;
                    }
                    t.timer -= dt;
                    if t.timer <= 0.0 && sees {
                        t.timer = self.between(2.5, 4.0);
                        let mut orb = Thing::new(Kind::Orb, t.x, t.y, 0.42);
                        (orb.vx, orb.vy) = (ux * 3.0, uy * 3.0);
                        orbs.push(orb);
                    }
                }
                Kind::Drone | Kind::RedDrone | Kind::BlueDrone => {
                    // Bounce inside the far part of the range.
                    t.x += t.vx * dt;
                    t.y += t.vy * dt;
                    t.z += t.vz * dt;
                    if !(1.5..=11.5).contains(&t.x) {
                        t.vx = -t.vx;
                        t.x = t.x.clamp(1.5, 11.5);
                    }
                    if !(1.5..=7.5).contains(&t.y) {
                        t.vy = -t.vy;
                        t.y = t.y.clamp(1.5, 7.5);
                    }
                    if !(0.2..=0.8).contains(&t.z) {
                        t.vz = -t.vz;
                        t.z = t.z.clamp(0.2, 0.8);
                    }
                }
                Kind::Orb => {
                    t.x += t.vx * dt;
                    t.y += t.vy * dt;
                    keep = !self.solid(t.x, t.y);
                    if far < 0.3 {
                        self.health -= 10;
                        self.pain = 0.25;
                        keep = false;
                    }
                }
                Kind::Kit => {
                    if far < 0.45 && self.health < 100 {
                        self.health = (self.health + 30).min(100);
                        keep = false;
                    }
                }
                Kind::Beacon => {
                    if far < 0.45 {
                        keep = false;
                        taken = true;
                    }
                }
                Kind::Burst => {
                    t.timer -= dt;
                    keep = t.timer > 0.0;
                }
                Kind::Target => {}
            }
            if keep {
                self.things[i] = t;
                i += 1;
            } else {
                self.things.swap_remove(i);
            }
        }
        self.things.extend(orbs);
        if taken {
            self.beacon += 1;
            self.place_beacon();
        }
    }

    fn check_end(&mut self) {
        let (done, all) = self.progress();
        let cleared = !self.things.iter().any(Thing::shootable);
        self.won = match self.mission {
            Mission::Arena => cleared && done == all,
            _ => done == all,
        };
        if self.mission == Mission::Arena && cleared && !self.won {
            self.next_wave();
        }
        self.health = self.health.max(0);
        self.over = self.won || self.health == 0;
        if self.over {
            self.pain = 0.0;
        }
    }

    pub fn outcome(&self) -> Outcome {
        let s = &self.stats;
        let acc = s.accuracy();
        // A time bonus that runs out after `par` seconds.
        let bonus = |par: f32, per_second: f32| ((par - self.time).max(0.0) * per_second) as u32;
        let score = match self.mission {
            Mission::Aim => s.kills * 100 + s.bullseyes * 50 + bonus(120.0, 40.0) + acc * 10,
            Mission::Move => {
                self.beacon as u32 * 100 + if self.won { bonus(240.0, 20.0) } else { 0 }
            }
            Mission::Track => s.kills * 200 + bonus(120.0, 30.0) + acc * 20,
            Mission::Keys => {
                (s.kills * 150 + bonus(150.0, 30.0) + acc * 10).saturating_sub(s.wrong * 50)
            }
            Mission::Arena => s.kills * 150 + acc * 10 + self.health as u32 * 10,
        };
        let stars = if !self.won {
            0
        } else {
            let (two, three) = match self.mission {
                Mission::Aim => (
                    (self.time < 75.0 && acc >= 60),
                    (self.time < 45.0 && acc >= 80),
                ),
                Mission::Move => (self.time < 120.0, self.time < 75.0),
                Mission::Track => (
                    (self.time < 80.0 && acc >= 40),
                    (self.time < 50.0 && acc >= 60),
                ),
                Mission::Keys => (
                    (self.time < 100.0 && s.wrong <= 8),
                    (self.time < 70.0 && s.wrong <= 2),
                ),
                Mission::Arena => (self.health >= 35, self.health >= 70),
            };
            1 + u8::from(two) + u8::from(three)
        };
        let advice = match self.mission {
            _ if stars == 3 => 4,
            Mission::Keys if s.wrong > 2 => 2,
            Mission::Arena => 3,
            Mission::Move => 1,
            _ if acc < 70 => 0,
            _ => 1,
        };
        Outcome {
            won: self.won,
            score,
            stars,
            advice,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    /// Turns and tilts so that the crosshair is on a thing.
    fn aim_at(g: &mut Game, i: usize) {
        let t = g.things[i];
        g.angle = (t.y - g.y).atan2(t.x - g.x);
        g.pitch = 0.0;
        let (_, sy, _, _) = g.project(&t).unwrap();
        g.pitch = VIEW_H as f32 / 2.0 - sy;
    }

    #[test]
    fn maps_are_closed_rectangles_and_beacons_are_reachable() {
        for map in [maps::RANGE, maps::MAZE, maps::ARENA] {
            let w = map[0].len();
            assert!(map.iter().all(|r| r.len() == w));
            assert!(map[0]
                .bytes()
                .chain(map[map.len() - 1].bytes())
                .all(|c| c != b'.'));
            assert!(map.iter().all(|r| !r.starts_with('.') && !r.ends_with('.')));
        }
        let g = Game::new(Mission::Move, 1);
        assert_eq!(g.beacons.len(), 8);
        let mut seen = vec![(g.x as i32, g.y as i32)];
        let mut n = 0;
        while n < seen.len() {
            let (x, y) = seen[n];
            for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if matches!(g.cell(next.0, next.1), b'.' | b'D') && !seen.contains(&next) {
                    seen.push(next);
                }
            }
            n += 1;
        }
        for &(x, y) in &g.beacons {
            assert!(
                seen.contains(&(x as i32, y as i32)),
                "beacon at {x},{y} is walled in"
            );
        }
    }

    #[test]
    fn mouse_turns_and_tilts() {
        let mut g = Game::new(Mission::Aim, 1);
        let before = g.angle;
        g.step(
            &Input {
                dx: 100.0,
                dy: -50.0,
                ..Default::default()
            },
            DT,
            10,
        );
        assert!(g.angle > before && g.pitch > 0.0);
        g.step(
            &Input {
                dy: -1e6,
                ..Default::default()
            },
            DT,
            10,
        );
        assert_eq!(g.pitch, MAX_PITCH);
    }

    #[test]
    fn walls_stop_the_player() {
        let mut g = Game::new(Mission::Aim, 1);
        for _ in 0..600 {
            g.step(
                &Input {
                    back: true,
                    run: true,
                    ..Default::default()
                },
                DT,
                8,
            );
        }
        assert!(g.y < 11.0 - BODY);
    }

    #[test]
    fn aiming_missions_can_be_won() {
        for mission in [Mission::Aim, Mission::Track, Mission::Keys] {
            let mut g = Game::new(mission, 7);
            for _ in 0..20_000 {
                if g.over {
                    break;
                }
                let Some(i) = g.things.iter().position(Thing::shootable) else {
                    break;
                };
                aim_at(&mut g, i);
                let weapon = match g.things[i].kind {
                    Kind::RedDrone => Some(0),
                    Kind::BlueDrone => Some(1),
                    _ => None,
                };
                let reload = g.weapons[g.weapon].ammo == 0;
                let click = g.cooldown <= DT && g.reloading == 0.0;
                // A step of no length keeps moving drones under the crosshair.
                g.step(
                    &Input {
                        weapon,
                        reload,
                        ..Default::default()
                    },
                    DT,
                    8,
                );
                if let Some(i) = g.things.iter().position(Thing::shootable) {
                    aim_at(&mut g, i);
                }
                g.step(
                    &Input {
                        click,
                        held: true,
                        ..Default::default()
                    },
                    0.001,
                    8,
                );
            }
            let o = g.outcome();
            assert!(
                o.won && o.stars >= 1 && o.score > 0,
                "{mission:?} {:?}",
                g.stats
            );
        }
    }

    #[test]
    fn a_shot_in_the_head_counts_double() {
        let mut g = Game::new(Mission::Arena, 5);
        let mut t = Thing::new(Kind::Grunt, g.x, g.y - 2.0, 0.42);
        t.timer = 9.0;
        g.things = vec![t];
        aim_at(&mut g, 0);
        g.fire();
        assert_eq!((g.things[0].health, g.stats.bullseyes), (2, 0));
        g.pitch += 0.55 * g.project(&t).unwrap().2;
        g.fire();
        assert_eq!(g.stats.bullseyes, 1);
        assert!(!g.things.iter().any(Thing::shootable));
    }

    #[test]
    fn the_wrong_weapon_does_no_damage() {
        let mut g = Game::new(Mission::Keys, 3);
        let wrong = if g.things[0].kind == Kind::RedDrone {
            1
        } else {
            0
        };
        g.weapon = wrong;
        let health = g.things[0].health;
        aim_at(&mut g, 0);
        g.fire();
        assert_eq!((g.things[0].health, g.stats.wrong), (health, 1));
    }

    #[test]
    fn doors_open_with_the_key() {
        let mut g = Game::new(Mission::Move, 1);
        (g.x, g.y, g.angle) = (4.5, 7.5, std::f32::consts::FRAC_PI_2);
        assert_eq!(g.cell(4, 8), b'D');
        g.step(
            &Input {
                interact: true,
                ..Default::default()
            },
            DT,
            8,
        );
        assert_eq!(g.cell(4, 8), b'.');
    }

    #[test]
    fn collecting_every_beacon_wins() {
        let mut g = Game::new(Mission::Move, 1);
        while let Some(&(x, y)) = g.beacons.get(g.beacon) {
            (g.x, g.y) = (x, y);
            g.step(&Input::default(), DT, 8);
        }
        assert!(g.over && g.outcome().won);
    }

    #[test]
    fn an_idle_player_loses_the_arena() {
        let mut g = Game::new(Mission::Arena, 5);
        for _ in 0..30 * 180 {
            g.step(&Input::default(), DT, 8);
        }
        assert!(g.over && !g.outcome().won && g.health == 0);
    }
}
