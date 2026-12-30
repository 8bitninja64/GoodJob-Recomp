//! `--prepare`: turns the player's own copy into what the game needs on this PC, in `user`. Lines on the output are
//! the launcher's protocol: `progress <0-1> <text>` and `wrong-input game <text>`.
//!
//! Cut off at any point, it starts again: files are written under another name first, and `code/ready.txt`, which
//! names what the code was made with, comes last.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use kirikae_loader::Executable;
use kirikae_loader::package::{self, Source};
use kirikae_loader::romfs::{self, RomFs};
use kirikae_recomp::clif::{self, FpMode, MemMode};
use kirikae_recomp::discover::{CodeSpace, find_entries};
use kirikae_recomp::project;

use crate::{art, paths, sha256, system};

/// The program files of Good Job! 1.0.0, the only version there is a patch list for.
const FILES: [(&str, &str); 5] = [
    ("main", "6b3db8168d83a4426933d681e0611162fd27fa3b1993ec5f35170ce060e3efb2"),
    ("main.npdm", "9b77f780eae59db790924c29ae69a5d78e70d413900f491ecb9a7b8b0152bf84"),
    ("rtld", "a71c5118f08ec8707a6c68754607ad069f5be50fa60cea6d805e0bc2ad4655a5"),
    ("sdk", "31ce67e8701584ba812dceeae9b590d7a6ad642bcb5aa74d2fe3ea5c5474250d"),
    ("subsdk0", "16f53a607b788aadb95019914a2754206771f74991458bf06a0cff69d53ad83a"),
];
/// The size of `romfs.bin` made from a complete `romfs` folder.
const ROMFS_SIZE: u64 = 387314320;
const FUNCTIONS_PER_OBJECT: usize = 1024;

enum Stop {
    /// The chosen folder is not usable, and why.
    Input(String),
    Failed(String),
}

impl From<String> for Stop {
    fn from(e: String) -> Stop {
        Stop::Failed(e)
    }
}

fn progress(part: f64, text: &str) {
    let mut out = std::io::stdout();
    if writeln!(out, "progress {part:.3} {text}").and_then(|()| out.flush()).is_err() {
        // Nobody listens any more: the launcher is gone.
        std::process::exit(1);
    }
}

pub fn main(game: Option<OsString>) -> i32 {
    system::end_children_with_us();
    match prepare(game) {
        Ok(()) => 0,
        Err(Stop::Input(why)) => {
            println!("wrong-input game {why}");
            eprintln!("{why}");
            1
        }
        Err(Stop::Failed(why)) => {
            eprintln!("The setup stopped: {why}");
            1
        }
    }
}

/// What the game code depends on besides the player's copy: the files in `setup`, and this processor, whose
/// instructions it uses.
fn made_with() -> Result<String, String> {
    let file = paths::setup().join("setup-id.txt");
    let id = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(format!("{}\n{}\n", id.replace('\r', "").trim(), processor()))
}

fn processor() -> String {
    use std::arch::x86_64::{__cpuid, __cpuid_count};
    #[allow(unused_unsafe)] // Safe or not, depending on the Rust version.
    let (one, seven) = unsafe { (__cpuid(1), __cpuid_count(7, 0)) };
    format!("cpu {:08x} {:08x} {:08x} {:08x}", one.ecx, one.edx, seven.ebx, seven.ecx)
}

/// Whether the game can start; the reason to tell the player if not.
pub fn check_ready() -> Result<(), String> {
    let ready = std::fs::read_to_string(paths::ready()).ok();
    let complete = paths::code_file().is_file() && paths::game().join("game.bin").is_file() && paths::game().join("romfs.bin").is_file();
    let Some(ready) = ready.filter(|_| complete) else {
        return Err("The game is not set up yet. Open the launcher and choose your copy of the game, or run: GoodJob --prepare --game=<folder with exefs and romfs>".into());
    };
    if ready != made_with()? {
        return Err("The game code was made by another version of this program, or on another PC. Set it up again with the launcher, or run: GoodJob --prepare --game=<folder with exefs and romfs>".into());
    }
    Ok(())
}

/// The game's own files as `prepare` left them.
pub fn game_files() -> Result<Executable, String> {
    let blob = std::fs::read(paths::game().join("game.bin")).map_err(|e| e.to_string())?;
    let mut exe = package::unpack(&blob).map_err(|e| e.to_string())?;
    // Where the folder is now; the player may have moved it.
    exe.romfs = Some(romfs_file()?);
    Ok(exe)
}

fn romfs_file() -> Result<RomFs, String> {
    let path = std::path::absolute(paths::game().join("romfs.bin")).map_err(|e| e.to_string())?;
    let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    Ok(RomFs { path, offset: 0, size, compression: None })
}

