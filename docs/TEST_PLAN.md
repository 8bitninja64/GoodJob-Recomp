# Test plan

Use the packages, a folder of their own with a space, brackets and an umlaut in its name, and a small window. Never use the
real saves: the packages keep theirs in `user/`. Look at the screenshot before noting a result or a frame rate.

`KIRIKAE_INPUT_FILE` (controls by script), `KIRIKAE_WINDOW_SIZE=960x540`, `KIRIKAE_MUTE=1` and `KIRIKAE_GAMEPADS=0` also reach
a game that the launcher starts.

1. Unit tests: `cargo test` for the packages `goodjob` and `goodjob-plugin` in `build/package/program/cargo/program`.
2. `tools/package.py`'s check stops at: game data, a file with the game's magic, a settings file, a build leftover.
3. First setup in the launcher: a wrong folder, cancel while compiling (no compiler may be left, on Linux list all
   processes), try again.
4. Play the first level; F1 with mouse, keys, D-pad and stick; the character must stand still while F1 is open.
5. Open launcher, Exit Game, closing the window: the launcher that waited comes back. Also with "Skip the launcher".
6. Without the launcher, with a broken one, with `GOODJOB_NO_LAUNCHER=1`: the game starts.
7. The new package over the old one: settings, saves and game code stay; other setup files ask for the setup again.
8. A preset, Safe Mode (settings must be restored), the diagnostic report, Install to another folder.
9. Linux: the archive on several distributions; the AppImage: new, other build, newer folder, older folder, cut-off install, a
   system without glibc 2.31.
10. After the first public release: a copy that reports an older version finds and installs the update.
