# The launcher and the first setup

A release has no game code, no game files and no game pictures in it. `GoodJob.exe` holds the runtime, the plugin (menus,
settings) and the recompiler; the game's code becomes a library on the player's PC, once, from the player's own copy.

File names here are those of Windows. On Linux the program is `GoodJob`, the launcher `launcher`, the game's code
`goodjob-code.so`, and `setup/zig/zig` has no `.exe`.

## What the player sees

1. `GoodJob.exe` opens the **Good Job! Launcher** (`launcher.exe` beside it).
2. The launcher asks where the game goes and for the folder with `exefs` and `romfs`, and starts the setup: about two
   minutes on an 8-core PC, 1.8 GB for that time, 0.8 GB after.
3. Play. The launcher also has the settings, graphics presets, Safe Mode, diagnostics and updates.

The game does not need the launcher: without `launcher.exe`, or when it does not start, `GoodJob.exe` starts the game, and
says how to do the setup if that is missing. **Open launcher** in F1 and in Recomp Options goes back to it.

## Command line and environment

| | |
| --- | --- |
| `GoodJob.exe` | opens the launcher; plays when there is none |
| `GoodJob.exe --prepare --game=<folder>` | the setup; prints `progress <0-1> <text>` and `wrong-input game <why>` lines, returns 1 on an error |
| `GoodJob.exe --version` | `Good Job! x.y.z` |
| `RECOMPLAUNCHER`, `RECOMP_HUB_RETURN` | set by the launcher: play at once; the file that calls a waiting launcher back |
| `GOODJOB_NO_LAUNCHER=1` | never opens the launcher |
| `GOODJOB_USER=<folder>` | everything made on this PC, instead of `user` beside the program |
| `GOODJOB_CFG=<file>` | another settings file |
| `GOODJOB_LOG=0` | messages on the console instead of `logs/goodjob.log` |

The program also sets Kirikae's `KIRIKAE_SAVES`, `KIRIKAE_CACHE` and `KIRIKAE_TITLE`, unless they are set already.

## Files

```
GoodJob.exe  SDL3.dll  gamecontrollerdb.txt  goodjob.cfg (settings)  launcher.exe  recomp-hub.toml
setup/       zig/ (compiler and linker), glue.obj, goodjob.words (patches), .hot, .profile, setup-id.txt
logs/        goodjob.log, goodjob-previous.log
user/code/   goodjob-code.dll, ready.txt
user/game/   game.bin (the game's program), romfs.bin (its data)
user/launcher/  background.png, logo.png, logo.rgba
user/saves/  user/cache/ (shader pipelines)
```

## The setup (`program/src/prepare.rs`)

1. The five files of `exefs` must have the SHA-256 of version 1.0.0; `romfs` must be complete (its packed size is checked).
   The player may choose the folder itself, `exefs` or `romfs` in it, or the folder around it.
2. `user/game/romfs.bin` is written, so the copy is not needed afterwards.
3. The launcher's pictures (below).
4. Kirikae's recompiler finds the game's functions and writes them as LLVM code in 238 parts; Zig's Clang compiles these,
   one per processor thread, one thread left free. Zig's linker joins them with `glue.obj` to `goodjob-code.dll`.
5. `ready.txt` is written last. It holds `setup-id.txt` and this processor's features (the code uses all its
   instructions). The setup returns at once while both are the same, and the game refuses code that does not fit.

`setup-id.txt` names the recompiler's sources, the patches and Zig (`tools/build_program.py`): an update that changes
only menus keeps the game's code. Work happens in `user/code/work`, which is deleted at the end and at the next start. When
the setup is cancelled the compilers end with it: a job object on Windows, on Linux a guard process
   that ends their process group.

The library has no imports. `setup/glue.c` holds a jump for each runtime function and a list of the game's functions;
`kirikae_bind` fills in the first and returns the second (`program/src/module.rs`). It is compiled when the release is
built, so a player's PC compiles only LLVM code, and three files of Zig are enough.

## The launcher

It is an unmodified [Recomp Hub](https://github.com/8bitninja64/recomp-hub) release (GPL-3.0-or-later), pinned by version and
SHA-256 in `tools/package.py`. Everything about this game is in `recomp-hub.toml`. Do not change Recomp Hub for this game.

- **Settings** are in `goodjob.cfg`, for the launcher, F1 and Recomp Options alike: one `key=value` per line, no spaces.
  Files of older versions are rewritten. A new setting needs its row in `plugin/src/menu.rs` (`Row`, `label`, `hint`,
  `value`, `all_values`) and in `recomp-hub.toml`; the test `the_launcher_has_the_same_settings` compares names,
  help texts and defaults.
- **Buttons** (`pad_*`) are named by their place on a Nintendo controller, as in the game. `[options] buttons` turns the
  launcher's Xbox places into these.
- **Pictures** are the title screen's background and logo (`program/src/art.rs`). They are read from one asset bundle that is
  checked by SHA-256. Without them the launcher keeps a plain look; the setup does not fail.
- **F1** has the launcher's look: `plugin/src/look.rs` holds the palette that the launcher makes from `[theme]`. Change both
  together. The Discord and coffee buttons show the address and a QR code first.
- **No** cheats, mods or online play: the game has none, so the manifest does not offer them. No setting depends on the system.

- **After an update** the launcher asks for the setup once, because `GoodJob.exe` changed. When `setup-id.txt` is the same,
  the setup returns in under a second and the game's code stays.

## Linux

- `tools/package_linux.sh` builds in Valve's Steam Runtime 3 (glibc 2.31), so the game runs on systems since 2020. The
  launcher needs glibc 2.35, OpenGL and fontconfig. Without them it ends at once, without OpenGL even with success; the
  program reads that from the launcher's log and starts the game itself (`plugin/src/launcher.rs`).
- `tools/package_appimage.sh` packs the same folder as an AppImage. The launcher, the setup and updates need a folder that can be
  written, and the launcher looks beside the image file, never inside. So `tools/linux/AppRun` installs the files to
  `~/.local/share/GoodJob` (`GOODJOB_HOME` changes it) and starts them there. It installs again after a cut-off
  installation, or when the image is another build that is not older. The launcher's updates use the tar.xz.

## Making a release

`docs/RELEASE.md`. The scripts stop when a file is in the package that is not on their list.
