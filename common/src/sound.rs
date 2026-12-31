//! Sound effects for the games, mixed here and played through one `aplay`
//! process. Clips are raw 16-bit mono PCM at 22050 Hz, little-endian.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const RATE: u64 = 22050;
/// Samples written at a time, about 23 ms.
const CHUNK: usize = 512;
/// How far ahead of the clock the sound is written. The pipe would otherwise
/// fill with over a second of it, and every effect would come that late.
const LEAD: u64 = RATE * 90 / 1000;
/// Most clips that sound together; the oldest makes room.
const VOICES: usize = 6;

type Clips = &'static [&'static [u8]];

/// What is sounding now: clip and position in samples. A clip that comes
/// again starts over instead of piling up.
struct Mixer {
    clips: Clips,
    playing: Vec<(usize, usize)>,
}

impl Mixer {
    fn start(&mut self, clip: usize) {
        if clip >= self.clips.len() {
            return;
        }
        self.playing.retain(|p| p.0 != clip);
        if self.playing.len() == VOICES {
            self.playing.remove(0);
        }
        self.playing.push((clip, 0));
    }

    fn fill(&mut self, out: &mut [u8]) {
        for (n, sample) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let sum: i32 = self
                .playing
                .iter()
                .filter_map(|&(clip, at)| self.clips[clip].get((at + n) * 2..(at + n) * 2 + 2))
                .map(|b| i32::from(i16::from_le_bytes([b[0], b[1]])))
                .sum();
            *sample = (sum.clamp(-32768, 32767) as i16).to_le_bytes();
        }
        let samples = out.len() / 2;
        for p in &mut self.playing {
            p.1 += samples;
        }
        let clips = self.clips;
        self.playing.retain(|p| p.1 * 2 < clips[p.0].len());
    }
}

fn run(clips: Clips, sounds: Receiver<usize>) {
    let child = Command::new("aplay")
        .args(["-q", "-t", "raw", "-f", "S16_LE", "-c", "1", "-r", "22050"])
        .arg("--buffer-time=120000")
        .stdin(Stdio::piped())
        .spawn();
    // Without `aplay` or a sound card the game simply stays quiet.
    let Ok(mut child) = child else { return };
    let Some(mut pipe) = child.stdin.take() else {
        return;
    };
    let mut mixer = Mixer {
        clips,
        playing: Vec::new(),
    };
    let mut chunk = [0; CHUNK * 2];
    let (mut start, mut written) = (Instant::now(), 0u64);
    'play: loop {
        loop {
            match sounds.try_recv() {
                Ok(clip) => mixer.start(clip),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break 'play,
            }
        }
        let now = start.elapsed().as_micros() as u64 * RATE / 1_000_000;
        // After a stall, carry on from here instead of rushing to catch up.
        if now > written + RATE / 2 {
            (start, written) = (Instant::now(), 0);
            continue;
        }
        if written < now + LEAD {
            mixer.fill(&mut chunk);
            if pipe.write_all(&chunk).is_err() {
                break;
            }
            written += CHUNK as u64;
        } else {
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// The player of one game. Off until `set_on(true)`.
pub struct Sound {
    clips: Clips,
    player: Option<(Sender<usize>, JoinHandle<()>)>,
}

impl Sound {
    pub fn new(clips: Clips) -> Self {
        Self {
            clips,
            player: None,
        }
    }

    /// Starts or stops the player; off also frees the sound card.
    pub fn set_on(&mut self, on: bool) {
        match (on, self.player.take()) {
            (true, None) => {
                let (send, receive) = mpsc::channel();
                let clips = self.clips;
                let thread = std::thread::spawn(move || run(clips, receive));
                self.player = Some((send, thread));
            }
            (true, running) => self.player = running,
            (false, Some((send, thread))) => {
                drop(send);
                let _ = thread.join();
            }
            (false, None) => {}
        }
    }

    pub fn play(&self, clip: usize) {
        if let Some((send, _)) = &self.player {
            let _ = send.send(clip);
        }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.set_on(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOUD: &[u8] = &[0xff, 0x7f, 0xff, 0x7f];

    #[test]
    fn mixes_clips_and_finishes() {
        let mut m = Mixer {
            clips: &[LOUD, LOUD],
            playing: Vec::new(),
        };
        m.start(0);
        m.start(1);
        m.start(0);
        m.start(9);
        assert_eq!(m.playing.len(), 2);
        let mut out = [0; 8];
        m.fill(&mut out);
        // Two full-scale clips are clipped, then silence.
        assert_eq!(out, [0xff, 0x7f, 0xff, 0x7f, 0, 0, 0, 0]);
        assert!(m.playing.is_empty());
    }
}
