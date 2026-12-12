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
//! - `keep_aspect = 1` (default) keeps 16:9 with black bars in other window shapes (`KIRIKAE_KEEP_ASPECT`).
//!
//! Frame queue: in 60 fps mode the game may be one finished frame ahead of the screen, which hides frames
//! that take a little longer; `frame_queue = 0` (`KIRIKAE_FRAME_QUEUE`) gives up that for one frame less
//! of input delay.
//!
//! CPU: `one_thread_per_core = 1` runs the game on one logical processor per physical core, so its main
//! thread never shares a core through SMT (`KIRIKAE_ONE_THREAD_PER_CORE`). Off by default: on a 6-core
//! laptop it gave under 1 fps in the busiest level and slightly longer worst frames.

use std::sync::OnceLock;

use kirikae_rt::games::{GameHooks, install as install_hooks};
use kirikae_rt::process::Process;

fn config_value(key: &str) -> Option<String> {
    let path = std::env::current_exe().ok()?.with_file_name("goodjob.cfg");
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let line = line.split('#').next()?.trim();
        let (k, v) = line.split_once('=')?;
        (k.trim().eq_ignore_ascii_case(key)).then(|| v.trim().to_string())
    })
}

fn fps() -> u32 {
    static FPS: OnceLock<u32> = OnceLock::new();
    *FPS.get_or_init(|| {
        let asked = std::env::var("GOODJOB_FPS").ok().or_else(|| config_value("fps"));
        match asked.as_deref().map(str::trim) {
            Some("60") => 60,
            _ => 30,
        }
    })
}

fn pace_interval(_p: &Process, asked: u32) -> u32 {
    if fps() == 60 && asked == 2 { 1 } else { asked }
}

fn presented(_p: &Process) {}

/// Copies a `goodjob.cfg` setting into the runtime's environment variable unless that is already set.
fn setting(key: &str, var: &str, default: Option<&str>) {
    if std::env::var_os(var).is_some() {
        return;
    }
    if let Some(v) = config_value(key).or_else(|| default.map(str::to_string)) {
        // Runs in `install`, before the runtime starts any thread or reads these variables.
        unsafe { std::env::set_var(var, v) };
    }
}

pub fn install() {
    setting("resolution_scale", "KIRIKAE_RES_SCALE", None);
    setting("anisotropy", "KIRIKAE_ANISOTROPY", None);
    setting("keep_aspect", "KIRIKAE_KEEP_ASPECT", Some("1"));
    setting("one_thread_per_core", "KIRIKAE_ONE_THREAD_PER_CORE", None);
    if let Ok(s) = std::env::var("KIRIKAE_RES_SCALE") && s.trim() != "1" {
        eprintln!("goodjob: resolution scale {}", s.trim());
    }
    if fps() == 60 {
        setting("frame_queue", "KIRIKAE_FRAME_QUEUE", Some("1"));
        eprintln!("goodjob: 60 fps mode");
    }
    install_hooks(GameHooks { pace_interval, presented });
}
