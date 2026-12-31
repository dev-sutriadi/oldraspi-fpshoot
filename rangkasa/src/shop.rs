//! What can be bought in the hangar, and what the ship can do with it.

use crate::save::Save;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    /// 0 Kunang, 1 Walet, 2 Badak.
    Ship(usize),
    Hull,
    Engine,
    /// 0 blaster, 1 spread, 2 laser, 3 missiles.
    Weapon(usize),
    /// 0 plain, 1 piercing, 2 explosive, 3 ice.
    Ammo(usize),
    Shield,
    Recharge,
    Magnet,
    Bomb,
    Drone,
}

/// The four tabs of the hangar.
pub const TABS: [&[Item]; 4] = [
    &[
        Item::Ship(0),
        Item::Ship(1),
        Item::Ship(2),
        Item::Hull,
        Item::Engine,
    ],
    &[
        Item::Weapon(0),
        Item::Weapon(1),
        Item::Weapon(2),
        Item::Weapon(3),
    ],
    &[Item::Ammo(0), Item::Ammo(1), Item::Ammo(2), Item::Ammo(3)],
    &[
        Item::Shield,
        Item::Recharge,
        Item::Magnet,
        Item::Bomb,
        Item::Drone,
    ],
];

pub const TAB_NAMES: [(&str, &str); 4] = [
    ("PESAWAT", "SHIP"),
    ("SENJATA", "WEAPON"),
    ("PELURU", "AMMO"),
    ("PERISAI", "SHIELD"),
];

impl Item {
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Item::Ship(0) => ("KUNANG", "FIREFLY"),
            Item::Ship(1) => ("WALET", "SWIFT"),
            Item::Ship(_) => ("BADAK", "RHINO"),
            Item::Hull => ("BADAN PESAWAT", "HULL"),
            Item::Engine => ("MESIN", "ENGINE"),
            Item::Weapon(0) => ("BLASTER", "BLASTER"),
            Item::Weapon(1) => ("SEBAR", "SPREAD"),
            Item::Weapon(2) => ("LASER", "LASER"),
            Item::Weapon(_) => ("RUDAL", "MISSILE"),
            Item::Ammo(0) => ("BIASA", "PLAIN"),
            Item::Ammo(1) => ("TEMBUS", "PIERCING"),
            Item::Ammo(2) => ("LEDAK", "EXPLOSIVE"),
            Item::Ammo(_) => ("ES", "ICE"),
            Item::Shield => ("PERISAI", "SHIELD"),
            Item::Recharge => ("ISI PERISAI", "RECHARGE"),
            Item::Magnet => ("MAGNET KOIN", "COIN MAGNET"),
            Item::Bomb => ("BOM", "BOMB"),
            Item::Drone => ("DRONE TEMAN", "WINGMAN"),
        }
    }

    pub fn about(self) -> (&'static str, &'static str) {
        match self {
            Item::Ship(0) => ("SEIMBANG", "BALANCED"),
            Item::Ship(1) => ("CEPAT, BADAN TIPIS", "FAST, THIN HULL"),
            Item::Ship(_) => ("KUAT, AGAK LAMBAT", "TOUGH, SLOWER"),
            Item::Hull => ("TAHAN LEBIH LAMA", "TAKES MORE HITS"),
            Item::Engine => ("GERAK LEBIH CEPAT", "MOVES FASTER"),
            Item::Weapon(0) => ("LURUS DAN CEPAT", "STRAIGHT AND QUICK"),
            Item::Weapon(1) => ("MENYEBAR KE SEGALA ARAH", "FANS OUT"),
            Item::Weapon(2) => ("SINAR KUAT DAN RAPAT", "STRONG STEADY BEAM"),
            Item::Weapon(_) => ("MENGEJAR MUSUH", "SEEKS ENEMIES"),
            Item::Ammo(0) => ("TANPA EFEK", "NO EFFECT"),
            Item::Ammo(1) => ("MENEMBUS 3 MUSUH", "GOES THROUGH 3"),
            Item::Ammo(2) => ("MELEDAK, KENA SEKITAR", "SPLASH DAMAGE"),
            Item::Ammo(_) => ("MEMPERLAMBAT MUSUH", "SLOWS ENEMIES"),
            Item::Shield => ("MENAHAN TEMBAKAN", "ABSORBS HITS"),
            Item::Recharge => ("PERISAI PULIH LEBIH CEPAT", "FASTER REFILL"),
            Item::Magnet => ("MENARIK KOIN JAUH", "PULLS COINS IN"),
            Item::Bomb => ("SAPU LAYAR: X / KLIK KANAN", "CLEARS: X / RIGHT CLICK"),
            Item::Drone => ("IKUT MENEMBAK", "SHOOTS WITH YOU"),
        }
    }

    pub fn max_level(self) -> u8 {
        match self {
            Item::Ship(_) | Item::Ammo(_) => 1,
            Item::Bomb => 3,
            Item::Drone => 2,
            _ => 5,
        }
    }

    /// The price of the next level, or none when there is nothing left to buy.
    pub fn price(self, level: u8) -> Option<u32> {
        if level >= self.max_level() {
            return None;
        }
        let step = u32::from(level) + 1;
        Some(match self {
            Item::Ship(1) => 1500,
            Item::Ship(_) => 2500,
            Item::Weapon(n) if level == 0 => [0, 600, 1200, 900][n],
            Item::Weapon(_) => 250 * u32::from(level),
            Item::Ammo(n) => [0, 800, 1100, 700][n],
            Item::Bomb => 300 * step,
            Item::Drone => 900 * step,
            _ => 180 * step,
        })
    }

    /// Ships, weapons and ammunition are chosen, the rest is simply owned.
    pub fn equips(self) -> bool {
        matches!(self, Item::Ship(_) | Item::Weapon(_) | Item::Ammo(_))
    }
}

