//! The elemental defences: what each one is and what happens when an element
//! runs into it.

use crate::roster::Element;

/// Energy a shield costs.
pub const COST: f32 = 35.0;
/// How near to its owner a round shield is met.
pub const RADIUS: f32 = 30.0;
/// How far ahead of its owner a wall is raised.
pub const AHEAD: f32 = 38.0;
/// A wall stops what is lower than this; a jump clears it.
pub const HIGH: f32 = 60.0;

#[derive(Clone, Copy, Debug)]
pub struct Shield {
    pub element: Element,
    /// Where a wall stands; round shields follow their owner.
    pub x: f32,
    pub t: u32,
}

impl Shield {
    pub fn wall(&self) -> bool {
        matches!(
            self.element,
            Element::Fire | Element::Earth | Element::Poison
        )
    }

    /// Water, wind, lightning and ice close around their owner.
    pub fn round(&self) -> bool {
        !self.wall() && self.element != Element::Shadow
    }

    pub fn life(&self) -> u32 {
        match self.element {
            Element::Shadow => 100,
            _ if self.wall() => 150,
            _ => 120,
        }
    }
}

/// What comes of an element running into a shield.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clash {
    /// The attack is gone, the shield stays.
    Block,
    /// Both are gone.
    Break,
    /// The shield is gone and the attack goes on.
    Pierce,
    /// The shield turns on its owner.
    Backfire,
    /// Neither notices the other.
    Through,
}

/// `great` is a great move; other attacks are the small shots.
pub fn clash(attack: Element, shield: Element, great: bool) -> Clash {
    use Clash::{Backfire, Block, Break, Pierce, Through};
    use Element::{Earth, Fire, Ice, Lightning, Poison, Shadow, Water, Wind};
    let by_size = |small, big| if great { big } else { small };
    match (attack, shield) {
        // A hidden fighter has nothing to run into.
        (_, Shadow) => Through,
        // Fire dies on water, a bolt ends in the stone.
        (Fire, Water) | (Lightning, Earth) => Block,
        (Water, Lightning) | (Lightning, Water) | (Ice, Water) | (Fire, Poison) => Backfire,
        (Water, Fire | Poison) | (Wind, Poison) | (Earth, Wind | Lightning | Ice) => Pierce,
        (Water, Earth) => by_size(Block, Break),
        (Fire, Wind) => by_size(Block, Pierce),
        (Fire, Ice) => by_size(Break, Pierce),
        (Ice, Fire) => by_size(Block, Pierce),
        (Wind, Fire) => by_size(Block, Backfire),
        (Lightning, Fire) => Through,
        (Lightning, Ice | Poison) => Break,
        (Shadow, Lightning) => Block,
        (Shadow, _) => by_size(Block, Through),
        _ => by_size(Block, Break),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owners_rules_hold() {
        use Element::{Fire, Lightning, Water, Wind};
        for great in [false, true] {
            assert_eq!(clash(Water, Fire, great), Clash::Pierce);
            assert_eq!(clash(Fire, Water, great), Clash::Block);
            assert_eq!(clash(Water, Lightning, great), Clash::Backfire);
            assert_eq!(clash(Lightning, Water, great), Clash::Backfire);
        }
        assert_eq!(clash(Fire, Wind, true), Clash::Pierce);
    }
}
