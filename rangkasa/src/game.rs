//! One sector: waves of enemies from the right, then a boss.

use crate::shop::Loadout;
use crate::sound::Sfx;

pub const TOP: f32 = 14.0;
pub const BOTTOM: f32 = 236.0;
const RIGHT: f32 = 320.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Scout,
    Manta,
    Gunner,
    Charger,
    Rock,
    Boss,
}

pub struct Enemy {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max: f32,
    pub r: f32,
    pub age: f32,
    /// Where it flies around.
    home: f32,
    vx: f32,
    vy: f32,
    cooldown: f32,
    pub slow: f32,
    pub flash: f32,
    /// Seconds since it last fired.
    pub fired: f32,
    id: u32,
}

pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub damage: f32,
    /// How many more enemies it may hit.
    pub hits: u8,
    pub missile: bool,
    pub laser: bool,
    /// The enemy last hit, so a piercing shot counts it once.
    last: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drop {
    Coin,
    Repair,
    Bomb,
    Shield,
}

pub struct Pickup {
    pub drop: Drop,
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

pub struct Blast {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub age: f32,
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    /// Keyboard direction, each -1, 0 or 1.
    pub dx: f32,
    pub dy: f32,
    /// Where the pen or mouse wants the ship to be.
    pub target: Option<(f32, f32)>,
    pub fire: bool,
    pub bomb: bool,
}

pub struct Game {
    pub loadout: Loadout,
    pub sector: u32,
    pub x: f32,
    pub y: f32,
    pub tilt: f32,
    /// Flying forward.
    pub boost: bool,
    pub hull: f32,
    pub shield: f32,
    pub bombs: u8,
    pub score: u32,
    pub credits: u32,
    pub kills: u32,
    pub time: f32,
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Bullet>,
    pub orbs: Vec<Bullet>,
    pub pickups: Vec<Pickup>,
    pub blasts: Vec<Blast>,
    /// Sounds of this step.
    pub sounds: Vec<Sfx>,
    /// Waves still to come before the boss.
    pub waves: u32,
    pub warning: f32,
    pub flash: f32,
    /// Seconds since the boss fell or the ship was lost.
    pub ending: f32,
    pub won: bool,
    boss_sent: bool,
    next_wave: f32,
    cooldown: f32,
    drone_cooldown: f32,
    safe: f32,
    since_hit: f32,
    seed: u32,
    ids: u32,
}

/// How much harder a sector is than the first.
fn scale(sector: u32) -> f32 {
    1.0 + 0.4 * (sector - 1) as f32
}

impl Game {
    pub fn new(loadout: Loadout, sector: u32, seed: u32) -> Self {
        Self {
            loadout,
            sector: sector.max(1),
            x: 40.0,
            y: 120.0,
            tilt: 0.0,
            boost: false,
            hull: loadout.hull,
            shield: loadout.shield,
            bombs: loadout.bombs,
            score: 0,
            credits: 0,
            kills: 0,
            time: 0.0,
            enemies: Vec::new(),
            shots: Vec::new(),
            orbs: Vec::new(),
            pickups: Vec::new(),
            blasts: Vec::new(),
            sounds: Vec::new(),
            waves: (9 + sector).min(18),
            warning: 0.0,
            flash: 0.0,
            ending: 0.0,
            won: false,
            boss_sent: false,
            next_wave: 1.0,
            cooldown: 0.0,
            drone_cooldown: 0.0,
            safe: 0.0,
            since_hit: 9.0,
            seed: seed | 1,
            ids: 0,
        }
    }

    pub fn over(&self) -> bool {
        self.ending > 1.6
    }

    pub fn boss(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.kind == Kind::Boss)
    }

    /// Blinking after a hit, when nothing can hurt.
    pub fn safe(&self) -> bool {
        self.safe > 0.0
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + self.random() * (b - a)
    }

