//! Credits, upgrades and records in `~/.local/share/rangkasa/save.txt`.

use crate::shop::{Item, TABS};
use std::path::PathBuf;

/// One slot per item in the order of `TABS`.
const SLOTS: usize = 18;

fn slot(item: Item) -> usize {
    TABS.iter()
        .flat_map(|t| t.iter())
        .position(|&i| i == item)
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Save {
    pub credits: u32,
    pub(crate) levels: [u8; SLOTS],
    pub ship: usize,
    pub weapon: usize,
    pub ammo: usize,
    /// Highest sector that may be started, from 1.
    pub sector: u32,
    pub best: u32,
    /// Sound effects on.
    pub sound: bool,
}

impl Default for Save {
    fn default() -> Self {
        let mut save = Self {
            credits: 0,
            levels: [0; SLOTS],
            ship: 0,
            weapon: 0,
            ammo: 0,
            sector: 1,
            best: 0,
            sound: true,
        };
        for item in [Item::Ship(0), Item::Weapon(0), Item::Ammo(0)] {
            save.levels[slot(item)] = 1;
        }
        save
    }
}

impl Save {
    pub fn level(&self, item: Item) -> u8 {
        self.levels[slot(item)]
    }

    pub fn equipped(&self, item: Item) -> bool {
        match item {
            Item::Ship(n) => self.ship == n,
            Item::Weapon(n) => self.weapon == n,
            Item::Ammo(n) => self.ammo == n,
            _ => false,
        }
    }

    fn equip(&mut self, item: Item) {
        match item {
            Item::Ship(n) => self.ship = n,
            Item::Weapon(n) => self.weapon = n,
            Item::Ammo(n) => self.ammo = n,
            _ => {}
        }
    }

    /// What the button of an item does: equips it when owned and not in use,
    /// otherwise buys the next level. False when neither happened.
    pub fn choose(&mut self, item: Item) -> bool {
        let level = self.level(item);
        if item.equips() && level > 0 && !self.equipped(item) {
            self.equip(item);
            return true;
        }
        match item.price(level) {
            Some(price) if price <= self.credits => {
                self.credits -= price;
                self.levels[slot(item)] += 1;
                self.equip(item);
                true
            }
            _ => false,
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut save = Self::default();
        let all: Vec<Item> = TABS.iter().flat_map(|t| t.iter().copied()).collect();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let key = words.next().unwrap_or("");
            let n: Vec<u32> = words.filter_map(|w| w.parse().ok()).collect();
            match (key, n.as_slice()) {
                ("credits", [c]) => save.credits = *c,
                ("sector", [s]) => save.sector = (*s).max(1),
                ("best", [b]) => save.best = *b,
                ("sound", [s]) => save.sound = *s != 0,
                ("item", [i, level]) if (*i as usize) < SLOTS => {
                    let max = u32::from(all[*i as usize].max_level());
                    save.levels[*i as usize] = (*level).min(max) as u8;
                }
                ("use", [ship, weapon, ammo]) => {
                    let owned = |item| save.levels[slot(item)] > 0;
                    if *ship < 3 && owned(Item::Ship(*ship as usize)) {
                        save.ship = *ship as usize;
                    }
                    if *weapon < 4 && owned(Item::Weapon(*weapon as usize)) {
                        save.weapon = *weapon as usize;
                    }
                    if *ammo < 4 && owned(Item::Ammo(*ammo as usize)) {
                        save.ammo = *ammo as usize;
                    }
                }
                _ => {}
            }
        }
        save
    }

    pub fn format(&self) -> String {
        let mut out = format!(
            "credits {}\nsector {}\nbest {}\n",
            self.credits, self.sector, self.best
        );
        out += &format!("sound {}\n", u8::from(self.sound));
        for (i, level) in self.levels.iter().enumerate() {
            out += &format!("item {i} {level}\n");
        }
        // After the items, so that only owned things can be in use.
        out += &format!("use {} {} {}\n", self.ship, self.weapon, self.ammo);
        out
    }

    fn path() -> Option<PathBuf> {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
        Some(data.join("rangkasa/save.txt"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map_or_else(Self::default, |t| Self::parse(&t))
    }

    pub fn store(&self) {
        let Some(path) = Self::path() else { return };
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(path.parent().unwrap_or(&path))?;
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, self.format())?;
            std::fs::rename(tmp, &path)
        };
        if let Err(e) = write() {
            eprintln!("rangkasa: kemajuan tidak tersimpan: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip() {
        let mut s = Save {
            credits: 9000,
            sector: 4,
            best: 1234,
            sound: false,
            ..Save::default()
        };
        s.choose(Item::Ship(2));
        s.choose(Item::Ammo(3));
        s.choose(Item::Drone);
        assert_eq!(Save::parse(&s.format()), s);
    }

    #[test]
    fn ignores_damaged_lines() {
        assert_eq!(
            Save::parse("item 99 1\nuse 2 3 3\ncredits x\n???"),
            Save::default()
        );
    }

    #[test]
    fn every_item_has_its_own_slot() {
        assert_eq!(TABS.iter().map(|t| t.len()).sum::<usize>(), SLOTS);
    }
}
