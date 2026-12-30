//! Good Job! hooks for the Kirikae runtime.
//!
//! Frame rate: the game asks the display for a swap interval of 2 (30 fps on the Switch). Its logic
//! runs on measured time (the level stopwatch keeps real time uncapped), so presenting every vsync
//! gives 60 fps without speeding the game up. Choose with `GOODJOB_FPS=60` or a `goodjob.cfg` next to
//! the executable containing `fps = 60`.
//!
//! Graphics (also from `goodjob.cfg`; an environment variable of the same meaning wins):
//! - `resolution_scale = 2` renders the screen-sized targets at 2x (3840x2160), `3` at 5760x3240, up to 8
//!   (`KIRIKAE_RES_SCALE`); the result is filtered down to the window, so it also smooths edges.
//! - `anisotropy = 16` raises texture filtering of mipmapped textures (`KIRIKAE_ANISOTROPY`).
//! - `shadows = 2` or `4` draws shadow maps at that many times the size (`KIRIKAE_SHADOW_SCALE`).
//! - `contact_shading = 50` (percent) darkens corners and where objects touch (`KIRIKAE_CONTACT_SHADING`).
//! - `picture = 21:9` or `32:9` shows more at the sides on wide screens (`KIRIKAE_DISPLAY_RES`); read once, at
//!   the start.
//! - `keep_aspect = 1` (default) keeps the picture's shape with black bars in other window shapes (`KIRIKAE_KEEP_ASPECT`).
//!
//! Frame queue: in 60 fps mode the game may be one finished frame ahead of the screen, which hides frames
//! that take a little longer; `frame_queue = 0` (`KIRIKAE_FRAME_QUEUE`) gives up that for one frame less
//! of input delay.
//!
//! CPU: `one_thread_per_core = 1` runs the game on one logical processor per physical core, so its main
//! thread never shares a core through SMT (`KIRIKAE_ONE_THREAD_PER_CORE`). Off by default: on a 6-core
//! laptop it gave under 1 fps in the busiest level and slightly longer worst frames.
//!
//! Button pictures (`pictures.rs`, `badge.rs`): `button_pictures = auto` (default) shows the buttons of the
//! controller or keyboard in use; `xbox`, `playstation`, `nintendo` and `keyboard` choose one, `original` keeps
//! the game's neutral pictures.
//!
//! Settings menu (`menu.rs`): F1, Home or both sticks pressed in. It changes the settings of a running game
//! and saves them in `goodjob.cfg`. F11 and Alt+Enter switch to full screen. The same settings are in the game's
//! own Settings screen under "Recomp Options" (`native.rs`; `GOODJOB_NO_GAME_OPTIONS=1` leaves that screen alone), with "Exit Game" below it; both menus ask before they exit.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kirikae_rt::games::{GameHooks, Overlay, install as install_hooks};
use kirikae_rt::process::Process;
use kirikae_rt::settings;

mod badge;
mod config;
pub mod launcher;
mod look;
mod menu;
mod native;
mod pictures;
mod text;

static FPS: AtomicU32 = AtomicU32::new(30);
static PICTURE: AtomicU32 = AtomicU32::new(0);
/// The shape the game was started with.
static STARTED_PICTURE: AtomicU32 = AtomicU32::new(0);
static SHOW_FPS: AtomicBool = AtomicBool::new(false);
/// The game keeps to one thread of each processor core: chosen, and as it was started.
static ONE_PER_CORE: AtomicBool = AtomicBool::new(false);
static STARTED_ONE_PER_CORE: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn fps() -> u32 {
    FPS.load(Relaxed)
}

pub(crate) fn set_fps(v: u32) {
    let v = if v >= 60 { v.min(240) } else { 30 };
    FPS.store(v, Relaxed);
    // 30 fps is every second blank of a 60 Hz screen, as on the Switch; faster modes show a frame per blank.
    settings::BLANK_RATE.set(v.max(60) as i32);
}

/// Picture shapes: their names and the widths the game draws, always 1080 high.
pub(crate) const PICTURES: [(&str, u32); 3] = [("16:9", 1920), ("21:9", 2560), ("32:9", 3840)];

/// Chosen shape, an index into `PICTURES`. The game takes it up at its next start.
pub(crate) fn picture() -> usize {
    PICTURE.load(Relaxed) as usize
}

pub(crate) fn set_picture(i: usize) {
    PICTURE.store(i.min(PICTURES.len() - 1) as u32, Relaxed);
}

pub(crate) fn started_picture() -> usize {
    STARTED_PICTURE.load(Relaxed) as usize
}

pub(crate) fn show_fps() -> bool {
    SHOW_FPS.load(Relaxed)
}

pub(crate) fn set_show_fps(on: bool) {
    SHOW_FPS.store(on, Relaxed);
}

pub(crate) fn one_per_core() -> bool {
    ONE_PER_CORE.load(Relaxed)
}

pub(crate) fn set_one_per_core(on: bool) {
    ONE_PER_CORE.store(on, Relaxed);
}

pub(crate) fn started_one_per_core() -> bool {
    STARTED_ONE_PER_CORE.load(Relaxed)
}

fn pace_interval(_p: &Process, asked: u32) -> u32 {
    if fps() >= 60 && asked == 2 { 1 } else { asked }
}

