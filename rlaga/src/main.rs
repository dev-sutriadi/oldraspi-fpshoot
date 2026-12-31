//! Ruztpi Laga: a one on one fighting game for one or two players.

mod ai;
mod app;
mod art;
mod fight;
mod great;
mod roster;
mod save;
mod shield;
mod sound;
mod view;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") {
        println!("rlaga {}", env!("CARGO_PKG_VERSION"));
    } else if has("--bench") {
        app::bench();
    } else if let Err(e) = app::run(has("--fullscreen")) {
        eprintln!("rlaga: {e} (X11 jalan dan DISPLAY terisi?)");
        std::process::exit(1);
    }
}
