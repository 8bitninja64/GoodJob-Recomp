# Blockers

None blocking play on Windows. Open items that need the user or hardware:
- Physical controllers (co-op with real pads, rumble) — none attached during the overnight session.
- Accepting the MSVC Build Tools licence to test the no-Visual-Studio path of setup.ps1.
- Linux GPU hardware (WSL has llvmpipe only).

- ~~Levels 703 and floor 9 hang while loading~~ — fixed 2026-12-11 (host flush-to-zero codegen + scheduler starvation rule; see PROGRESS).