fn presented(_p: &Process) {
    FRAMES.fetch_add(1, Relaxed);
}

/// Drawn text in the corner: (words, window width, window height, picture).
type Label = (String, u32, u32, Arc<Overlay>);

fn overlays(width: u32, height: u32) -> Vec<Arc<Overlay>> {
    struct Corner {
        started: Instant,
        counted: (Instant, u64),
        rate: u64,
        drawn: Option<Label>,
    }
    static CORNER: Mutex<Option<Corner>> = Mutex::new(None);
    if width < 160 || height < 90 {
        return Vec::new();
    }
    let mut corner = CORNER.lock().unwrap();
    let now = Instant::now();
    let c = corner.get_or_insert_with(|| Corner { started: now, counted: (now, 0), rate: 0, drawn: None });
    let passed = now - c.counted.0;
    if passed >= Duration::from_millis(500) {
        let frames = FRAMES.load(Relaxed);
        c.rate = ((frames - c.counted.1) as f64 / passed.as_secs_f64()).round() as u64;
        c.counted = (now, frames);
    }
    let words = if now - c.started < Duration::from_secs(8) {
        "F1, Home or both sticks: settings".to_string()
    } else if show_fps() {
        format!("{} fps", c.rate)
    } else {
        String::new()
    };
    let mut out = Vec::new();
    if !words.is_empty() {
        if !matches!(&c.drawn, Some((t, w, h, _)) if *t == words && (*w, *h) == (width, height)) {
            c.drawn = Some((words.clone(), width, height, Arc::new(look::label_overlay(&words, width, height))));
        }
        out.extend(c.drawn.as_ref().map(|d| d.3.clone()));
    }
    out.extend(menu::overlay(width, height));
    out
}

/// Copies a `goodjob.cfg` setting into the runtime's environment variable unless that is already set.
fn setting(key: &str, var: &str, default: Option<&str>) {
    if std::env::var_os(var).is_some() {
        return;
    }
    if let Some(v) = config::value(key).or_else(|| default.map(str::to_string)) {
        // Runs in `install`, before the runtime starts any thread or reads these variables.
        unsafe { std::env::set_var(var, v) };
    }
}

/// Takes the settings from `goodjob.cfg` and the environment.
fn load() {
    setting("resolution_scale", "KIRIKAE_RES_SCALE", None);
    setting("anisotropy", "KIRIKAE_ANISOTROPY", None);
    setting("shadows", "KIRIKAE_SHADOW_SCALE", None);
    setting("contact_shading", "KIRIKAE_CONTACT_SHADING", None);
    setting("keep_aspect", "KIRIKAE_KEEP_ASPECT", Some("1"));
    setting("one_thread_per_core", "KIRIKAE_ONE_THREAD_PER_CORE", None);
    setting("frame_queue", "KIRIKAE_FRAME_QUEUE", Some("1"));
    setting("fullscreen", "KIRIKAE_FULLSCREEN", None);
    setting("volume", "KIRIKAE_VOLUME", None);
    setting("rumble", "KIRIKAE_RUMBLE", None);
    setting("swap_ab", "KIRIKAE_SWAP_AB", None);
    setting("dead_zone", "KIRIKAE_DEAD_ZONE", None);
    menu::load_mapping(config::value);
    set_one_per_core(std::env::var("KIRIKAE_ONE_THREAD_PER_CORE").is_ok_and(|v| v == "1"));
    if let Some(v) = config::value("button_pictures") {
        match pictures::CHOICES.iter().position(|(name, _)| *name == v) {
            Some(i) => pictures::set_choice(i),
            None => eprintln!("goodjob: button_pictures: {v:?} ignored"),
        }
    }
    if let Some(v) = config::value("picture") {
        match PICTURES.iter().position(|(name, _)| *name == v) {
            Some(i) => set_picture(i),
            None => eprintln!("goodjob: picture: {v:?} ignored"),
        }
    }
    let number = |v: Option<String>| v.and_then(|v| v.trim().parse::<u32>().ok());
    set_fps(number(std::env::var("GOODJOB_FPS").ok().or_else(|| config::value("fps"))).unwrap_or(30));
    set_show_fps(number(config::value("show_fps")).is_some_and(|v| v != 0));
}

/// For the setup: puts every setting into `goodjob.cfg` that is not there yet, so the launcher shows them all.
pub fn complete_settings() {
    load();
    menu::complete_settings();
}

pub fn install() {
    load();
    STARTED_ONE_PER_CORE.store(one_per_core(), Relaxed);
    STARTED_PICTURE.store(picture() as u32, Relaxed);
    if picture() != 0 && std::env::var_os("KIRIKAE_DISPLAY_RES").is_none() {
        // As in `setting`: no thread runs yet.
        unsafe { std::env::set_var("KIRIKAE_DISPLAY_RES", format!("{}x1080", PICTURES[picture()].1)) };
    }
    if let Ok(s) = std::env::var("KIRIKAE_RES_SCALE") && s.trim() != "1" {
        eprintln!("goodjob: resolution scale {}", s.trim());
    }
    if fps() >= 60 {
        eprintln!("goodjob: {} fps mode", fps());
    }
    install_hooks(GameHooks { pace_interval, presented, controls: menu::controls, key: menu::key, mouse: menu::mouse, overlays, guest: native::guest });
}
