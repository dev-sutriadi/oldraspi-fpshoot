//! Screens, keys and the main loop.

use crate::ai::{Ai, Level};
use crate::art::Art;
use crate::fight::{Fight, Input, Phase, TICKS};
use crate::roster::{COUNT, HEROES, STAGES};
use crate::save::{Journey, Save};
use crate::sound::{Sfx, CLIPS};
use crate::view::{self, Action, Button};
use ruztpi_common::canvas::{self, Canvas, H, W};
use ruztpi_common::lang::Lang;
use ruztpi_common::sound::Sound;
use ruztpi_common::x11::{self, Events, Screen};
use std::error::Error;
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_nanos(1_000_000_000 / TICKS as u64);

/// Left, right, up, down, jab, heavy, special, shot. The keypad works with
/// and without Num Lock, as only unshifted keysyms are compared.
type Keys = [&'static [u32]; 8];
const KEYS: [Keys; 2] = [
    [
        &['a' as u32],
        &['d' as u32],
        &['w' as u32],
        &['s' as u32],
        &['f' as u32],
        &['g' as u32],
        &['r' as u32],
        &['t' as u32],
    ],
    [
        &[x11::LEFT],
        &[x11::RIGHT],
        &[x11::UP],
        &[x11::DOWN],
        &['k' as u32, 0xff9c, 0xffb1],
        &['l' as u32, 0xff99, 0xffb2],
        &['i' as u32, 0xff96, 0xffb4],
        &['o' as u32, 0xff9d, 0xffb5],
    ],
];

/// The keys of one player: what is held and what was pressed since the last tick.
#[derive(Clone, Copy, Default)]
struct Pad {
    held: [bool; 8],
    pressed: [bool; 8],
}

impl Pad {
    fn read(&mut self, keys: &Keys, screen: &Screen, events: &Events) {
        for (i, set) in keys.iter().enumerate() {
            let down = screen.down(set);
            // A tap shorter than a frame shows up only as an event, a held key
            // repeats its event.
            let tapped = events.keys.iter().any(|k| set.contains(k));
            self.pressed[i] |= (down || tapped) && !self.held[i];
            self.held[i] = down;
        }
    }

    fn input(&self) -> Input {
        let on = |i: usize| self.held[i] || self.pressed[i];
        Input {
            x: f32::from(u8::from(on(1))) - f32::from(u8::from(on(0))),
            up: on(2),
            down: on(3),
            jab: self.pressed[4],
            heavy: self.pressed[5],
            special: self.pressed[6],
            shot: self.pressed[7],
        }
    }

    fn or(&self, other: &Pad) -> Pad {
        let mut out = *self;
        for i in 0..8 {
            out.held[i] |= other.held[i];
            out.pressed[i] |= other.pressed[i];
        }
        out
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Menu,
    Keys,
    Greats,
    Heroes,
    Levels,
    Card,
    Pick,
    Fight,
    Paused,
    Result(usize),
    Ending,
}

struct App {
    state: State,
    save: Save,
    lang: Lang,
    buttons: Vec<Button>,
    selected: usize,
    journey: Journey,
    story: bool,
    at: [usize; 2],
    locked: [bool; 2],
    fight: Fight,
    ai: Ai,
    pads: [Pad; 2],
    arena: usize,
    seed: u32,
    ticks: u32,
    sound: Sound,
    show_fps: bool,
    quit: bool,
}

impl App {
    fn new(save: Save, seed: u32) -> Self {
        let first = Journey {
            hero: 0,
            level: Level::Easy,
            stage: 0,
        };
        Self {
            state: State::Menu,
            save,
            lang: Lang::from_env(),
            buttons: Vec::new(),
            selected: 0,
            journey: save.journey.unwrap_or(first),
            story: true,
            at: [0, 1],
            locked: [false; 2],
            fight: Fight::new([0, 1], 0),
            ai: Ai::new(Level::Easy, 0.0, seed),
            pads: [Pad::default(); 2],
            arena: seed as usize % STAGES,
            seed,
            ticks: 0,
            sound: Sound::new(CLIPS),
            show_fps: false,
            quit: false,
        }
    }

    fn go(&mut self, state: State) {
        self.state = state;
        self.selected = 0;
        self.buttons.clear();
        self.pads = [Pad::default(); 2];
        // Medium is the usual choice.
        if state == State::Levels {
            self.selected = 1;
        }
    }

    fn start(&mut self) {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        if self.story {
            let j = self.journey;
            self.fight = Fight::new([j.hero, HEROES + j.stage], j.stage);
            let (health, power) = j.level.handicap();
            let progress = j.stage as f32 / (STAGES - 1) as f32;
            // The boss is the hardest of all.
            let boss = if j.stage + 1 == STAGES { 1.2 } else { 1.0 };
            self.fight.handicap(1, health * boss, power);
            self.ai = Ai::new(j.level, progress, self.seed);
        } else {
            self.arena = (self.arena + 1) % STAGES;
            self.fight = Fight::new(self.at, self.arena);
        }
        self.go(State::Fight);
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Continue => {
                if let Some(j) = self.save.journey {
                    self.journey = j;
                    self.story = true;
                    self.go(State::Card);
                }
            }
            Action::Story => self.go(State::Heroes),
            Action::Hero(hero) => {
                self.journey.hero = hero;
                self.go(State::Levels);
            }
            Action::Level(level) => {
                self.journey.level = level;
                self.journey.stage = 0;
                self.story = true;
                self.save.journey = Some(self.journey);
                self.save.store();
                self.go(State::Card);
            }
            Action::Versus => {
                self.story = false;
                self.locked = [false; 2];
                self.go(State::Pick);
            }
            Action::Go if self.state == State::Card => self.start(),
            Action::Go => self.go(State::Card),
            Action::Again => self.start(),
            Action::Resume => self.go(State::Fight),
            Action::Keys => self.go(State::Keys),
            Action::Greats => self.go(State::Greats),
            Action::Menu => self.go(State::Menu),
            Action::Language => {
                self.lang = if self.lang == Lang::Id {
                    Lang::En
                } else {
                    Lang::Id
                }
            }
            Action::Sound => {
                self.save.sound = !self.save.sound;
                self.save.store();
                self.sound.set_on(self.save.sound);
                self.hear(Sfx::Choose);
            }
            Action::Quit => self.quit = true,
        }
    }

    fn hear(&self, sfx: Sfx) {
        self.sound.play(sfx as usize);
    }

    /// A menu button was pressed.
    fn choose(&mut self, i: usize) {
        self.hear(Sfx::Choose);
        self.act(self.buttons[i].4);
    }

    /// The match is decided.
    fn finish(&mut self, winner: usize) {
        if self.story && winner == 0 {
            if self.journey.stage + 1 == STAGES {
                self.save.done[self.journey.hero][self.journey.level as usize] = true;
                self.save.journey = None;
                self.save.store();
                return self.go(State::Ending);
            }
            self.journey.stage += 1;
            self.save.journey = Some(self.journey);
            self.save.store();
        }
        self.go(State::Result(winner));
    }

    fn navigate(&mut self, events: &Events) {
        let at = |p: Option<(i32, i32)>| p.and_then(|(x, y)| canvas::hit(&self.buttons, x, y));
        let (over, clicked) = (at(events.pointer), at(events.click));
        if let Some(i) = over.or(clicked) {
            self.selected = i;
        }
        if let Some(i) = clicked {
            return self.choose(i);
        }
        for &key in &events.keys {
            let n = self.buttons.len();
            if n == 0 {
                return;
            }
            let any = |i: usize| KEYS.iter().any(|k| k[i].contains(&key));
            if any(0) || any(2) {
                self.selected = (self.selected + n - 1) % n;
                self.hear(Sfx::Move);
            } else if any(1) || any(3) {
                self.selected = (self.selected + 1) % n;
                self.hear(Sfx::Move);
            } else if any(4) || x11::ENTER.contains(&key) || key == ' ' as u32 {
                return self.choose(self.selected.min(n - 1));
            } else if key == x11::ESCAPE {
                return match self.state {
                    State::Menu => self.quit = true,
                    State::Paused => self.go(State::Fight),
                    State::Levels => self.go(State::Heroes),
                    _ => self.go(State::Menu),
                };
            }
        }
    }

    /// Both players choose a fighter.
    fn pick(&mut self, events: &Events) {
        if events.keys.contains(&x11::ESCAPE) {
            return self.go(State::Menu);
        }
        for p in 0..2 {
            let pressed = std::mem::take(&mut self.pads[p].pressed);
            if pressed[4] {
                self.locked[p] = !self.locked[p];
                self.hear(Sfx::Choose);
            }
            if !self.locked[p] {
                let at = self.at[p];
                let row = COUNT / 2;
                self.at[p] = if pressed[0] {
                    (at + COUNT - 1) % COUNT
                } else if pressed[1] {
                    (at + 1) % COUNT
                } else if pressed[2] || pressed[3] {
                    (at + row) % COUNT
                } else {
                    at
                };
                if self.at[p] != at {
                    self.hear(Sfx::Move);
                }
            }
        }
        if self.locked == [true; 2] {
            self.start();
        }
    }

    fn play(&mut self, events: &Events, ticks: u32) {
        if events.lost_focus || events.keys.contains(&x11::ESCAPE) {
            return self.go(State::Paused);
        }
        for _ in 0..ticks {
            let inputs = if self.story {
                [
                    self.pads[0].or(&self.pads[1]).input(),
                    self.ai.think(&self.fight, 1),
                ]
            } else {
                [self.pads[0].input(), self.pads[1].input()]
            };
            for pad in &mut self.pads {
                pad.pressed = [false; 8];
            }
            self.fight.step(inputs);
            for &sfx in &self.fight.sounds {
                self.hear(sfx);
            }
            if let Phase::Over(winner) = self.fight.phase {
                return self.finish(winner);
            }
        }
    }

    fn draw(&mut self, c: &mut Canvas, art: &Art) {
        let (lang, on, t) = (self.lang, self.selected, self.ticks);
        if matches!(self.state, State::Fight | State::Paused | State::Result(_)) {
            view::scene(c, art, &self.fight, lang);
        }
        self.buttons = match self.state {
            State::Menu => view::menu(c, art, lang, on, &self.save, t),
            State::Keys => view::keys(c, art, lang, on),
            State::Greats => view::greats(c, art, lang, on),
            State::Heroes => view::heroes(c, art, lang, on, &self.save, t),
            State::Levels => view::levels(c, art, lang, on, self.journey.hero),
            State::Card => view::card(c, art, lang, on, self.journey),
            State::Pick => {
                view::pick(c, art, lang, self.at, self.locked, t);
                Vec::new()
            }
            State::Fight => Vec::new(),
            State::Paused => view::pause(c, lang, on),
            State::Result(winner) => view::result(c, lang, on, &self.fight, winner, self.story),
            State::Ending => view::ending(c, art, lang, on, self.journey.hero, self.journey.level),
        };
    }
}

pub fn run(fullscreen: bool) -> Result<(), Box<dyn Error>> {
    let icon = x11::net_wm_icon(
        include_bytes!("../assets/icon-16.argb"),
        include_bytes!("../assets/icon-32.argb"),
    );
    let mut screen = Screen::open("Ruztpi Laga", "rlaga\0Rlaga\0", &icon, W, H, fullscreen)?;
    let mut canvas = Canvas::new();
    let art = Art::new();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32);
    let mut app = App::new(Save::load(), seed);
    app.sound.set_on(app.save.sound);
    let mut next = Instant::now();
    let (mut frames, mut since, mut fps) = (0u32, Instant::now(), 0u32);
    while !app.quit {
        // On a slow machine frames are skipped, so the fight keeps its speed.
        let mut ticks = 1;
        next += TICK;
        while next < Instant::now() && ticks < 4 {
            next += TICK;
            ticks += 1;
        }
        next = next.max(Instant::now());
        app.ticks = app.ticks.wrapping_add(ticks);

        let events = screen.poll()?;
        if events.quit {
            break;
        }
        for &key in &events.keys {
            match key {
                x11::F3 => app.show_fps = !app.show_fps,
                k if k == 'm' as u32 => app.act(Action::Sound),
                x11::F7 => app.act(Action::Language),
                x11::F11 => screen.toggle_fullscreen()?,
                _ => {}
            }
        }
        for (pad, keys) in app.pads.iter_mut().zip(&KEYS) {
            pad.read(keys, &screen, &events);
        }
        match app.state {
            State::Fight => app.play(&events, ticks),
            State::Pick => app.pick(&events),
            _ => app.navigate(&events),
        }
        app.draw(&mut canvas, &art);
        frames += 1;
        if since.elapsed() >= Duration::from_secs(1) {
            (fps, frames, since) = (frames, 0, Instant::now());
        }
        if app.show_fps {
            canvas.rect(0, H as i32 - 11, 44, 11, 0);
            canvas.text(2, H as i32 - 9, 1, 0xffffff, &format!("{fps} FPS"));
        }
        screen.present(&canvas.px)?;
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    Ok(())
}

/// Lets the computer play itself without a window and prints the time per frame.
pub fn bench() {
    let mut canvas = Canvas::new();
    let start = Instant::now();
    let art = Art::new();
    println!("{:.0} ms to paint", start.elapsed().as_secs_f32() * 1000.0);
    let mut g = Fight::new([0, 1], 0);
    let mut ai = [Ai::new(Level::Hard, 1.0, 3), Ai::new(Level::Hard, 1.0, 11)];
    let start = Instant::now();
    for _ in 0..600 {
        let inputs = [ai[0].think(&g, 0), ai[1].think(&g, 1)];
        g.step(inputs);
        view::scene(&mut canvas, &art, &g, Lang::Id);
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0 / 600.0;
    println!("{ms:.2} ms per frame");
}
