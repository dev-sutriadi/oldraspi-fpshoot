//! The clips, written by `assets/sounds.py`. Names in the order of `CLIPS`.

use crate::roster::Element;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx {
    Swing,
    Jab,
    Heavy,
    Guard,
    Fall,
    Fire,
    Water,
    Wind,
    Earth,
    Lightning,
    Ice,
    Poison,
    Shadow,
    Gong,
    Ko,
    Move,
    Choose,
}

pub static CLIPS: &[&[u8]] = &[
    include_bytes!("../assets/sfx/swing.pcm"),
    include_bytes!("../assets/sfx/jab.pcm"),
    include_bytes!("../assets/sfx/heavy.pcm"),
    include_bytes!("../assets/sfx/guard.pcm"),
    include_bytes!("../assets/sfx/fall.pcm"),
    include_bytes!("../assets/sfx/fire.pcm"),
    include_bytes!("../assets/sfx/water.pcm"),
    include_bytes!("../assets/sfx/wind.pcm"),
    include_bytes!("../assets/sfx/earth.pcm"),
    include_bytes!("../assets/sfx/lightning.pcm"),
    include_bytes!("../assets/sfx/ice.pcm"),
    include_bytes!("../assets/sfx/poison.pcm"),
    include_bytes!("../assets/sfx/shadow.pcm"),
    include_bytes!("../assets/sfx/gong.pcm"),
    include_bytes!("../assets/sfx/ko.pcm"),
    include_bytes!("../assets/sfx/move.pcm"),
    include_bytes!("../assets/sfx/choose.pcm"),
];

impl Sfx {
    pub fn of(element: Element) -> Self {
        match element {
            Element::Fire => Sfx::Fire,
            Element::Water => Sfx::Water,
            Element::Wind => Sfx::Wind,
            Element::Earth => Sfx::Earth,
            Element::Lightning => Sfx::Lightning,
            Element::Ice => Sfx::Ice,
            Element::Poison => Sfx::Poison,
            Element::Shadow => Sfx::Shadow,
        }
    }

    /// What is heard when a shot leaves; boulders and flasks are thrown and
    /// only sound where they break.
    pub fn launch(element: Element) -> Self {
        match element {
            Element::Earth | Element::Poison => Sfx::Swing,
            e => Self::of(e),
        }
    }

    /// What is heard when a shot lands.
    pub fn impact(element: Element) -> Self {
        match element {
            Element::Earth | Element::Poison | Element::Ice => Self::of(element),
            _ => Sfx::Heavy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_a_clip() {
        assert_eq!(CLIPS.len(), Sfx::Choose as usize + 1);
        assert!(CLIPS.iter().all(|c| c.len() > 500 && c.len() % 2 == 0));
    }
}
