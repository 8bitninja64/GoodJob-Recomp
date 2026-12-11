//! Good Job! hooks for the Kirikae runtime.
//!
//! Frame rate: the game asks the display for a swap interval of 2 (30 fps on the Switch). Its logic
//! runs on measured time (the level stopwatch keeps real time uncapped), so presenting every vsync
//! gives 60 fps without speeding the game up. Choose with `GOODJOB_FPS=60` or a `goodjob.cfg` next to
//! the executable containing `fps = 60`.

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

pub fn install() {
    if fps() == 60 {
        eprintln!("goodjob: 60 fps mode");
    }
    install_hooks(GameHooks { pace_interval, presented });
}
