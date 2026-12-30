//! Records and settings in `~/.local/share/rarena/save.txt`.

use crate::game::MISSIONS;
use crate::hunt::STAGES;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Save {
    pub best: [u32; MISSIONS],
    pub stars: [u8; MISSIONS],
    /// The same for the places of the hunting game.
    pub hunt_best: [u32; STAGES],
    pub hunt_stars: [u8; STAGES],
    /// Mouse sensitivity, 1 to 20.
    pub sensitivity: u32,
}

impl Default for Save {
    fn default() -> Self {
        Self {
            best: [0; MISSIONS],
            stars: [0; MISSIONS],
            hunt_best: [0; STAGES],
            hunt_stars: [0; STAGES],
            sensitivity: 8,
        }
    }
}

fn keep_best(best: &mut u32, most: &mut u8, score: u32, stars: u8) -> bool {
    *most = (*most).max(stars);
    let new = score > *best;
    if new {
        *best = score;
    }
    new
}

impl Save {
    pub fn parse(text: &str) -> Self {
        let mut save = Self::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let key = words.next().unwrap_or("");
            let n: Vec<u32> = words.filter_map(|w| w.parse().ok()).collect();
            match (key, n.as_slice()) {
                ("sensitivity", [v]) => save.sensitivity = (*v).clamp(1, 20),
                ("mission", [i, best, stars]) if (*i as usize) < MISSIONS => {
                    save.best[*i as usize] = *best;
                    save.stars[*i as usize] = (*stars).min(3) as u8;
                }
                ("hunt", [i, best, stars]) if (*i as usize) < STAGES => {
                    save.hunt_best[*i as usize] = *best;
                    save.hunt_stars[*i as usize] = (*stars).min(3) as u8;
                }
                _ => {}
            }
        }
        save
    }

    pub fn format(&self) -> String {
        let mut out = format!("sensitivity {}\n", self.sensitivity);
        for i in 0..MISSIONS {
            out += &format!("mission {i} {} {}\n", self.best[i], self.stars[i]);
        }
        for i in 0..STAGES {
            out += &format!("hunt {i} {} {}\n", self.hunt_best[i], self.hunt_stars[i]);
        }
        out
    }

    /// Keeps the best result; true when the score is a new record.
    pub fn record(&mut self, mission: usize, score: u32, stars: u8) -> bool {
        keep_best(
            &mut self.best[mission],
            &mut self.stars[mission],
            score,
            stars,
        )
    }

    pub fn record_hunt(&mut self, stage: usize, score: u32, stars: u8) -> bool {
        keep_best(
            &mut self.hunt_best[stage],
            &mut self.hunt_stars[stage],
            score,
            stars,
        )
    }

    fn path() -> Option<PathBuf> {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
        Some(data.join("rarena/save.txt"))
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
            eprintln!("rarena: rekor tidak tersimpan: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip_and_keeps_the_best() {
        let mut s = Save::default();
        assert!(s.record(2, 900, 2));
        assert!(!s.record(2, 100, 1));
        assert!(s.record_hunt(4, 1200, 1));
        s.sensitivity = 13;
        assert_eq!(Save::parse(&s.format()), s);
        assert_eq!((s.best[2], s.stars[2]), (900, 2));
    }

    #[test]
    fn ignores_damaged_lines() {
        assert_eq!(
            Save::parse("mission 99 1 1\nsensitivity x\n???"),
            Save::default()
        );
    }
}
