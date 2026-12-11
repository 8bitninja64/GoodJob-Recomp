# Blockers

None blocking play on Windows. Open items that need the user or hardware:
- Physical controllers (co-op with real pads, rumble) — none attached during the overnight session.
- Accepting the MSVC Build Tools licence to test the no-Visual-Studio path of setup.ps1.
- Linux GPU hardware (WSL has llvmpipe only).

- **Levels 703 and floor 9 hang while loading** (found 2026-12-11; 1× and 2×). A guest thread loops in `main+0x2a1b…` (called from `main+0x2a1e1fc`) doing FP/SIMD work and never finishes; other levels load. Likely an instruction-semantics difference in the recompiled code (FP/SIMD edge case) that makes a loop never meet its exit condition. Next: identify the IL2CPP method, then test its FP helpers against the hardware semantics.

