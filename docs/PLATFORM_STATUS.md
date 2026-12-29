# Platform status (evidence-based)

| Target | Compile | Smoke | Gameplay | Last tested | Command/evidence | Blockers |
|---|---|---|---|---|---|---|
| Windows x86-64 | Yes | Yes | Tutorial played; all 9 floor hubs; levels 101 and 401 played (goo counter fixed); co-op 2 players (scripted); saves persist | 2026-12-11 | runs c1, g2, h1; `tools/setup.ps1` | A few levels finished to the results screen by the owner (reported 2026-12-30) |
| Linux x86-64 (WSL2) | Yes | Yes (headless, llvmpipe: title, menus, floor select, Reception hub) | Not tested (no GPU in WSL) | 2026-12-22 | fresh clone + `tools/setup.sh`, clean pinned Kirikae; runtime tests 225/225 | Real Linux GPU/controller untested; Linux rumble untested |
| SteamOS hardware | Not tested | Not tested | Not tested | — | — | — |

## Architecture and portability
- Shared core/codegen: Kirikae (Rust, Cranelift) — same recompiler and runtime on Windows and Linux.
- Windows-only dependencies: none in this repo; Kirikae runtime uses winit/Vulkan/cpal (cross-platform), XInput on Windows, evdev on Linux.
- Linux runtime backend: upstream Kirikae X11/Wayland + ALSA.
- WSL2 test environment: Ubuntu 26.04 — native build and headless smoke runs pass (llvmpipe, so no Linux performance numbers yet).
- Note: Proton success is not a native Linux result; WSL2 is not SteamOS hardware validation.

## Player setup scripts (2026-12-11)
- Windows `tools/setup.ps1`: tested end to end with the real NSP + keys (portable Rust 1.100.1 and hactool fetched, VS Build Tools found): 4 min, exe boots to the title; portable tools removed afterwards. The portable-MSVC path (no Visual Studio) is NOT tested here: it needs accepting Microsoft's Build Tools licence, left to the user.
- Linux `tools/setup.sh` (WSL Ubuntu 26.04, clean copy of the repo files): portable Rust, hactool 1.4.0 built from source, NSP recognised as v0, game built in 110 s, headless smoke reaches first frame (llvmpipe).
