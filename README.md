# Good Job! — native PC port (static recompilation)

A native Windows (and, planned, Linux) port of the Nintendo Switch game **Good Job!** (title
`0100B0500FE4E000`, version 0) by static recompilation with [Kirikae](https://github.com/Cor3Duo/kirikae):
the game's ARM64 code is translated ahead of time into native x86-64 code and linked with a runtime that
reimplements the Switch system services and GPU on the PC (Vulkan).

**Bring your own game.** This repository contains no game code, assets, keys or firmware. The game is
recompiled on your own PC from a dump of a copy you own.

Status: early bring-up. Boots, title screen, main menu, intro cutscene and the first level load and
render correctly at the game's own 30 fps (Windows). See `docs/PROGRESS.md`.

## Build

Requirements: Git, Python 3 (with Pillow for the test tools), Rust (`cargo`), and on Windows the
Visual Studio 2022 Build Tools (Desktop development with C++). A Vulkan 1.3 GPU to play.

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

## 60 fps mode

The Switch game runs at 30 fps. Its logic uses measured time, so it can present every frame instead:
create `goodjob.cfg` next to `game.exe` containing `fps = 60` (or set `GOODJOB_FPS=60`). On a CPU that
cannot hold 60 the game still runs at normal speed, just below 60 fps.

On the test laptop (Core i7-10750H, 6 cores) all 32 levels average 58.6 to 60 fps in normal play. Most
hold 60; "Gather the executives" (floor 9) dips to about 55 in busy
moments. Heat or other programs that slow the CPU lower this further. On a CPU with more threads than cores, `one_thread_per_core = 1` may help slightly (it
keeps the game's main thread off a shared core).

## Graphics settings

Also in `goodjob.cfg` (one `key = value` per line, `#` starts a comment):

| Setting | Values | Effect |
|---|---|---|
| `resolution_scale` | 1 (default) to 8 | Renders the game's screen-sized images at N× 1920x1080 (2 = 3840x2160, 3 = 5760x3240). Sharper on high-resolution screens; on a 1080p screen it acts as supersampling and smooths edges. Same as `KIRIKAE_RES_SCALE`. |
| `anisotropy` | 1 to 16 | Raises texture filtering on surfaces seen at an angle. Same as `KIRIKAE_ANISOTROPY`. |
| `keep_aspect` | 1 (default) or 0 | 1 keeps the 16:9 picture with black bars when the window has another shape; 0 stretches it. Same as `KIRIKAE_KEEP_ASPECT`. |
| `frame_queue` | 1 (default) or 0 | In 60 fps mode the game works up to one frame ahead of the screen, which hides frames that take a little longer. 0 gives one frame less input delay but a less even picture. Same as `KIRIKAE_FRAME_QUEUE`. |
| `one_thread_per_core` | 0 (default) or 1 | 1 runs the game on one logical processor per physical CPU core. Same as `KIRIKAE_ONE_THREAD_PER_CORE`. |

Example:

```
fps = 60
resolution_scale = 2
anisotropy = 16
```

On the test PC (RTX 3070 Laptop) 2× costs no measurable frame rate: the game is limited by the CPU, not the GPU.
