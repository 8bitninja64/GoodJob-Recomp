//! What differs between Windows and Linux.

use std::ffi::{CStr, OsStr, OsString, c_void};
use std::path::Path;

/// `value` of an argument `--name=value`.
pub fn value_of(arg: &OsStr, name: &str) -> Option<OsString> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let (a, n): (Vec<u16>, Vec<u16>) = (arg.encode_wide().collect(), name.encode_utf16().collect());
        a.strip_prefix(&n[..]).map(OsString::from_wide)
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        arg.as_bytes().strip_prefix(name.as_bytes()).map(|v| OsStr::from_bytes(v).to_os_string())
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::IntoRawHandle;

    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const i8) -> *mut c_void;
        fn CreateJobObjectW(security: *const c_void, name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(job: *mut c_void, class: i32, info: *const c_void, size: u32) -> i32;
        fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }

    const OUTPUT: u32 = -11i32 as u32;
    const ERRORS: u32 = -12i32 as u32;

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain([0]).collect()
    }

    /// A windowed program has no console of its own: uses the one it was typed into, unless its output is redirected.
    pub fn use_console() {
        unsafe {
            if GetStdHandle(OUTPUT).is_null() {
                AttachConsole(u32::MAX);
            }
        }
    }

    pub fn errors_to(file: std::fs::File) {
        unsafe { SetStdHandle(ERRORS, file.into_raw_handle()) };
    }

    pub fn message(title: &str, text: &str) {
        if std::env::var_os("KIRIKAE_HEADLESS").is_some() {
            return;
        }
        const ICON_ERROR: u32 = 0x10;
        unsafe { MessageBoxW(std::ptr::null_mut(), wide(text.as_ref()).as_ptr(), wide(title.as_ref()).as_ptr(), ICON_ERROR) };
    }

    pub fn library_function(file: &Path, name: &CStr) -> Result<*mut c_void, String> {
        // By its full path: never one that happens to be on PATH.
        let file = std::path::absolute(file).map_err(|e| e.to_string())?;
        let f = unsafe {
            let library = LoadLibraryW(wide(file.as_os_str()).as_ptr());
            if library.is_null() {
                return Err(std::io::Error::last_os_error().to_string());
            }
            GetProcAddress(library, name.as_ptr())
        };
        if f.is_null() { Err("it is not a game code file".into()) } else { Ok(f) }
    }

    /// However this process ends, the compilers it started end too.
    pub fn end_children_with_us() {
        const EXTENDED_LIMITS: i32 = 9;
        const KILL_ON_CLOSE: u32 = 0x2000;
        // JOBOBJECT_EXTENDED_LIMIT_INFORMATION: 144 bytes on 64-bit Windows, LimitFlags at 16.
        let mut info = [0u64; 18];
        info[2] = KILL_ON_CLOSE as u64;
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if !job.is_null() && SetInformationJobObject(job, EXTENDED_LIMITS, info.as_ptr().cast(), 144) != 0 {
                // The handle stays open until the process ends, whatever ends it.
                AssignProcessToJobObject(job, GetCurrentProcess());
            }
        }
    }

    pub fn command(program: &Path) -> std::process::Command {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let mut c = std::process::Command::new(program);
        c.creation_flags(NO_WINDOW);
        c
    }
}

#[cfg(unix)]
mod sys {
    use super::*;
    use std::ffi::CString;
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;

    pub fn use_console() {}

    pub fn errors_to(file: std::fs::File) {
        unsafe { libc::dup2(file.as_raw_fd(), 2) };
    }

    pub fn message(title: &str, text: &str) {
        let set = |name| std::env::var_os(name).is_some();
        if set("KIRIKAE_HEADLESS") || !(set("DISPLAY") || set("WAYLAND_DISPLAY")) {
            return;
        }
        let tries: [(&str, Vec<&str>); 3] = [
            ("zenity", vec!["--error", "--no-markup", "--title", title, "--text", text]),
            ("kdialog", vec!["--title", title, "--error", text]),
            ("notify-send", vec![title, text]),
        ];
        for (program, args) in tries {
            if std::process::Command::new(program).args(args).status().is_ok() {
                return;
            }
        }
    }

    pub fn library_function(file: &Path, name: &CStr) -> Result<*mut c_void, String> {
        let file = std::path::absolute(file).map_err(|e| e.to_string())?;
        let file = CString::new(file.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
        let f = unsafe {
            let library = libc::dlopen(file.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
            if library.is_null() {
                let e = libc::dlerror();
                return Err(if e.is_null() { "unknown reason".into() } else { CStr::from_ptr(e).to_string_lossy().into_owned() });
            }
            libc::dlsym(library, name.as_ptr())
        };
        if f.is_null() { Err("it is not a game code file".into()) } else { Ok(f) }
    }

    const GROUP: &str = "KIRIKAE_COMPILER_GROUP";

    /// However this process ends, the compilers it started end too, and what they started. A second process leads the
    /// group that the compilers join (`kirikae_recomp::clif::run_clang`, `command`) and waits for a pipe to close: the
    /// kernel closes our end, whatever ends us. Call it while there is one thread.
    pub fn end_children_with_us() {
        let mut pipe = [0i32; 2];
        // SAFETY: the new process only makes system calls. Compilers do not inherit the pipe (O_CLOEXEC).
        unsafe {
            if libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC) != 0 {
                return;
            }
            match libc::fork() {
                -1 => {}
                0 => {
                    libc::setpgid(0, 0);
                    libc::close(pipe[1]);
                    // The launcher waits for the end of our output.
                    for stream in 0..3 {
                        libc::close(stream);
                    }
                    let mut byte = 0u8;
                    while libc::read(pipe[0], (&raw mut byte).cast(), 1) < 0 && *libc::__errno_location() == libc::EINTR {}
                    libc::kill(0, libc::SIGKILL);
                    libc::_exit(0);
                }
                guard => {
                    libc::setpgid(guard, guard);
                    libc::close(pipe[0]);
                    std::env::set_var(GROUP, guard.to_string());
                }
            }
        }
    }

    pub fn command(program: &Path) -> std::process::Command {
        use std::os::unix::process::CommandExt;
        let mut c = std::process::Command::new(program);
        // SAFETY: only a system call between fork and exec.
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                Ok(())
            });
        }
        if let Some(group) = std::env::var(GROUP).ok().and_then(|g| g.parse().ok()) {
            c.process_group(group);
        }
        c
    }
}

pub use sys::*;
