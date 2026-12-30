//! Screens and the main loop.

use crate::game::{Game, Input, Mission, MISSIONS};
use crate::hunt::{self, Hunt};
use crate::hunt_view;
use crate::render::{self, Action, Art, Button, Canvas, Report, H, W};
use crate::save::Save;
use crate::text::Lang;
use crate::x11::{self, Events, Screen};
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
    game: Game,
    /// Set while the hunting game is being played instead of a mission.
    hunt: Option<Hunt>,
    /// The menu shows the hunting places.
    hunting: bool,
    save: Save,
    lang: Lang,
    buttons: Vec<Button>,
    selected: usize,
    /// Columns cast per ray: 2 on slow machines.
    step: usize,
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

    fn brief_hunt(&mut self, stage: usize) {
        self.hunt = Some(Hunt::new(stage, seed()));
        self.go(State::Briefing, 0);
    }

    fn brief(&mut self, mission: usize) {
        self.hunt = None;
        self.game = Game::new(Mission::ALL[mission], seed());
        self.go(State::Briefing, 0);
    }

    fn act(&mut self, action: Action) {
        let mission = self.game.mission.index();
        let stage = self.hunt.as_ref().map(|h| h.stage);
        match action {
            Action::Mission(i) => self.brief(i),
            Action::Start | Action::Resume => self.go(State::Playing, 0),
            Action::Retry => {
                match stage {
                    Some(stage) => self.hunt = Some(Hunt::new(stage, seed())),
                    None => self.game = Game::new(self.game.mission, seed()),
                }
                self.go(State::Playing, 0);
            }
            Action::Menu => self.go(State::Menu, stage.unwrap_or(mission)),
            Action::Place(i) => self.brief_hunt(i),
            Action::Tab => {
                self.hunting = !self.hunting;
                // Keep the switch selected.
                self.go(State::Menu, MISSIONS + 4);
            }
            Action::Softer | Action::Sharper => {
                let s = self.save.sensitivity;
                self.save.sensitivity = if action == Action::Softer {
                    s - 1
                } else {
                    s + 1
                }
                .clamp(1, 20);
                self.save.store();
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

    /// Mouse and keyboard on a menu screen.
    fn navigate(&mut self, events: &Events) {
        if let Some(i) = events
            .pointer
            .and_then(|(x, y)| render::hit(&self.buttons, x, y))
        {
            self.selected = i;
        }
        if let Some(i) = events
            .click
            .and_then(|(x, y)| render::hit(&self.buttons, x, y))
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
                    && ('1' as u32..='5' as u32).contains(&k) =>
                {
                    let i = (k - '1' as u32) as usize;
                    return if self.hunting {
                        self.brief_hunt(i)
                    } else {
                        self.brief(i)
                    };
                }
                _ => {}
            }
        }
    }

    fn play(&mut self, events: &Events, screen: &Screen, dt: f32) {
        if events.lost_focus || events.keys.contains(&x11::ESCAPE) {
            return self.go(State::Paused, 0);
        }
        if let Some(hunt) = &mut self.hunt {
            let input = hunt::Input {
                dx: events.dx as f32,
                dy: events.dy as f32,
                click: events.click.is_some(),
                reload: events.keys.contains(&('r' as u32)),
            };
            hunt.step(&input, dt, self.save.sensitivity);
            if hunt.over {
                let outcome = hunt.outcome();
                let record = self
                    .save
                    .record_hunt(hunt.stage, outcome.score, outcome.stars);
                self.save.store();
                self.go(State::Results(Report { outcome, record }), 0);
            }
            return;
        }
        let mut input = Input {
            forward: screen.down(&['w' as u32, x11::UP]),
            back: screen.down(&['s' as u32, x11::DOWN]),
            left: screen.down(&['a' as u32, x11::LEFT]),
            right: screen.down(&['d' as u32, x11::RIGHT]),
            run: screen.down(&x11::SHIFT),
            dx: events.dx as f32,
            dy: events.dy as f32,
            click: events.click.is_some(),
            held: events.held,
            ..Input::default()
        };
        for &key in &events.keys {
            match key {
                k if k == 'r' as u32 => input.reload = true,
                k if k == 'e' as u32 => input.interact = true,
                k if k == '1' as u32 || k == x11::KEYPAD_1 => input.weapon = Some(0),
                k if k == '2' as u32 || k == x11::KEYPAD_1 + 1 => input.weapon = Some(1),
                _ => {}
            }
        }
        self.game.step(&input, dt, self.save.sensitivity);
        if self.game.over {
            let mission = self.game.mission.index().min(MISSIONS - 1);
            let outcome = self.game.outcome();
            let record = self.save.record(mission, outcome.score, outcome.stars);
            self.save.store();
            self.go(State::Results(Report { outcome, record }), 0);
        }
    }

    fn draw(&mut self, canvas: &mut Canvas, art: &Art) {
        let lang = self.lang;
        if !matches!(self.state, State::Menu) {
            match &self.hunt {
                Some(hunt) => {
                    hunt_view::scene(canvas, hunt, lang);
                    hunt_view::hud(canvas, hunt, lang);
                }
                None => {
                    render::world(canvas, art, &self.game, self.step);
                    render::hud(canvas, art, &self.game, lang);
                }
            }
        }
        let selected = self.selected;
        self.buttons = match (&self.state, &self.hunt) {
            (State::Menu, _) => render::menu(canvas, lang, selected, &self.save, self.hunting),
            (State::Briefing, Some(hunt)) => hunt_view::briefing(canvas, lang, hunt, selected),
            (State::Briefing, None) => {
                render::briefing(canvas, lang, self.game.mission.index(), selected)
            }
            (State::Playing, _) => Vec::new(),
            (State::Paused, _) => render::pause(canvas, lang, selected, self.save.sensitivity),
            (State::Results(r), Some(hunt)) => hunt_view::results(canvas, lang, hunt, r, selected),
            (State::Results(r), None) => render::results(canvas, lang, &self.game, r, selected),
        };
    }
}

