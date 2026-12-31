//! The great moves: what they leave on the stage and how it hurts.

use crate::roster::Element;

/// Energy a great move costs.
pub const COST: f32 = 60.0;
/// Ticks the caster needs before it starts; a blow in this time calls it off.
pub const CAST: u32 = 14;
/// Ticks between two strikes out of the shadow.
pub const SHADOW_STEP: u32 = 18;

/// Something on the stage that belongs to one fighter.
#[derive(Clone, Copy, Debug)]
pub struct Hazard {
    pub owner: usize,
    pub element: Element,
    pub x: f32,
    /// 1 or -1: the way the caster looked.
    pub dir: f32,
    pub t: u32,
    pub hits: u32,
}

impl Hazard {
    pub fn new(owner: usize, element: Element, x: f32, dir: f32) -> Self {
        Self {
            owner,
            element,
            x,
            dir,
            t: 0,
            hits: 0,
        }
    }

    pub fn life(&self) -> u32 {
        match self.element {
            Element::Fire => 75,
            Element::Water => 110,
            Element::Wind => 110,
            Element::Earth => 3 * PILLAR_STEP,
            Element::Lightning => 5 * BOLT_STEP,
            Element::Ice => 30,
            Element::Poison => 120,
            Element::Shadow => 0,
        }
    }

    /// Where the three waves are, those that are on the way.
    pub fn waves(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        (0..3u32).filter_map(|i| {
            let age = self.t.checked_sub(i * WAVE_STEP)?;
            let x = self.x + self.dir * WAVE_SPEED * age as f32;
            (-20.0..340.0).contains(&x).then_some((i, x))
        })
    }
}

pub const PILLAR_STEP: u32 = 22;
/// A pillar shows cracks this long before it comes up.
pub const PILLAR_WARN: u32 = 12;
pub const BOLT_STEP: u32 = 14;
pub const BOLT_WARN: u32 = 9;
pub const FIRE_WARN: u32 = 12;
pub const WAVE_STEP: u32 = 14;
pub const WAVE_SPEED: f32 = 5.0;