    fn add(&mut self, kind: Kind, x: f32, y: f32) {
        let (hp, r, vx) = match kind {
            Kind::Scout => (10.0, 8.0, -70.0),
            Kind::Manta => (20.0, 10.0, -55.0),
            Kind::Gunner => (45.0, 11.0, -45.0),
            Kind::Charger => (25.0, 9.0, -60.0),
            Kind::Rock => (60.0, 13.0, -38.0),
            Kind::Boss => (900.0, 30.0, -30.0),
        };
        let hp = hp * scale(self.sector);
        self.ids += 1;
        let cooldown = self.between(0.8, 2.0);
        let vy = self.between(-12.0, 12.0);
        self.enemies.push(Enemy {
            kind,
            x,
            y,
            hp,
            max: hp,
            r,
            age: 0.0,
            home: y,
            vx,
            vy,
            cooldown,
            slow: 0.0,
            flash: 0.0,
            fired: 9.0,
            id: self.ids,
        });
    }

    fn wave(&mut self) {
        // New kinds join as the sector goes on.
        let sent = (9 + self.sector).min(18) - self.waves;
        let kinds = (2 + sent / 2 + self.sector / 2).min(5);
        let pick = (self.random() * kinds as f32) as u32;
        let y = self.between(TOP + 40.0, BOTTOM - 40.0);
        match pick {
            0 => {
                for i in 0..5 {
                    self.add(Kind::Scout, RIGHT + 12.0 + i as f32 * 22.0, y);
                }
            }
            1 => {
                for i in 0..4 {
                    self.add(Kind::Manta, RIGHT + 14.0 + i as f32 * 30.0, y);
                }
            }
            2 => {
                self.add(Kind::Gunner, RIGHT + 14.0, y - 30.0);
                self.add(Kind::Gunner, RIGHT + 34.0, y + 30.0);
            }
            3 => {
                for i in 0..3 {
                    let y = self.between(TOP + 12.0, BOTTOM - 12.0);
                    self.add(Kind::Charger, RIGHT + 14.0 + i as f32 * 36.0, y);
                }
            }
            _ => {
                for i in 0..3 {
                    let y = self.between(TOP + 16.0, BOTTOM - 16.0);
                    self.add(Kind::Rock, RIGHT + 16.0 + i as f32 * 40.0, y);
                }
            }
        }
    }

    fn aimed(&mut self, x: f32, y: f32, spread: f32, speed: f32) {
        let angle = (self.y - y).atan2(self.x - x) + spread;
        self.orb(x, y, angle, speed);
    }

    fn orb(&mut self, x: f32, y: f32, angle: f32, speed: f32) {
        self.orbs.push(Bullet {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            damage: 9.0 + 2.0 * self.sector.min(10) as f32,
            hits: 1,
            missile: false,
            laser: false,
            last: 0,
        });
    }

    fn shot(&mut self, x: f32, y: f32, angle: f32, speed: f32, damage: f32, missile: bool) {
        let ammo = self.loadout.ammo;
        let laser = !missile && self.loadout.weapon == 2;
        self.shots.push(Bullet {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            damage,
            hits: if ammo == 1 { 3 } else { 1 },
            missile,
            laser,
            last: 0,
        });
    }

    fn fire(&mut self) {
        self.sounds.push(Sfx::Shot);
        let (x, y) = (self.x + 14.0, self.y);
        let power = f32::from(self.loadout.power);
        match self.loadout.weapon {
            0 => {
                // One stream, two from level 3, three at level 5.
                let lanes: &[f32] = match self.loadout.power {
                    1 | 2 => &[0.0],
                    3 | 4 => &[-4.0, 4.0],
                    _ => &[-6.0, 0.0, 6.0],
                };
                for &lane in lanes {
                    self.shot(x, y + lane, 0.0, 260.0, 7.0 + power, false);
                }
                self.cooldown = 0.2 - 0.012 * power;
            }
            1 => {
                let n = 3 + i32::from(self.loadout.power) / 2 * 2;
                for i in 0..n {
                    let angle = (i - n / 2) as f32 * 0.14;
                    self.shot(x, y, angle, 230.0, 5.0 + 0.8 * power, false);
                }
                self.cooldown = 0.3 - 0.01 * power;
            }
            2 => {
                self.shot(x + 6.0, y, 0.0, 420.0, 6.0 + 2.2 * power, false);
                self.cooldown = 0.09;
            }
            _ => {
                let n = 1 + i32::from(self.loadout.power) / 2;
                for i in 0..n {
                    let angle = (i as f32 - (n - 1) as f32 / 2.0) * 0.6;
                    self.shot(x, y, angle, 190.0, 14.0 + 3.0 * power, true);
                }
                self.cooldown = 0.45 - 0.02 * power;
            }
        }
    }