/// The folder of the copy that holds `exefs`: the chosen one, the one around it, or one just inside it.
fn find_copy(chosen: &Path) -> Option<PathBuf> {
    let has = |p: &Path| p.join("exefs").join("main").is_file();
    let mut tries = vec![chosen.to_path_buf()];
    tries.extend(chosen.parent().map(Path::to_path_buf));
    let mut inside: Vec<PathBuf> = std::fs::read_dir(chosen).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    inside.sort();
    tries.extend(inside);
    // The folder around it counts only when the player chose `exefs` or `romfs` itself.
    let part = chosen.file_name().is_some_and(|n| n.eq_ignore_ascii_case("exefs") || n.eq_ignore_ascii_case("romfs"));
    tries.into_iter().enumerate().find(|(i, p)| (*i != 1 || part || chosen.parent().is_none()) && has(p)).map(|(_, p)| p)
}

fn check_copy(game: Option<OsString>) -> Result<PathBuf, Stop> {
    let input = |s: &str| Stop::Input(s.into());
    let chosen = PathBuf::from(game.filter(|g| !g.is_empty()).ok_or_else(|| input("No folder was chosen. Choose the folder that holds exefs and romfs."))?);
    if !chosen.is_dir() {
        return Err(input("The chosen folder does not exist. Choose the folder that holds exefs and romfs."));
    }
    let Some(copy) = find_copy(&chosen) else {
        let packed = |e: std::fs::DirEntry| e.path().extension().is_some_and(|x| ["nsp", "xci", "nca"].iter().any(|k| x.eq_ignore_ascii_case(k)));
        let any = std::fs::read_dir(&chosen).into_iter().flatten().flatten().any(packed);
        return Err(input(if any {
            "This folder holds the game still packed. Unpack it first, so that there is an exefs and a romfs folder (see the README)."
        } else {
            "This folder has no exefs folder with the game's program. Choose the folder that holds exefs and romfs."
        }));
    };
    for (name, hash) in FILES {
        let bytes = std::fs::read(copy.join("exefs").join(name)).map_err(|_| Stop::Input(format!("The file exefs/{name} is missing or cannot be read. Unpack the game again.")))?;
        if sha256::hex(&bytes) != hash {
            return Err(Stop::Input(format!("exefs/{name} is not from Good Job! 1.0.0. Choose an unchanged copy of that version, without an update.")));
        }
    }
    if !copy.join("romfs").is_dir() && !copy.join("romfs.bin").is_file() {
        return Err(input("The romfs folder is missing beside exefs. Unpack the game again, with both parts."));
    }
    Ok(copy)
}

fn make_folder(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))
}

/// The game's data as one file, in the player's folder: the chosen copy is only read, and not needed afterwards.
fn make_romfs(copy: &Path) -> Result<(), Stop> {
    let out = paths::game().join("romfs.bin");
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    if size(&out) == ROMFS_SIZE {
        return Ok(());
    }
    let made = paths::game().join("romfs.new");
    let folder = copy.join("romfs");
    if folder.is_dir() {
        romfs::build(&folder, &made).map_err(|e| format!("copying the game's data: {e}"))?;
    } else {
        std::fs::copy(copy.join("romfs.bin"), &made).map_err(|e| format!("copying the game's data: {e}"))?;
    }
    if size(&made) != ROMFS_SIZE {
        let _ = std::fs::remove_file(&made);
        return Err(Stop::Input("The romfs folder is not complete, or has changed files. Unpack the game again.".into()));
    }
    std::fs::rename(&made, &out).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(())
}

fn prepare(game: Option<OsString>) -> Result<(), Stop> {
    let made_with = made_with()?;
    // Also when nothing else is to do: the launcher and the game share this file.
    goodjob_plugin::complete_settings();
    if check_ready().is_ok() && art::ready() {
        progress(1.0, "Ready");
        return Ok(());
    }
    progress(0.0, "Checking your copy");
    let copy = check_copy(game)?;
    let work = paths::code().join("work");
    if work.exists() {
        std::fs::remove_dir_all(&work).map_err(|e| format!("cannot clear {}: {e}", work.display()))?;
    }
    for dir in [paths::game(), work.clone()] {
        make_folder(&dir)?;
    }
    progress(0.01, "Copying the game's data");
    make_romfs(&copy)?;
    let romfs = romfs_file()?;

    progress(0.05, "Making the launcher's pictures");
    if let Err(e) = art::make(&romfs) {
        // The launcher and the game work without them.
        eprintln!("No pictures for the launcher: {e}");
    }
    if check_ready().is_ok() {
        progress(1.0, "Ready");
        return Ok(());
    }
    let _ = std::fs::remove_file(paths::ready());

    let files = FILES.iter().map(|(name, _)| std::fs::read(copy.join("exefs").join(name)).map(|b| (name.to_string(), b)));
    let files = files.collect::<Result<Vec<_>, _>>().map_err(|e| format!("reading the game: {e}"))?;
    let source = Source::ExeFs(files, Some(TITLE), Some(romfs));
    let game_bin = paths::game().join("game.bin");
    std::fs::write(&game_bin, package::pack(&source)).map_err(|e| format!("{}: {e}", game_bin.display()))?;

    let library = compile(&source, &work)?;
    std::fs::rename(&library, paths::code_file()).map_err(|e| format!("{}: {e}", paths::code_file().display()))?;
    let _ = std::fs::remove_dir_all(&work);
    let ready = paths::code().join("ready.new");
    std::fs::write(&ready, made_with).and_then(|()| std::fs::rename(&ready, paths::ready())).map_err(|e| format!("{}: {e}", paths::ready().display()))?;
    progress(1.0, "Ready");
    Ok(())
}

