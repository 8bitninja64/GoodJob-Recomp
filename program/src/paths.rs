//! Where the program keeps its files.

use std::path::{Path, PathBuf};

/// The program's own folder.
pub fn program() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."))
}

/// Everything made for this player: game code, saves, caches.
pub fn user() -> PathBuf {
    std::env::var_os("GOODJOB_USER").filter(|v| !v.is_empty()).map_or_else(|| program().join("user"), PathBuf::from)
}

/// What the setup works with; part of the release.
pub fn setup() -> PathBuf {
    program().join("setup")
}

pub fn code() -> PathBuf {
    user().join("code")
}

pub fn code_file() -> PathBuf {
    code().join(if cfg!(windows) { "goodjob-code.dll" } else { "goodjob-code.so" })
}

/// Written last: its text says what the code was made with.
pub fn ready() -> PathBuf {
    code().join("ready.txt")
}

pub fn game() -> PathBuf {
    user().join("game")
}

pub fn launcher() -> PathBuf {
    user().join("launcher")
}

/// Messages go to `logs/goodjob.log`, the last start's stay beside it. `GOODJOB_LOG=0` leaves them on the console.
pub fn start_log() {
    if std::env::var("GOODJOB_LOG").is_ok_and(|v| v == "0") {
        return;
    }
    let dir = program().join("logs");
    let file = dir.join("goodjob.log");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::rename(&file, dir.join("goodjob-previous.log"));
    if let Ok(f) = std::fs::File::create(&file) {
        crate::system::errors_to(f);
    }
    eprintln!("{} {}", crate::NAME, env!("CARGO_PKG_VERSION"));
}

/// Points the runtime at the player's folder. What is set already stays (tests use that).
pub fn set_environment() {
    let set = |name: &str, value: std::ffi::OsString| {
        if std::env::var_os(name).is_none() {
            // Before the runtime starts any thread.
            unsafe { std::env::set_var(name, value) };
        }
    };
    let cache = user().join("cache");
    let _ = std::fs::create_dir_all(&cache);
    set("KIRIKAE_SAVES", user().join("saves").into());
    set("KIRIKAE_CACHE", cache.into());
    set("KIRIKAE_TITLE", crate::NAME.into());
    set("GOODJOB_ART", launcher().into());
    // Notes for the port's developers.
    set("KIRIKAE_COVERAGE", "0".into());
    set("KIRIKAE_PROFILE", "0".into());
}
