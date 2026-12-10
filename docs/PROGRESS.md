# Progress

## 2026-12-11 — first session

- Identified the input: `Good Job! [0100B0500FE4E000][v0].nsp` (SHA-256 a03fd30c…7401), program NCA SDK 9.4.0, Unity 2018.4.14f1 IL2CPP, FMOD Studio banks.
- Framework discovery (docs/FRAMEWORK_EVALUATION.md): picked Kirikae @ 304a109.
- `kirikae info`: 13 678 870 instructions in rtld/main/subsdk0/sdk, 97.40 % lifted.
- `kirikae build`: 243 157 functions, 13 016 326 instructions reachable, 125 s, game.exe.
- Run in1/in2 (headless, scripted input): boot → Paladin splash → title → main menu (Play / Co-op / Settings) → loading → intro cutscene → first level "Get your work uniform" (reception). Correct rendering at 1920x1080, steady 30 fps (swap interval 2, the game's own cap); ~152 fps without the limit at the title.
- Log: only 8 stubbed service commands (am ISelfController 11-16, pctl 1, hid 109, hid 201 vibration). No missing SVCs/ioctls/shader instructions reported.

Milestones: discovered ✔ lifted ✔ compiled ✔ linked ✔ booted ✔ menu ✔ gameplay (level loads, untested input) — playable not yet evidenced.
