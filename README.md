# Good Job! — native PC port (static recompilation)

**Download and play: [Releases](https://github.com/8bitninja64/GoodJob-Recomp/releases/latest)**, with the steps in
[docs/README_PLAYERS.md](docs/README_PLAYERS.md). You need your own copy of the game.

A native Windows and Linux port of the Nintendo Switch game **Good Job!** (title
`0100B0500FE4E000`, version 0) by static recompilation with [Kirikae](https://github.com/Cor3Duo/kirikae):
the game's ARM64 code is translated ahead of time into native x86-64 code and linked with a runtime that
reimplements the Switch system services and GPU on the PC (Vulkan).

**Bring your own game.** This repository contains no game code, assets, keys or firmware. The game is
recompiled on your own PC from a dump of a copy you own.

There are two ways to play: a packaged program with the **Good Job! Launcher**, which sets the game up from your copy
(`docs/README_PLAYERS.md`; how it works: `docs/LAUNCHER.md`; making the packages: `docs/RELEASE.md`), and building
`game.exe` from this repository, below.

Status: playable on Windows. Every floor and all 32 levels load and play at a steady 60 fps (fps = 60), with
co-op, rumble, controller-matching button pictures and the settings in the game's own menus. The owner has played
several levels through to the results screen. See `docs/PROGRESS.md`.

## Build

Requirements: Git, Python 3 (with Pillow for the test tools), Rust (`cargo`), and on Windows the
Visual Studio 2022 Build Tools (Desktop development with C++). A Vulkan 1.3 GPU to play.
Optional on Windows: Zig 0.17 on `PATH`. Its Clang compiles the busiest functions, which makes the game
about 9 % faster and the build 1.5 minutes longer.

1. Dump the game from your own console (for example with nxdumptool): put `exefs/` (`main`, `main.npdm`,
   `rtld`, `sdk`, `subsdk0`) and `romfs/` in one folder.
2. `python tools/build.py --game <that folder> --out build/game`
3. Start `build/game/game.exe`.

The built `game.exe` contains the translated game code and the original executable: it is for your own
use and must not be shared.

## Controls (Kirikae defaults)

Keyboard (US positions): move WASD/arrows, camera IJKL, A = Z/Space, B = X, X = C, Y = V,
L/R = E/U, ZL/ZR = Q/O, + = Enter, − = Backspace. 

Controllers: Xbox, PlayStation, Nintendo, 8BitDo and generic USB/Bluetooth pads work through SDL3
(the setup script puts `SDL3.dll` next to `game.exe`; without it only Xbox-type pads work on Windows; on Linux
your distribution's SDL3 is used when installed). Press any button to join:
the first pad is player 1, the next one player 2. Buttons go by position as on the Switch, so the right-hand
button of the four is A. If an unusual pad has the wrong layout, put a `gamecontrollerdb.txt` next to `game.exe`.

## Developer tools

- `tools/run.py <label> [--input "25:A,30:A"] [--seconds N]` — headless timed run with frame dumps,
  stats and coverage under `private/runs/<label>/`.
- `tools/contact_sheet.py <label>` — tile a run's frames into `sheet.png`.
- `tools/extract_nsp.py` — local helper: unpack your NSP with hactool and your own console's keys.

## Licence

Project code: MIT. Kirikae: MIT OR Apache-2.0. *Good Job!* is © Nintendo / Paladin Studios; this is an
unofficial fan project not affiliated with either.

## Making the game (players)

You need your own copy of Good Job! (an NSP dumped from your Switch) and the `prod.keys` from your own
console. Then, from this folder:

```powershell
powershell -ExecutionPolicy Bypass -File tools\setup.ps1 -Nsp "path\to\Good Job.nsp" -Keys "path\to\prod.keys"
```

Nothing has to be installed first: missing tools (Git, Python, Rust, hactool, and Microsoft's C++
compiler when Visual Studio is absent — you are asked to accept its licence) are fetched as pinned,
checked portable copies and deleted again afterwards. About 4 minutes on an 8-core PC (more the
first time tools are fetched). The result is `GoodJob\game.exe` with `goodjob.cfg`. That exe contains
the game: keep it to yourself.

On Linux / Steam Deck (needs git, python3, make and gcc or clang from your distribution):

```sh
tools/setup.sh --nsp "path/to/Good Job.nsp" --keys path/to/prod.keys
```

## Settings

Choose **Recomp Options** at the end of the game's own Settings screen (main menu or pause menu), or press
**F1**, **Home/Guide**, or **both sticks in** at any time. Both have the same settings, work with a controller or
the keyboard, change the running game and save to `goodjob.cfg` next to the program. The launcher changes the same file. **F11** or **Alt+Enter**
switches full screen.

**Exit Game**, below Recomp Options and in the F1 menu, closes the game after asking once more.

`goodjob.cfg` holds one `key=value` per line; `#` starts a comment:

| Setting | Values | Effect |
|---|---|---|
| `fps` | 30 (default), 60, 90, 120 | Frame rate. The Switch runs at 30; the game's logic uses measured time, so higher rates do not speed it up. |
| `fullscreen` | 0 (default) or 1 | Borderless full screen. |
| `picture` | `16:9` (default), `21:9`, `32:9` | Shows more of the level at the sides on wide screens; the title picture is stretched. Read at the next start. |
| `keep_aspect` | 1 (default) or 0 | Windows of another shape get black bars (1) or a stretched picture (0). |
| `resolution_scale` | 1 (default) to 8 | Renders at N× 1920x1080 (2 = 3840x2160). On a 1080p screen it smooths edges. |
| `anisotropy` | 0 (default) to 16 | Clearer textures on surfaces seen at an angle. |
| `shadows` | 1 (default), 2, 4 | Shadow maps at that many times the size: smoother shadow edges. |
| `contact_shading` | 0 (default) to 100 | Percent of soft darkening in corners and under objects. Not in the original. |
| `frame_queue` | 1 (default) or 0 | The game works up to one frame ahead of the screen, which hides frames that take a little longer. 0 gives less input delay but a less even picture. |
| `show_fps` | 0 (default) or 1 | Frame rate in the corner. |
| `volume` | 0 to 100 (default) | Percent. |
| `rumble` | 0 to 200 | Percent, 100 is the default. |
| `button_pictures` | `auto` (default), `xbox`, `playstation`, `nintendo`, `keyboard`, `original` | On-screen buttons. `auto` follows the controller or keyboard you use last and changes as soon as you switch; `original` keeps the game's neutral pictures. |
| `swap_ab` | 0 (default) or 1 | Swaps A with B and X with Y, for controllers with Xbox-style labels. |
| `dead_zone` | 0 to 60 | Percent of stick travel that is ignored, 20 is the default. |
| `pad_a`, `pad_l`, ... | a button | What presses that game button on the controller, by its place on a Nintendo controller. |
| `key_a`, `key_up`, ... | a key | The same for the keyboard, with American key names. |
| `one_thread_per_core` | 0 (default) or 1 | Runs the game on one logical processor per physical CPU core. |

On the test laptop (Core i7-10750H, RTX 3070) all levels hold or nearly hold 60 fps. At the full CPU clock the
heaviest level ("Gather the executives", floor 9) also runs at about 89 in 90 fps mode but does not reach 120;
the first level does. Heat or other programs that slow the CPU lower this. When the CPU cannot keep up the game still
runs at normal speed.

On the test PC (RTX 3070 Laptop) 2× costs no measurable frame rate: the game is limited by the CPU, not the GPU.