pub fn run(fullscreen: bool) -> Result<(), Box<dyn Error>> {
    let mut screen = Screen::open("Ruztpi Arena", W, H, fullscreen)?;
    let art = Art::new();
    let mut canvas = Canvas::new();
    let mut app = App {
        state: State::Menu,
        game: Game::new(Mission::Aim, seed()),
        hunt: None,
        hunting: false,
        save: Save::load(),
        lang: Lang::from_env(),
        buttons: Vec::new(),
        selected: 0,
        step: 1,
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
                x11::F2 => app.step = 3 - app.step,
                x11::F3 => app.show_fps = !app.show_fps,
                x11::F7 => app.act(Action::Language),
                x11::F11 => screen.toggle_fullscreen()?,
                _ => {}
            }
        }
        if matches!(app.state, State::Playing) {
            app.play(&events, &screen, dt);
        } else {
            app.navigate(&events);
        }
        screen.grab(matches!(app.state, State::Playing))?;
        app.draw(&mut canvas, &art);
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

/// Draws the arena without a window and prints the time per frame.
pub fn bench() {
    let art = Art::new();
    let mut canvas = Canvas::new();
    let mut game = Game::new(Mission::Arena, 1);
    for step in [1, 2] {
        let start = Instant::now();
        for _ in 0..200 {
            game.angle += 0.0314;
            render::world(&mut canvas, &art, &game, step);
            render::hud(&mut canvas, &art, &game, Lang::Id);
        }
        let ms = start.elapsed().as_secs_f32() * 1000.0 / 200.0;
        println!("step {step}: {ms:.2} ms per frame");
    }
    let mut hunt = Hunt::new(0, 1);
    let start = Instant::now();
    for _ in 0..200 {
        hunt.step(
            &hunt::Input {
                dx: 4.0,
                ..Default::default()
            },
            0.033,
            8,
        );
        hunt_view::scene(&mut canvas, &hunt, Lang::Id);
        hunt_view::hud(&mut canvas, &hunt, Lang::Id);
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0 / 200.0;
    println!("hunt: {ms:.2} ms per frame");
}
