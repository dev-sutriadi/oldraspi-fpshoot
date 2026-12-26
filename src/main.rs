//! Ruztpi Arena: a small first-person shooter that trains mouse and keyboard.

mod app;
mod font;
mod game;
mod maps;
mod render;
mod ruztpi;
mod save;
mod sprites;
mod text;
mod x11;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") {
        println!("rarena {}", env!("CARGO_PKG_VERSION"));
    } else if has("--bench") {
        app::bench();
    } else if let Err(e) = app::run(has("--fullscreen")) {
        eprintln!("rarena: {e} (X11 jalan dan DISPLAY terisi?)");
        std::process::exit(1);
    }
}
