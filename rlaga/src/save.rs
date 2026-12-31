//! The journey under way and the ones finished, in
//! `~/.local/share/rlaga/save.txt`.

use crate::ai::{Level, LEVELS};
use crate::roster::{HEROES, STAGES};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Journey {
    pub hero: usize,
    pub level: Level,
    /// Next opponent, from 0.
    pub stage: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Save {
    pub journey: Option<Journey>,
    /// Which hero finished which level.
    pub done: [[bool; 3]; HEROES],
    /// Sound effects on.
    pub sound: bool,
}

impl Default for Save {
    fn default() -> Self {
        Self {
            journey: None,
            done: Default::default(),
            sound: true,
        }
    }
}

impl Save {
    pub fn parse(text: &str) -> Self {
        let mut save = Self::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let key = words.next().unwrap_or("");
            let n: Vec<usize> = words.filter_map(|w| w.parse().ok()).collect();
            match (key, n.as_slice()) {
                ("journey", &[hero, level, stage])
                    if hero < HEROES && level < 3 && stage < STAGES =>
                {
                    save.journey = Some(Journey {
                        hero,
                        level: LEVELS[level],
                        stage,
                    });
                }
                ("sound", &[on]) => save.sound = on != 0,
                ("done", &[hero, level]) if hero < HEROES && level < 3 => {
                    save.done[hero][level] = true;
                }
                _ => {}
            }
        }
        save
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        if let Some(j) = self.journey {
            out += &format!("journey {} {} {}\n", j.hero, j.level as usize, j.stage);
        }
        for (hero, levels) in self.done.iter().enumerate() {
            for (level, _) in levels.iter().enumerate().filter(|(_, d)| **d) {
                out += &format!("done {hero} {level}\n");
            }
        }
        out += &format!("sound {}\n", u8::from(self.sound));
        out
    }

    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
        Some(base.join("rlaga/save.txt"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map_or_else(Self::default, |t| Self::parse(&t))
    }

    pub fn store(&self) {
        let Some(path) = Self::path() else { return };
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                // Written aside first, so a power cut leaves the old file whole.
                let aside = path.with_extension("tmp");
                std::fs::write(&aside, self.text())?;
                std::fs::rename(&aside, &path)
            });
        if let Err(e) = result {
            eprintln!("rlaga: {}: {e}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip_and_nonsense() {
        let mut save = Save {
            journey: Some(Journey {
                hero: 1,
                level: Level::Hard,
                stage: 4,
            }),
            ..Default::default()
        };
        save.done[0][2] = true;
        save.sound = false;
        assert_eq!(Save::parse(&save.text()), save);
        assert_eq!(Save::parse("journey 9 1 1\ndone 0 7\nx\n"), Save::default());
    }
}