    /// Where the wingmen fly.
    pub fn drone_at(&self, i: u8) -> (f32, f32) {
        let side = if i == 0 { -1.0 } else { 1.0 };
        (
            self.x - 8.0,
            self.y + side * (20.0 + (self.time * 3.0).sin() * 3.0),
        )
    }

    fn hurt(&mut self, damage: f32) {
        if self.safe > 0.0 || self.ending > 0.0 {
            return;
        }
        self.sounds.push(Sfx::Hit);
        let absorbed = damage.min(self.shield);
        self.shield -= absorbed;
        self.hull -= damage - absorbed;
        self.since_hit = 0.0;
        self.safe = 0.9;
        self.flash = if damage > absorbed { 0.25 } else { 0.0 };
        if self.hull <= 0.0 {
            self.hull = 0.0;
            self.blast(self.x, self.y, 26.0);
            self.sounds.push(Sfx::BigBoom);
            self.ending = 0.001;
        }
    }

    fn blast(&mut self, x: f32, y: f32, r: f32) {
        self.blasts.push(Blast { x, y, r, age: 0.0 });
    }

    fn drop_at(&mut self, drop: Drop, x: f32, y: f32) {
        self.pickups.push(Pickup {
            drop,
            x,
            y,
            age: 0.0,
        });
    }

    fn killed(&mut self, e: Enemy) {
        self.kills += 1;
        let (score, coins) = match e.kind {
            Kind::Scout => (50, 1),
            Kind::Manta => (80, 1),
            Kind::Gunner => (150, 3),
            Kind::Charger => (120, 2),
            Kind::Rock => (100, 2),
            Kind::Boss => (3000, 30),
        };
        self.score += score * self.sector;
        self.blast(e.x, e.y, e.r * 1.6);
        self.sounds.push(if e.kind == Kind::Boss {
            Sfx::BigBoom
        } else {
            Sfx::Boom
        });
        for i in 0..coins {
            let spread = if i == 0 { 0.0 } else { e.r + 6.0 };
            let (dx, dy) = (self.between(-spread, spread), self.between(-spread, spread));
            let y = (e.y + dy).clamp(TOP + 4.0, BOTTOM - 4.0);
            self.drop_at(Drop::Coin, (e.x + dx).min(RIGHT - 8.0), y);
        }
        if e.kind == Kind::Boss {
            self.ending = 0.001;
            self.won = true;
            self.orbs.clear();
        } else {
            let luck = self.random();
            let extra = match () {
                _ if luck < 0.025 => Some(Drop::Repair),
                _ if luck < 0.037 => Some(Drop::Bomb),
                _ if luck < 0.055 && self.loadout.shield > 0.0 => Some(Drop::Shield),
                _ => None,
            };
            if let Some(drop) = extra {
                self.drop_at(drop, e.x, e.y);
            }
        }
    }

    fn bomb(&mut self) {
        self.bombs -= 1;
        self.sounds.push(Sfx::Bomb);
        self.orbs.clear();
        self.flash = 0.2;
        for e in &mut self.enemies {
            e.hp -= if e.kind == Kind::Boss { 150.0 } else { 120.0 };
            e.flash = 0.2;
        }
        self.sweep();
    }

