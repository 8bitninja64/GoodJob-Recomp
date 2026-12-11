# Progress

## 2026-12-11 — first session

- Identified the input: `Good Job! [0100B0500FE4E000][v0].nsp` (SHA-256 a03fd30c…7401), program NCA SDK 9.4.0, Unity 2018.4.14f1 IL2CPP, FMOD Studio banks.
- Framework discovery (docs/FRAMEWORK_EVALUATION.md): picked Kirikae @ 304a109.
- `kirikae info`: 13 678 870 instructions in rtld/main/subsdk0/sdk, 97.40 % lifted.
- `kirikae build`: 243 157 functions, 13 016 326 instructions reachable, 125 s, game.exe.
- Run in1/in2 (headless, scripted input): boot → Paladin splash → title → main menu (Play / Co-op / Settings) → loading → intro cutscene → first level "Get your work uniform" (reception). Correct rendering at 1920x1080, steady 30 fps (swap interval 2, the game's own cap); ~152 fps without the limit at the title.
- Log: only 8 stubbed service commands (am ISelfController 11-16, pctl 1, hid 109, hid 201 vibration). No missing SVCs/ioctls/shader instructions reported.

Milestones: discovered ✔ lifted ✔ compiled ✔ linked ✔ booted ✔ menu ✔ gameplay (level loads, untested input) — playable not yet evidenced.

### Later the same session
- Profile-guided rebuild (`tools/build.py --profile private/runs/in2/game.profile`): interpreted calls 59 M → 12 k per 150 s run; 100 fps uncapped in a cutscene-heavy stretch.
- Audio: the game (FMOD) plays through `audout:u`, not `audren`. Kirikae's WAV dump only covered audren; `patches/kirikae/goodjob.patch` adds `KIRIKAE_AUDIO_DUMP` to audout. Run au1/au2: non-silent signal through title (RMS ~700), menu/cutscene (RMS 1100–2800, peaks to 21k), level 1 (RMS ~550 steady); silences only during loads.
- Run au2: scripted stick input moves the character around level 1, the camera follows, context prompts (HOLD, PICK UP, UNPLUG) and the hold-to-exit "TO MAIN MENU" bar appear. **Gameplay input works.**

### Save data fix
- Symptom: after finishing the tutorial, a new start replayed the intro. The SaveFile was 3 × 18 966 bytes: zeros, then the JSON twice.
- Cause (Kirikae runtime): `fs/IFile` Write treated Horizon's `OpenMode_AllowAppend` as POSIX append and always wrote at the end of the file. On Horizon that flag only allows a write to grow the file; data still goes at the requested offset. Unity opens the save with Write|AllowAppend, resizes it and writes at 0, so each save was appended and the game read zeros at offset 0.
- Fix in `patches/kirikae/goodjob.patch`: writes always go to their offset. Verified: repaired save loads straight to the floor select (no intro), and the game rewrites it in place (18 965 bytes, JSON at offset 0).

### Local co-op (2-4 players)
- Kirikae exposed one controller and its controller applet always answered "1 player, handheld". Co-op Play then started with one worker.
- Patch: per-player input (`input::state_for`, `player_count`): player 1 = keyboard + test scripts + first gamepad, player N = Nth gamepad (XInput on Windows, gilrs on Linux); `KIRIKAE_KEYBOARD_ALONE=1` makes the keyboard its own player; `KIRIKAE_PLAYERS=n` forces a count; `KIRIKAE_INPUT_P2` / `KIRIKAE_INPUT_FILE_P2` script player 2 for tests. HID writes Pro Controllers at NpadId 1-3 for the extra players; the controller applet reports the real count.
- Verified (run c1, `tools/drive.py start c1 --p2`): Co-op Play → floor 1 spawns two workers; each moves only with its own input. kirikae-rt unit tests 210/210 pass. Single-player path unchanged (extra slots appear only with more than one player).
- Not yet tested with two physical controllers (none connected to this PC overnight).

### Rumble
- hid 201/206 (SendVibrationValue/Values) were stubs. Patch decodes VibrationDeviceHandle (npad, device) + VibrationValue and drives the player's XInput motors (low band → heavy motor, high band → light motor, strongest of the two Joy-Con halves, curve (a+√a)/2, `KIRIKAE_RUMBLE_GAIN`, `KIRIKAE_NO_RUMBLE=1`). Linux: no-op for now.
- Verified by trace (`KIRIKAE_TRACE_RUMBLE=2`): handles 0x00000003/0x00010003 (Pro Controller, npad 0, devices 0/1), idle value 0@160 Hz/0@320 Hz, the Settings → Rumble toggle sends non-zero 160 Hz pulses. Not felt on a physical pad yet (none connected).
