# Architecture

| Part | Where | What |
| --- | --- | --- |
| Recompiler and runtime | [Kirikae](https://github.com/Cor3Duo/kirikae), pinned in `tools/kirikae.commit`, with `patches/kirikae/goodjob.patch` | ARM64 to x86-64, Switch services, GPU on Vulkan, sound, input |
| Plugin | `plugin/` | settings, F1, Recomp Options in the game's Settings, button pictures, going back to the launcher |
| Player program | `program/` | the first setup, loading the game's code, the start of the launcher |
| Developer build | `tools/build.py` | `game.exe` with the game's code inside, for this PC only |
| Packages | `tools/package*.py/.sh`, `docs/RELEASE.md` | Windows zip, Linux tar.xz, AppImage |

`docs/LAUNCHER.md` explains the setup, the files and the launcher in detail.

## Contract with the launcher (HUB-CONTRACT)

- Program: `GoodJob.exe` / `GoodJob`; launcher: `launcher.exe` / `launcher`, an unmodified Recomp Hub release.
- Version: `--version` prints `Good Job! x.y.z` and returns 0.
- Setup: `--prepare --game=<copy>`; `progress` and `wrong-input` lines; `user/code/ready.txt` is written last.
- Input: one folder with `exefs` and `romfs` of version 1.0.0, checked by SHA-256.
- Settings: `goodjob.cfg`, `key=value`, one file for the launcher, F1 and Recomp Options.
- Player's data: `goodjob.cfg`, `user/`, `logs/`; updates keep them.
- Start: `RECOMPLAUNCHER` set means play at once. Otherwise the launcher opens, unless `GOODJOB_NO_LAUNCHER=1` is set, it is
  missing, or it cannot show a window; then the game starts.
- Return: "Open launcher" writes the file that `RECOMP_HUB_RETURN` names and closes the game.
- Not offered, because the game has none: cheats, mods, online play.