    /// Takes out the enemies that ran out of hit points.
    fn sweep(&mut self) {
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].hp <= 0.0 {
                let e = self.enemies.swap_remove(i);
                self.killed(e);
            } else {
                i += 1;
            }
        }
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.sounds.clear();
        self.time += dt;
        self.flash = (self.flash - dt).max(0.0);
        for b in &mut self.blasts {
            b.age += dt;
        }
        self.blasts.retain(|b| b.age < 0.4);
        if self.ending > 0.0 {
            self.ending += dt;
            // After a win the coins still fly to the ship.
            if self.won {
                self.collect(dt, 400.0);
            }
            return;
        }
        self.safe = (self.safe - dt).max(0.0);
        self.since_hit += dt;
        if self.since_hit > 2.5 {
            self.shield = (self.shield + self.loadout.recharge * dt).min(self.loadout.shield);
        }
        self.fly(input, dt);

        self.cooldown -= dt;
        if input.fire && self.cooldown <= 0.0 {
            self.fire();
        }
        self.drone_cooldown -= dt;
        if input.fire && self.drone_cooldown <= 0.0 {
            for i in 0..self.loadout.drones {
                let (x, y) = self.drone_at(i);
                self.shot(x + 5.0, y, 0.0, 240.0, 6.0, false);
                if let Some(s) = self.shots.last_mut() {
                    s.laser = false;
                }
            }
            self.drone_cooldown = 0.35;
        }
        if input.bomb && self.bombs > 0 {
            self.bomb();
        }

        self.spawn(dt);
        self.move_enemies(dt);
        self.move_shots(dt);
        self.collide();
        self.collect(dt, self.loadout.magnet);
    }

    fn fly(&mut self, input: &Input, dt: f32) {
        let step = self.loadout.speed * dt;
        let (mut mx, mut my) = (input.dx * step, input.dy * step);
        if input.dx == 0.0 && input.dy == 0.0 {
            if let Some((tx, ty)) = input.target {
                let (dx, dy) = (tx - self.x, ty - self.y);
                let far = (dx * dx + dy * dy).sqrt();
                if far > 0.5 {
                    let k = (step / far).min(1.0);
                    (mx, my) = (dx * k, dy * k);
                }
            }
        }
        self.x = (self.x + mx).clamp(14.0, RIGHT - 70.0);
        self.y = (self.y + my).clamp(TOP + 8.0, BOTTOM - 8.0);
        self.boost = mx > 0.3;
        self.tilt = if my < -0.3 {
            -1.0
        } else if my > 0.3 {
            1.0
        } else {
            0.0
        };
    }

    fn spawn(&mut self, dt: f32) {
        self.next_wave -= dt;
        if self.waves > 0 {
            if self.next_wave <= 0.0 {
                self.wave();
                self.waves -= 1;
                self.next_wave = (3.6 - 0.2 * self.sector as f32).max(2.2);
            }
        } else if !self.boss_sent && self.enemies.is_empty() {
            if self.warning == 0.0 {
                self.warning = 2.5;
                self.sounds.push(Sfx::Alarm);
            }
            self.warning -= dt;
            if self.warning <= 0.0 {
                self.warning = 0.0;
                self.boss_sent = true;
                self.add(Kind::Boss, RIGHT + 40.0, 125.0);
            }
        }
    }

    fn move_enemies(&mut self, dt: f32) {
        let mut fire = Vec::new();
        let (px, py, sector) = (self.x, self.y, self.sector as f32);
        for e in &mut self.enemies {
            e.slow = (e.slow - dt).max(0.0);
            e.flash = (e.flash - dt).max(0.0);
            let dt = if e.slow > 0.0 { dt * 0.5 } else { dt };
            e.age += dt;
            e.fired += dt;
            e.cooldown -= dt;
            match e.kind {
                Kind::Scout => e.x += e.vx * dt,
                Kind::Manta => {
                    e.x += e.vx * dt;
                    e.y = e.home + (e.age * 2.6).sin() * 34.0;
                }
                Kind::Gunner => {
                    // Comes in, shoots for a while, then leaves.
                    if e.x > 250.0 || e.age > 9.0 {
                        e.x += e.vx * dt;
                    }
                    if e.cooldown <= 0.0 && e.x < RIGHT {
                        fire.push((e.id, e.x - 10.0, e.y));
                        e.fired = 0.0;
                        e.cooldown = (2.2 - 0.1 * sector).max(1.2);
                    }
                }
                Kind::Charger => {
                    // Turns to the ship until it is close, then keeps going.
                    if e.x - px > 90.0 && e.x < RIGHT {
                        let aim = (py - e.y).clamp(-60.0, 60.0);
                        e.vy += (aim - e.vy) * (dt * 3.0).min(1.0);
                        e.vx = (e.vx - 90.0 * dt).max(-150.0);
                    }
                    e.x += e.vx * dt;
                    e.y += e.vy * dt;
                }
                Kind::Rock => {
                    e.x += e.vx * dt;
                    e.y += e.vy * dt;
                    if !(TOP + e.r..=BOTTOM - e.r).contains(&e.y) {
                        e.vy = -e.vy;
                        e.y = e.y.clamp(TOP + e.r, BOTTOM - e.r);
                    }
                }
                Kind::Boss => {
                    if e.x > 262.0 {
                        e.x += e.vx * dt;
                    } else {
                        e.y = 125.0 + (e.age * 0.7).sin() * 70.0;
                        if e.cooldown <= 0.0 {
                            fire.push((e.id, e.x - 24.0, e.y));
                            e.cooldown = (1.6 - 0.08 * sector).max(0.9);
                        }
                    }
                }
            }
        }
        self.enemies
            .retain(|e| e.x > -30.0 && e.y > -30.0 && e.y < 270.0);
        for (id, x, y) in fire {
            let Some(e) = self.enemies.iter().find(|e| e.id == id) else {
                continue;
            };
            let speed = (75.0 + 6.0 * self.sector as f32).min(125.0);
            if e.kind != Kind::Boss {
                self.aimed(x, y, 0.0, speed);
                continue;
            }
            // The boss takes turns: a fan, a ring, and drones below half health.
            let (turn, hurt) = ((e.age / 4.0) as u32 % 3, e.hp < e.max / 2.0);
            match turn {
                0 => {
                    for i in -2..=2 {
                        self.aimed(x, y, i as f32 * 0.22, speed);
                    }
                }
                1 => {
                    let shift = self.random();
                    for i in 0..12 {
                        let angle = (i as f32 + shift) * std::f32::consts::TAU / 12.0;
                        self.orb(x + 20.0, y, angle, speed * 0.75);
                    }
                }
                _ => {
                    self.aimed(x, y, 0.0, speed * 1.3);
                    if hurt {
                        self.add(Kind::Scout, x, (y - 30.0).max(TOP + 10.0));
                        self.add(Kind::Scout, x, (y + 30.0).min(BOTTOM - 10.0));
                    }
                }
            }
        }
    }

    fn move_shots(&mut self, dt: f32) {
        for s in &mut self.shots {
            if s.missile {
                let near = self
                    .enemies
                    .iter()
                    .filter(|e| e.x > s.x && e.x < RIGHT)
                    .min_by(|a, b| {
                        let d = |e: &Enemy| (e.x - s.x).powi(2) + (e.y - s.y).powi(2);
                        d(a).total_cmp(&d(b))
                    });
                if let Some(e) = near {
                    let speed = (s.vx * s.vx + s.vy * s.vy).sqrt();
                    let (dx, dy) = (e.x - s.x, e.y - s.y);
                    let far = (dx * dx + dy * dy).sqrt().max(1.0);
                    let turn = (dt * 7.0).min(1.0);
                    s.vx += (dx / far * speed - s.vx) * turn;
                    s.vy += (dy / far * speed - s.vy) * turn;
                }
            }
        }
        for b in self.shots.iter_mut().chain(&mut self.orbs) {
            b.x += b.vx * dt;
            b.y += b.vy * dt;
        }
        let inside =
            |b: &Bullet| b.x > -8.0 && b.x < RIGHT + 8.0 && b.y > TOP - 8.0 && b.y < BOTTOM + 8.0;
        self.shots.retain(inside);
        self.orbs.retain(inside);
    }

    fn collide(&mut self) {
        let ammo = self.loadout.ammo;
        let mut splashes = Vec::new();
        for s in &mut self.shots {
            for e in &mut self.enemies {
                let (dx, dy) = (e.x - s.x, e.y - s.y);
                if s.hits == 0 || e.hp <= 0.0 || e.id == s.last || e.x > RIGHT {
                    continue;
                }
                if dx * dx + dy * dy > (e.r + 2.0) * (e.r + 2.0) {
                    continue;
                }
                e.hp -= s.damage;
                e.flash = 0.08;
                s.hits -= 1;
                s.last = e.id;
                match ammo {
                    2 => splashes.push((s.x, s.y, s.damage * 0.6, e.id)),
                    3 => e.slow = if e.kind == Kind::Boss { 0.6 } else { 2.0 },
                    _ => {}
                }
            }
        }
        self.shots.retain(|s| s.hits > 0);
        for (x, y, damage, hit) in splashes {
            self.blast(x, y, 12.0);
            for e in &mut self.enemies {
                let reach = e.r + 24.0;
                if e.id != hit && (e.x - x).powi(2) + (e.y - y).powi(2) < reach * reach {
                    e.hp -= damage;
                    e.flash = 0.08;
                }
            }
        }
        self.sweep();

        let (px, py) = (self.x, self.y);
        let mut damage = 0.0;
        self.orbs.retain(|o| {
            let hit = (o.x - px).powi(2) + (o.y - py).powi(2) < 64.0;
            if hit {
                damage = o.damage;
            }
            !hit
        });
        if damage > 0.0 {
            self.hurt(damage);
        }
        let mut rammed = None;
        for e in &mut self.enemies {
            let reach = e.r + 7.0;
            if self.safe <= 0.0 && (e.x - px).powi(2) + (e.y - py).powi(2) < reach * reach {
                rammed = Some(18.0 + 3.0 * self.sector.min(10) as f32);
                if e.kind != Kind::Boss {
                    e.hp = 0.0;
                }
                break;
            }
        }
        if let Some(damage) = rammed {
            self.hurt(damage);
            self.sweep();
        }
    }

    fn collect(&mut self, dt: f32, magnet: f32) {
        let (px, py) = (self.x, self.y);
        let mut got = Vec::new();
        self.pickups.retain_mut(|p| {
            p.age += dt;
            let (dx, dy) = (px - p.x, py - p.y);
            let far = (dx * dx + dy * dy).sqrt();
            if far < 11.0 {
                got.push(p.drop);
                return false;
            }
            if far < magnet {
                let k = (220.0 * dt / far).min(1.0);
                p.x += dx * k;
                p.y += dy * k;
            } else {
                p.x -= 26.0 * dt;
            }
            p.x > -8.0
        });
        for drop in got {
            self.sounds.push(if drop == Drop::Coin {
                Sfx::Coin
            } else {
                Sfx::Power
            });
            match drop {
                Drop::Coin => self.credits += 5 + self.sector.min(10),
                Drop::Repair => self.hull = (self.hull + 30.0).min(self.loadout.hull),
                Drop::Bomb => self.bombs = (self.bombs + 1).min(5),
                Drop::Shield => self.shield = self.loadout.shield,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::Save;
    use crate::shop::{Item, TABS};

    /// A simple player: dodges what is near, otherwise lines up with a target.
    fn pilot(g: &Game) -> Input {
        let mut danger = 0.0f32;
        let mut push = 0.0f32;
        let threats = g
            .orbs
            .iter()
            .map(|o| (o.x, o.y, o.vx, o.vy, 8.0))
            .chain(g.enemies.iter().map(|e| (e.x, e.y, -60.0, 0.0, e.r + 8.0)));
        for (x, y, vx, vy, r) in threats {
            let t = ((g.x - x) / vx.min(-1.0)).clamp(0.0, 1.0);
            let (fx, fy) = (x + vx * t, y + vy * t);
            if (fx - g.x).abs() < r + 14.0 && (fy - g.y).abs() < r + 6.0 {
                danger += 1.0;
                push += if fy > g.y { -1.0 } else { 1.0 };
            }
        }
        let aim = g
            .pickups
            .first()
            .map(|p| p.y)
            .filter(|_| g.enemies.is_empty())
            .or_else(|| {
                g.enemies
                    .iter()
                    .filter(|e| e.x > g.x && e.x < 320.0)
                    .min_by(|a, b| a.x.total_cmp(&b.x))
                    .map(|e| e.y)
            })
            .unwrap_or(120.0);
        let mut dy = if danger > 0.0 {
            if push == 0.0 {
                1.0
            } else {
                push.signum()
            }
        } else {
            ((aim - g.y) / 4.0).clamp(-1.0, 1.0)
        };
        if (g.y < TOP + 20.0 && dy < 0.0) || (g.y > BOTTOM - 20.0 && dy > 0.0) {
            dy = -dy;
        }
        Input {
            dx: (40.0 - g.x).clamp(-1.0, 1.0),
            dy,
            fire: true,
            bomb: danger >= 3.0 && g.safe <= 0.0,
            target: None,
        }
    }

    fn play(save: &Save, sector: u32, seed: u32) -> Game {
        let mut g = Game::new(Loadout::of(save), sector, seed);
        while !g.over() && g.time < 400.0 {
            let input = pilot(&g);
            g.step(&input, 1.0 / 30.0);
        }
        g
    }

    /// Spends everything, always on the cheapest thing that helps.
    fn shop(save: &mut Save) {
        loop {
            let next = TABS
                .iter()
                .flat_map(|t| t.iter().copied())
                .filter(|&i| !matches!(i, Item::Ship(_) | Item::Ammo(_) | Item::Weapon(1..)))
                .filter_map(|i| i.price(save.level(i)).map(|p| (p, i)))
                .filter(|&(p, _)| p <= save.credits)
                .min_by_key(|&(p, _)| p);
            match next {
                Some((_, item)) => assert!(save.choose(item)),
                None => break,
            }
        }
    }

    #[test]
    fn a_campaign_can_be_won_and_pays_for_upgrades() {
        let mut save = Save::default();
        let mut tries = 0;
        let mut sector = 1;
        while sector <= 5 && tries < 25 {
            let g = play(&save, sector, 7 + tries);
            println!(
                "sector {sector}: won {} in {:.0}s, hull {:.0}, credits {}, waves left {}",
                g.won, g.time, g.hull, g.credits, g.waves
            );
            save.credits += g.credits;
            shop(&mut save);
            sector += u32::from(g.won);
            tries += 1;
        }
        assert_eq!(sector, 6, "stuck in sector {sector}");
    }

    #[test]
    fn idle_ship_does_not_win() {
        let mut g = Game::new(Loadout::of(&Save::default()), 1, 3);
        for _ in 0..30 * 300 {
            g.step(&Input::default(), 1.0 / 30.0);
        }
        assert!(g.over() && !g.won);
    }

    #[test]
    fn every_weapon_and_ammo_hurts() {
        for weapon in 0..4 {
            for ammo in 0..4 {
                let mut l = Loadout::of(&Save::default());
                (l.weapon, l.ammo) = (weapon, ammo);
                let mut g = Game::new(l, 1, 5);
                g.add(Kind::Rock, 120.0, 120.0);
                let fire = Input {
                    fire: true,
                    ..Default::default()
                };
                for _ in 0..45 {
                    g.step(&fire, 1.0 / 30.0);
                }
                let left = g.enemies.iter().find(|e| e.id == 1).map_or(0.0, |e| e.hp);
                assert!(left < 40.0, "weapon {weapon} ammo {ammo}: {left}");
            }
        }
    }

    #[test]
    fn shield_takes_the_hit_first_and_a_bomb_clears() {
        let mut l = Loadout::of(&Save::default());
        l.shield = 25.0;
        let mut g = Game::new(l, 1, 9);
        g.hurt(10.0);
        assert_eq!((g.shield, g.hull), (15.0, 100.0));
        g.add(Kind::Scout, 200.0, 100.0);
        g.orb(200.0, 100.0, 0.0, 1.0);
        let bomb = Input {
            bomb: true,
            ..Default::default()
        };
        g.step(&bomb, 0.01);
        assert!(g.enemies.is_empty() && g.orbs.is_empty());
        assert_eq!(g.bombs, l.bombs - 1);
    }
}
