//! Ruztpi Shoot: a 2D hunt for venomous animals that leaves protected ones alone.

mod app;
mod hunt;
mod hunt_art;
mod save;
mod view;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") {
        println!("rshoot {}", env!("CARGO_PKG_VERSION"));
    } else if has("--bench") {
        app::bench();
    } else if let Err(e) = app::run(has("--fullscreen")) {
        eprintln!("rshoot: {e} (X11 jalan dan DISPLAY terisi?)");
        std::process::exit(1);
    }
}
