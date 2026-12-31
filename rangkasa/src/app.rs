//! Screens and the main loop.

use crate::art::Art;
use crate::game::{Game, Input, TOP};
use crate::save::Save;
use crate::shop::Loadout;
use crate::sound::{Sfx, CLIPS};
use crate::view::{self, Action, Button};
use ruztpi_common::canvas::{self, Canvas, H, W};
use ruztpi_common::lang::Lang;
use ruztpi_common::sound::Sound;
use ruztpi_common::x11::{self, Events, Screen};
use std::error::Error;
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(33);

#[derive(Clone, Copy, PartialEq)]
enum State {
    Menu,
    Hangar,
    Playing,
    Paused,
    Results { record: bool },
}

struct App {
    state: State,
    sound: Sound,
    game: Game,
    save: Save,
    lang: Lang,
    buttons: Vec<Button>,
    selected: usize,
    /// Sector chosen in the menu.
    sector: u32,
    tab: usize,
    auto_fire: bool,
    /// The pen or mouse steers, until a direction key is used.
    pointing: bool,
    pointer: (i32, i32),
    /// Screen time, for the sky behind the menu.
    time: f32,
    show_fps: bool,
    quit: bool,
}

fn seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32)
}

impl App {
    fn new(save: Save) -> Self {
        Self {
            state: State::Menu,
            sound: Sound::new(CLIPS),
            game: Game::new(Loadout::of(&save), save.sector, seed()),
            sector: save.sector,
            save,
            lang: Lang::from_env(),
            buttons: Vec::new(),
            selected: 0,
            tab: 0,
            auto_fire: true,
            pointing: false,
            pointer: (-1, -1),
            time: 0.0,
            show_fps: false,
            quit: false,
        }
    }

    fn go(&mut self, state: State) {
        self.state = state;
        self.selected = 0;
        self.buttons.clear();
    }

    fn launch(&mut self, sector: u32) {
        self.game = Game::new(Loadout::of(&self.save), sector, seed());
        self.pointing = false;
        self.go(State::Playing);
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Launch => self.launch(self.sector),
            Action::Retry => self.launch(self.game.sector),
            Action::Earlier => self.sector = self.sector.saturating_sub(1).max(1),
            Action::Later => self.sector = (self.sector + 1).min(self.save.sector),
            Action::Hangar => self.go(State::Hangar),
            Action::Tab(tab) => self.tab = tab,
            Action::Choose(item) => {
                if self.save.choose(item) {
                    self.sound.play(Sfx::Power as usize);
                    self.save.store();
                }
            }
            Action::Resume => self.go(State::Playing),
            Action::Menu => {
                // Leaving a round keeps what was picked up.
                if self.state == State::Paused {
                    self.bank();
                }
                self.go(State::Menu);
            }
            Action::Sound => {
                self.save.sound = !self.save.sound;
                self.save.store();
                self.sound.set_on(self.save.sound);
                self.sound.play(Sfx::Coin as usize);
            }
            Action::Language => {
                self.lang = if self.lang == Lang::Id {
                    Lang::En
                } else {
                    Lang::Id
                }
            }
            Action::Quit => self.quit = true,
        }
    }

    /// Moves what the round earned into the save; true for a new best score.
    fn bank(&mut self) -> bool {
        self.save.credits = self.save.credits.saturating_add(self.game.credits);
        self.game.credits = 0;
        let record = self.game.score > self.save.best;
        self.save.best = self.save.best.max(self.game.score);
        if self.game.won {
            self.save.sector = self.save.sector.max(self.game.sector + 1);
            self.sector = self.game.sector + 1;
        }
        self.save.store();
        record
    }

    /// Mouse and keyboard on a menu screen.
    fn navigate(&mut self, events: &Events) {
        if let Some(i) = events
            .pointer
            .and_then(|(x, y)| canvas::hit(&self.buttons, x, y))
        {
            self.selected = i;
        }
        if let Some(i) = events
            .click
            .and_then(|(x, y)| canvas::hit(&self.buttons, x, y))
        {
            self.selected = i;
            let kept = (self.state, self.selected);
            self.act(self.buttons[i].4);
            if self.state == kept.0 {
                self.selected = kept.1;
            }
            return;
        }
        for &key in &events.keys {
            let n = self.buttons.len();
            if n == 0 {
                return;
            }
            match key {
                x11::UP | x11::LEFT => self.selected = (self.selected + n - 1) % n,
                x11::DOWN | x11::RIGHT => self.selected = (self.selected + 1) % n,
                k if x11::ENTER.contains(&k) || k == ' ' as u32 => {
                    return self.act(self.buttons[self.selected.min(n - 1)].4);
                }
                x11::ESCAPE => {
                    return match self.state {
                        State::Menu => self.quit = true,
                        State::Paused => self.act(Action::Resume),
                        _ => self.act(Action::Menu),
                    };
                }
                _ => {}
            }
        }
    }

    fn play(&mut self, events: &Events, direction: (f32, f32), space: bool, dt: f32) {
        let inside = |p: Option<(i32, i32)>, (x, y, w, h): (i32, i32, i32, i32)| {
            p.is_some_and(|(px, py)| px >= x && px < x + w && py >= y && py < y + h)
        };
        if events.lost_focus
            || events.keys.contains(&x11::ESCAPE)
            || events.keys.contains(&('p' as u32))
            || inside(events.click, view::PAUSE_AREA)
        {
            return self.go(State::Paused);
        }
        if events.keys.contains(&('t' as u32)) {
            self.auto_fire = !self.auto_fire;
        }
        // A click or a real movement hands the ship to the pointer.
        let moved = events.at != self.pointer && self.pointer != (-1, -1);
        self.pointer = events.at;
        if moved || events.click.is_some() {
            self.pointing = true;
        }
        if direction != (0.0, 0.0) {
            self.pointing = false;
        }
        let at = (events.at.0 as f32, (events.at.1 as f32).max(TOP));
        let input = Input {
            dx: direction.0,
            dy: direction.1,
            target: self.pointing.then_some(at),
            fire: self.auto_fire || events.held || space,
            bomb: events.right_click
                || events.keys.contains(&('x' as u32))
                || events.keys.contains(&('b' as u32))
                || inside(events.click, view::BOMB_AREA),
        };
        self.game.step(&input, dt);
        for &sfx in &self.game.sounds {
            self.sound.play(sfx as usize);
        }
        if self.game.over() {
            let record = self.bank();
            self.go(State::Results { record });
        }
    }

    fn draw(&mut self, canvas: &mut Canvas, art: &Art) {
        let (lang, selected) = (self.lang, self.selected);
        match self.state {
            State::Menu | State::Hangar => view::sky(canvas, art, self.sector, self.time),
            _ => view::scene(canvas, &self.game, art, lang),
        }
        self.buttons = match self.state {
            State::Menu => view::menu(canvas, art, lang, selected, &self.save, self.sector),
            State::Hangar => view::hangar(canvas, art, lang, selected, &self.save, self.tab),
            State::Playing => Vec::new(),
            State::Paused => view::pause(canvas, lang, selected),
            State::Results { record } => view::results(canvas, lang, &self.game, record, selected),
        };
    }
}

