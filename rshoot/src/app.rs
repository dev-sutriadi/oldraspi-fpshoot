//! Screens and the main loop.

use crate::hunt::{Hunt, Input, STAGES, VIEW_H, VIEW_W};
use crate::save::Save;
use crate::view::{self, Action, Button, Report};
use ruztpi_common::canvas::{self, Canvas, H, W};
use ruztpi_common::lang::Lang;
use ruztpi_common::x11::{self, Events, Screen};
use std::error::Error;
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(33);

enum State {
    Menu,
    Briefing,
    Playing,
    Paused,
    Results(Report),
}

struct App {
    state: State,
    hunt: Hunt,
    save: Save,
    lang: Lang,
    buttons: Vec<Button>,
    selected: usize,
    show_fps: bool,
    quit: bool,
}

fn seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32)
}

impl App {
    fn go(&mut self, state: State, selected: usize) {
        self.state = state;
        self.selected = selected;
        self.buttons.clear();
    }

    fn brief(&mut self, stage: usize) {
        self.hunt = Hunt::new(stage, seed());
        self.go(State::Briefing, 0);
    }

    fn act(&mut self, action: Action) {
        let stage = self.hunt.stage;
        match action {
            Action::Place(i) => self.brief(i),
            Action::Start | Action::Resume => self.go(State::Playing, 0),
            Action::Retry => {
                self.hunt = Hunt::new(stage, seed());
                self.go(State::Playing, 0);
            }
            Action::Menu => self.go(State::Menu, stage),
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
            self.act(self.buttons[i].4);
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
                k if matches!(self.state, State::Menu)
                    && ('1' as u32..'1' as u32 + STAGES as u32).contains(&k) =>
                {
                    return self.brief((k - '1' as u32) as usize);
                }
                _ => {}
            }
        }
    }

    fn play(&mut self, events: &Events, lock: bool, dt: f32) {
        let touched = |(x, y, w, h): (i32, i32, i32, i32)| {
            events
                .click
                .is_some_and(|(px, py)| px >= x && px < x + w && py >= y && py < y + h)
        };
        if events.lost_focus || events.keys.contains(&x11::ESCAPE) || touched(view::PAUSE_AREA) {
            return self.go(State::Paused, 0);
        }
        let inside =
            |(x, y): (i32, i32)| (x.clamp(0, VIEW_W - 1) as f32, y.clamp(0, VIEW_H - 1) as f32);
        let input = Input {
            pointer: inside(events.at),
            click: events.click.filter(|&(_, y)| y < VIEW_H).map(inside),
            held: events.held,
            reload: events.right_click
                || events.keys.contains(&('r' as u32))
                || touched(view::AMMO_AREA),
            lock,
        };
        self.hunt.step(&input, dt);
        if self.hunt.over {
            let outcome = self.hunt.outcome();
            let record = self
                .save
                .record(self.hunt.stage, outcome.score, outcome.stars);
            self.save.store();
            self.go(State::Results(Report { outcome, record }), 0);
        }
    }

    fn draw(&mut self, canvas: &mut Canvas) {
        let (lang, selected) = (self.lang, self.selected);
        if !matches!(self.state, State::Menu) {
            view::scene(canvas, &self.hunt, lang);
            view::hud(canvas, &self.hunt, lang);
        }
        self.buttons = match &self.state {
            State::Menu => view::menu(canvas, lang, selected, &self.save),
            State::Briefing => view::briefing(canvas, lang, &self.hunt, selected),
            State::Playing => Vec::new(),
            State::Paused => view::pause(canvas, lang, selected),
            State::Results(r) => view::results(canvas, lang, &self.hunt, r, selected),
        };
    }
}

pub fn run(fullscreen: bool) -> Result<(), Box<dyn Error>> {
    let icon = x11::net_wm_icon(
        include_bytes!("../assets/icon-16.argb"),
        include_bytes!("../assets/icon-32.argb"),
    );
    let mut screen = Screen::open("Ruztpi Shoot", "rshoot\0Rshoot\0", &icon, W, H, fullscreen)?;
    let mut canvas = Canvas::new();
    let mut app = App {
        state: State::Menu,
        hunt: Hunt::new(0, seed()),
        save: Save::load(),
        lang: Lang::from_env(),
        buttons: Vec::new(),
        selected: 0,
        show_fps: false,
        quit: false,
    };
    let mut last = Instant::now();
    let (mut frames, mut since, mut fps) = (0u32, Instant::now(), 0u32);
    while !app.quit {
        let started = Instant::now();
        let dt = started.duration_since(last).as_secs_f32().min(0.1);
        last = started;
        let events = screen.poll()?;
        if events.quit {
            break;
        }
        for &key in &events.keys {
            match key {
                x11::F3 => app.show_fps = !app.show_fps,
                x11::F7 => app.act(Action::Language),
                x11::F11 => screen.toggle_fullscreen()?,
                _ => {}
            }
        }
        if matches!(app.state, State::Playing) {
            app.play(&events, screen.down(&x11::SHIFT), dt);
        } else {
            app.navigate(&events);
        }
        screen.aim_cursor(matches!(app.state, State::Playing))?;
        app.draw(&mut canvas);
        frames += 1;
        if since.elapsed() >= Duration::from_secs(1) {
            (fps, frames, since) = (frames, 0, Instant::now());
        }
        if app.show_fps {
            canvas.rect(0, 0, 44, 11, 0);
            canvas.text(2, 2, 1, 0xffffff, &format!("{fps} FPS"));
        }
        screen.present(&canvas.px)?;
        std::thread::sleep(FRAME.saturating_sub(started.elapsed()));
    }
    Ok(())
}

/// Draws a round without a window and prints the time per frame.
pub fn bench() {
    let mut canvas = Canvas::new();
    let mut hunt = Hunt::new(0, 1);
    let start = Instant::now();
    for i in 0..200 {
        let pointer = (if i < 100 { 319.0 } else { 0.0 }, 100.0);
        hunt.step(
            &Input {
                pointer,
                ..Default::default()
            },
            0.033,
        );
        view::scene(&mut canvas, &hunt, Lang::Id);
        view::hud(&mut canvas, &hunt, Lang::Id);
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0 / 200.0;
    println!("{ms:.2} ms per frame");
}