/// The numbers a round is played with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loadout {
    pub ship: usize,
    pub hull: f32,
    pub speed: f32,
    pub weapon: usize,
    pub power: u8,
    pub ammo: usize,
    pub shield: f32,
    pub recharge: f32,
    pub magnet: f32,
    pub bombs: u8,
    pub drones: u8,
}

impl Loadout {
    pub fn of(save: &Save) -> Self {
        let level = |item| f32::from(save.level(item));
        let (hull, speed) = [(100.0, 115.0), (80.0, 155.0), (170.0, 95.0)][save.ship];
        Self {
            ship: save.ship,
            hull: hull + 20.0 * level(Item::Hull),
            speed: speed + 12.0 * level(Item::Engine),
            weapon: save.weapon,
            power: save.level(Item::Weapon(save.weapon)).max(1),
            ammo: save.ammo,
            shield: 25.0 * level(Item::Shield),
            recharge: 5.0 + 3.0 * level(Item::Recharge),
            magnet: 24.0 + 14.0 * level(Item::Magnet),
            bombs: 1 + save.level(Item::Bomb),
            drones: save.level(Item::Drone),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buying_takes_credits_and_stops_at_the_top() {
        let mut save = Save::default();
        assert!(!save.choose(Item::Weapon(1)), "no credits yet");
        save.credits = 100_000;
        assert!(save.choose(Item::Weapon(1)));
        assert_eq!((save.weapon, save.level(Item::Weapon(1))), (1, 1));
        assert_eq!(save.credits, 100_000 - 600);
        // Choosing an owned weapon equips it for free.
        assert!(save.choose(Item::Weapon(0)));
        assert_eq!((save.weapon, save.credits), (0, 100_000 - 600));
        for _ in 0..20 {
            save.choose(Item::Hull);
        }
        assert_eq!(save.level(Item::Hull), 5);
        assert_eq!(Loadout::of(&save).hull, 200.0);
    }

    #[test]
    fn upgrading_the_equipped_weapon() {
        let mut save = Save {
            credits: 1000,
            ..Save::default()
        };
        // The blaster is already in use, so choosing it again raises its power.
        assert!(save.choose(Item::Weapon(0)));
        assert_eq!(Loadout::of(&save).power, 2);
    }
}
