# Good Job! recomp — notes for Claude

- Game: Good Job! (Switch, 0100B0500FE4E000 v0, SDK 9.4.0, Unity 2018.4.14f1 IL2CPP, FMOD). NSP at repo root (ignored).
- Toolchain: Kirikae (Cor3Duo/kirikae), pinned in `tools/kirikae.commit`; checkout in `../_Tools/kirikae`; Rust in `../_Tools/rust`; cargo target `../_Tools/kt`.
- Decrypted dump: `private/game/{exefs,romfs}` (+ `romfs.bin` made by kirikae). Built game: `private/kk/game.exe`.
- Build: `python tools/build.py` (defaults to private/game → private/kk). Runs: `python tools/run.py <label> ...` (headless by default; Kirikae's window is 1280x720 logical).
- Input script times are seconds since hid start; title "press to start" ~13 s, menu ~25 s, intro cutscene, first level loads ~120 s with the in2 schedule.
- Never commit anything from private/, keys, NSP/NCA/NSO, frames or saves. Commit identity: 8bitninja64 noreply.
- Release model: ship runtime/tools only; the game is recompiled on the player's PC from their dump.