pub fn run(fullscreen: bool) -> Result<(), Box<dyn Error>> {
    let icon = x11::net_wm_icon(
        include_bytes!("../assets/icon-16.argb"),
        include_bytes!("../assets/icon-32.argb"),
    );
    let mut screen = Screen::open(
        "Ruztpi Angkasa",
        "rangkasa\0Rangkasa\0",
        &icon,
        W,
        H,
        fullscreen,
    )?;
    let mut canvas = Canvas::new();
    let art = Art::new();
    let mut app = App::new(Save::load());
    app.sound.set_on(app.save.sound);
    let mut last = Instant::now();
    let (mut frames, mut since, mut fps) = (0u32, Instant::now(), 0u32);
    while !app.quit {
        let started = Instant::now();
        let dt = started.duration_since(last).as_secs_f32().min(0.1);
        last = started;
        app.time += dt;
        let events = screen.poll()?;
        if events.quit {
            break;
        }
        for &key in &events.keys {
            match key {
                x11::F3 => app.show_fps = !app.show_fps,
                x11::F7 => app.act(Action::Language),
                k if k == 'm' as u32 => app.act(Action::Sound),
                x11::F11 => screen.toggle_fullscreen()?,
                _ => {}
            }
        }
        if app.state == State::Playing {
            let axis = |less: [u32; 2], more: [u32; 2]| {
                f32::from(u8::from(screen.down(&more))) - f32::from(u8::from(screen.down(&less)))
            };
            let direction = (
                axis([x11::LEFT, 'a' as u32], [x11::RIGHT, 'd' as u32]),
                axis([x11::UP, 'w' as u32], [x11::DOWN, 's' as u32]),
            );
            app.play(&events, direction, screen.down(&[' ' as u32]), dt);
        } else {
            app.navigate(&events);
        }
        // No pointer in the arena; it comes back over the bar on top, where
        // the bomb and pause buttons are.
        screen.hide_cursor(app.state == State::Playing && events.at.1 >= TOP as i32)?;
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
        std::thread::sleep(FRAME.saturating_sub(started.elapsed()));
    }
    // Closing the window in a round keeps the coins.
    if matches!(app.state, State::Playing | State::Paused) {
        app.bank();
    }
    Ok(())
}

/// Draws a busy round without a window and prints the time per frame.
pub fn bench() {
    let mut canvas = Canvas::new();
    let art = Art::new();
    let save = Save::default();
    let mut game = Game::new(Loadout::of(&save), 3, 1);
    let start = Instant::now();
    for _ in 0..600 {
        let input = Input {
            fire: true,
            ..Default::default()
        };
        game.step(&input, 0.033);
        view::scene(&mut canvas, &game, &art, Lang::Id);
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0 / 600.0;
    println!("{ms:.2} ms per frame");
}
