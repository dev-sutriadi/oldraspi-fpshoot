//! The clips of the game; the shared player mixes and plays them.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx {
    Shot,
    Boom,
    BigBoom,
    Coin,
    Hit,
    Bomb,
    Alarm,
    Power,
}

/// Raw PCM written by `assets/sounds.py`, in the order of `Sfx`.
pub const CLIPS: &[&[u8]] = &[
    include_bytes!("../assets/shot.pcm"),
    include_bytes!("../assets/boom.pcm"),
    include_bytes!("../assets/bigboom.pcm"),
    include_bytes!("../assets/coin.pcm"),
    include_bytes!("../assets/hit.pcm"),
    include_bytes!("../assets/bomb.pcm"),
    include_bytes!("../assets/alarm.pcm"),
    include_bytes!("../assets/power.pcm"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_effect_has_its_clip() {
        assert_eq!(CLIPS.len(), Sfx::Power as usize + 1);
        assert!(CLIPS.iter().all(|c| c.len() > 2000 && c.len() % 2 == 0));
    }
}
