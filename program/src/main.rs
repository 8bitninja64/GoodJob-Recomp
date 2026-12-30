//! Good Job! as a program for players: it holds the runtime and the recompiler, but nothing of the game.
//!
//!   GoodJob --version                      prints the name and version
//!   GoodJob --prepare --game=<folder>      makes the game's code from the player's own copy, once
//!   GoodJob                                opens the launcher, or starts the game (docs/LAUNCHER.md)
//!
//! Everything made on the PC goes to `user` beside the program (or `GOODJOB_USER`).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod art;
mod module;
mod paths;
mod prepare;
mod sha256;
mod system;

use goodjob_plugin::launcher;

const NAME: &str = "Good Job!";

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    if args.iter().any(|a| a == "--version") {
        system::use_console();
        println!("{NAME} {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--prepare") {
        system::use_console();
        // The path as the system gave it: it need not be valid Unicode.
        let game = std::env::args_os().skip(1).find_map(|a| system::value_of(&a, "--game="));
        std::process::exit(prepare::main(game));
    }
    if let Some(a) = args.iter().find(|a| !a.starts_with("--game=")) {
        system::use_console();
        eprintln!("{NAME}: unknown option {a}\n  GoodJob --version\n  GoodJob --prepare --game=<folder with exefs and romfs>\n  GoodJob");
        std::process::exit(2);
    }
    if launcher::open_instead_of_game() {
        return;
    }
    play()
}

fn play() -> ! {
    paths::start_log();
    if let Err(why) = prepare::check_ready() {
        fail(&why);
    }
    let code = match module::load(&paths::code_file()) {
        Ok(code) => code,
        Err(e) => fail(&format!("The game code cannot be loaded ({e}). Set the game up again.")),
    };
    let exe = match prepare::game_files() {
        Ok(exe) => exe,
        Err(e) => fail(&format!("The prepared game files cannot be read ({e}). Set the game up again.")),
    };
    paths::set_environment();
    kirikae_rt::mem::use_direct();
    goodjob_plugin::install();
    kirikae_rt::process::executable_main(&exe, code)
}

/// Ends with a message the player can see.
fn fail(why: &str) -> ! {
    eprintln!("{NAME}: {why}");
    system::message(NAME, why);
    std::process::exit(3)
}
