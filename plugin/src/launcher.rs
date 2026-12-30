//! The launcher (`launcher.exe`, `launcher` on Linux) beside the program: opened first, and again from the menus.
//! Without it, or when it does not start, the game goes on by itself.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The file a waiting launcher looks for when the game has closed.
const RETURN: &str = "RECOMP_HUB_RETURN";

fn set(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(name).filter(|v| !v.is_empty())
}

fn program() -> Option<PathBuf> {
    let name = if cfg!(windows) { "launcher.exe" } else { "launcher" };
    Some(std::env::current_exe().ok()?.with_file_name(name)).filter(|p| p.is_file())
}

/// True when a launcher that ended with success could not open its window: it says so only in its log. (With success it also
/// ends when it has brought a running launcher to the front.)
fn no_window(program: &std::path::Path) -> bool {
    let log = std::fs::read(program.with_file_name("recomp-hub-data").join("recomp-hub.log")).unwrap_or_default();
    ends_without_window(&String::from_utf8_lossy(&log))
}

fn ends_without_window(log: &str) -> bool {
    log.lines().rev().take(3).any(|line| line.contains("] event loop: "))
}

fn start(program: PathBuf, arg: Option<&str>) -> bool {
    let mut c = Command::new(&program);
    c.args(arg).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(dir) = program.parent() {
        c.current_dir(dir);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // It outlives the game.
        c.process_group(0);
    }
    let Ok(mut child) = c.spawn() else { return false };
    // A system without one of the launcher's libraries, or without OpenGL, ends it at once.
    for _ in 0..40 {
        if let Ok(Some(status)) = child.try_wait() {
            return status.success() && !no_window(&program);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    true
}

/// Asked for every row the menu draws, so looked up once.
pub fn available() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| set(RETURN).is_some() || program().is_some())
}

/// Back to the launcher that waits for the game, or a new one that shows itself. The caller ends the game.
pub fn open() -> bool {
    if let Some(request) = set(RETURN)
        && std::fs::write(request, "open\n").is_ok()
    {
        return true;
    }
    program().is_some_and(|p| start(p, Some("--show-hub")))
}

/// At the start of the program: true when the launcher opened and the program is to end.
pub fn open_instead_of_game() -> bool {
    if ["RECOMPLAUNCHER", RETURN, "GOODJOB_NO_LAUNCHER"].iter().any(|n| set(n).is_some()) {
        return false;
    }
    // Without `--show-hub`: its own "Skip the launcher" choice starts the game at once.
    program().is_some_and(|p| start(p, None))
}

/// Shows an https address in the player's browser.
pub fn browse(url: &str) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn ShellExecuteW(window: *mut c_void, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize;
        }
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (verb, url) = (wide("open"), wide(url));
        unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), url.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
    }
    #[cfg(unix)]
    let _ = Command::new("xdg-open").arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_launcher_without_a_window_is_noticed() {
        let start = "[1] Recomp Hub 0.4.0 starting (linux x86_64)\n[1] game: Good Job! (/g)\n";
        assert!(super::ends_without_window(&format!("{start}[1] event loop: Error creating OpenGL display\n[1] Recomp Hub closed\n")));
        assert!(!super::ends_without_window(&format!("[1] event loop: Error\n[1] Recomp Hub closed\n{start}[1] Recomp Hub closed\n")));
        assert!(!super::ends_without_window(""));
    }
}
