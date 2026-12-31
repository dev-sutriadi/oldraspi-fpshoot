//! Ruztpi Angkasa: a side-scrolling shooter with a hangar for upgrades.

mod app;
mod art;
mod game;
mod save;
mod shop;
mod sound;
mod view;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") {
        println!("rangkasa {}", env!("CARGO_PKG_VERSION"));
    } else if has("--bench") {
        app::bench();
    } else if let Err(e) = app::run(has("--fullscreen")) {
        eprintln!("rangkasa: {e} (X11 jalan dan DISPLAY terisi?)");
        std::process::exit(1);
    }
}