const TITLE: u64 = 0x0100_b050_0fe4_e000;

/// Translates the game's program and compiles it to a library in `work`.
fn compile(source: &Source, work: &Path) -> Result<PathBuf, String> {
    let setup = paths::setup();
    let text = |name: &str| std::fs::read_to_string(setup.join(name)).map_err(|e| format!("setup/{name}: {e}"));
    let zig = setup.join("zig").join(if cfg!(windows) { "zig.exe" } else { "zig" });
    let cache = work.join("cache");
    // No thread runs yet that reads them.
    unsafe {
        std::env::set_var("KIRIKAE_LLVM", &zig);
        std::env::set_var("ZIG_GLOBAL_CACHE_DIR", &cache);
        std::env::set_var("ZIG_LOCAL_CACHE_DIR", &cache);
        if cfg!(unix) {
            std::env::set_var("KIRIKAE_LLVM_FLAGS", "-fPIC");
        }
    }
    progress(0.07, "Finding the game's functions");
    let mut exe = package::from_source(source).map_err(|e| e.to_string())?;
    project::apply_patch(&text("goodjob.words")?, &mut exe.modules)?;
    let space = CodeSpace::new(exe.modules.iter().map(|m| &m.image).collect());
    let mut roots = project::seeds(&exe);
    roots.extend(project::parse_profile(&text("goodjob.profile")?)?.into_iter().filter(|&a| space.is_code(a)));
    let (entries, _) = find_entries(&space, &roots);
    let hot = project::read_hot(&setup.join("goodjob.hot"))?;

    // One processor stays free for the player.
    let jobs = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(1).max(1);
    let compiled = AtomicBool::new(false);
    let report = |done: usize, total: usize| {
        if !compiled.load(Relaxed) {
            progress(0.1 + 0.85 * done as f64 / total as f64, &format!("Compiling the game's code: part {done} of {total}"));
        }
    };
    progress(0.1, "Compiling the game's code");
    let made = clif::compile_program(&space, &entries, &hot, &work.join("parts"), FUNCTIONS_PER_OBJECT, jobs, true, MemMode::Direct, FpMode::Fast, &report)?;
    compiled.store(true, Relaxed);

    progress(0.95, "Joining the game's code");
    let library = work.join(paths::code_file().file_name().unwrap());
    let mut link = system::command(&zig);
    let glue = setup.join(if cfg!(windows) { "glue.obj" } else { "glue.o" });
    if cfg!(windows) {
        let mut out = OsString::from("-out:");
        out.push(&library);
        link.args(["lld-link", "-dll", "-noentry", "-nodefaultlib"]).arg(out);
    } else {
        link.args(["ld.lld", "-shared", "-Bsymbolic", "-z", "noexecstack", "-o"]).arg(&library);
    }
    // Names without their folder: the command stays short, whatever the folder is called.
    link.current_dir(work.join("parts")).arg(&glue).args(made.objects.iter().filter_map(|o| o.file_name()));
    let out = link.output().map_err(|e| format!("{}: {e}", zig.display()))?;
    if !out.status.success() {
        let text = String::from_utf8_lossy(&out.stderr);
        return Err(format!("joining the game's code: {}", text.lines().take(12).collect::<Vec<_>>().join("\n")));
    }
    Ok(library)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_is_found_from_every_folder_a_player_may_choose() {
        let root = std::env::temp_dir().join(format!("goodjob-copy-{}", std::process::id()));
        let copy = root.join("My copy (1)");
        std::fs::create_dir_all(copy.join("exefs")).unwrap();
        std::fs::create_dir_all(copy.join("romfs")).unwrap();
        std::fs::create_dir_all(copy.join("other")).unwrap();
        std::fs::write(copy.join("exefs/main"), "x").unwrap();
        for chosen in [copy.clone(), copy.join("exefs"), copy.join("romfs"), root.clone()] {
            assert_eq!(find_copy(&chosen), Some(copy.clone()), "{}", chosen.display());
        }
        assert_eq!(find_copy(&copy.join("other")), None);
        assert!(matches!(check_copy(Some(copy.clone().into())), Err(Stop::Input(m)) if m.contains("1.0.0")));
        assert!(matches!(check_copy(None), Err(Stop::Input(_))));
        std::fs::remove_dir_all(root).unwrap();
    }
}
