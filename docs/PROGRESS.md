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
- hid 201/206 (SendVibrationValue/Values) were stubs. Patch decodes VibrationDeviceHandle (npad, device) + VibrationValue and drives the player's XInput motors (low band → heavy motor, high band → light motor, strongest of the two Joy-Con halves, curve (a+√a)/2, `KIRIKAE_RUMBLE_GAIN`, `KIRIKAE_NO_RUMBLE=1`). Linux: gilrs force feedback (strong/weak effects, renewed at most every 50 ms; compiles and unit tests pass in WSL, untested on a real pad).
- Verified by trace (`KIRIKAE_TRACE_RUMBLE=2`): handles 0x00000003/0x00010003 (Pro Controller, npad 0, devices 0/1), idle value 0@160 Hz/0@320 Hz, the Settings → Rumble toggle sends non-zero 160 Hz pulses. Not felt on a physical pad yet (none connected).

### Goo counter (level 401) — copy-engine reads of GPU-drawn images
- Symptom: in 401 "Goo Production" the mop clears goo on screen but "CLEAN UP THE GOO" stays at 0% (run fl), so the level cannot be finished.
- Cause: the game counts goo with `AsyncGPUReadback` + `CountGooPixelsJob` (IL2CPP metadata). On NVN the readback is a copy-engine (DMA, class 0xb0b5) copy from a block-linear render target to pitch memory. Kirikae read the source from guest memory, but a render target drawn on the GPU lives only in a Vulkan image (`gpu_dirty`); guest memory held stale data. `KIRIKAE_TRACE_DMA=1` showed every block-linear DMA source was such an image (48x48, 96x94, 64x55 RGBA8 sRGB).
- Fix (patch): `Side::read` for block-linear sources asks the renderer (`read_drawn_rows`) for the rows of a GPU-drawn colour image at that address first; falls back to guest memory. `KIRIKAE_NO_DMA_IMAGE_READ=1` turns it off for A/B tests; the exit stats count "copy-engine image reads".
- Verified (run g2): counter rises 0% → 2% → 3% while mopping; fps unchanged (28-30 capped, 47-70 uncapped, worst frame ~80 ms, same as before); kirikae-rt tests 210/210.
- Test save: `private/fixtures/all_unlocked` (floor1_hub + CheatSaveData allFloors/allLevelsUnlockedByCheat) opens floors 0-9; all nine floors render in the elevator view.

### Floor hub sweep (run h1)
- With the all_unlocked save, the elevator visited floors 1-9 in one session: every hub loads and renders (Finance, Logistics, Recreation, Research, Marketing, Manufacturing, Robotics, Executive, Penthouse); no errors in the log. RomFS has no video files (FMOD banks + asset bundles only), so no video decoder is needed.

### 60 fps mode (game plugin)
- `plugin/` is a Kirikae plugin crate (GameHooks): with `GOODJOB_FPS=60` or `goodjob.cfg` (`fps = 60`) it turns the game's swap interval 2 into 1. `tools/build.py` writes the plugin's Cargo.toml (from `plugin/Cargo.toml.in`) into `<out>/goodjob-plugin` with the runtime path it builds against.
- Speed check: uncapped (~50 fps, run u1) the level stopwatch went 00:04 → 00:35 in 30.5 s wall; in 60 fps mode (run s60, 44-54 fps on this PC in level 401) 00:04 → 00:34 in ~30 s. Game logic is time-based, so higher frame rates do not speed the game up.
- Default stays 30 fps (accuracy first).

### Performance notes
- Stats (run s60, level 401): one global guest lock; main game thread ~15 ms native per frame, render thread ~5 ms, two job workers ~4 ms each. Bound by generated-code speed on the main thread, not GPU (8 s GPU work in ~140 s).
- `--fast-regs` (Kirikae codegen option, `tools/build.py --fast-regs`): floor-1 hub uncapped 86-87 fps vs 89-90 fps default — no gain, not used.
- Copy-engine image reads cost ~3.9 s "reading back" per ~140 s run (each waits for the GPU); acceptable, a candidate if levels with many readbacks hitch.

### Level 303 Swimming Pool (run f3)
- Entered from the floor 3 hub: objective "Gather the pool toys 0/30", HUD/timer fine; translucent pool water with visible steps, floating mattress, wall fade when the worker walks behind a wall: all render correctly.
- Doors: walk into the frame from the hub side and push through; the level banner text animates in (a shot taken early shows only the number).

### Level 701 Assembly Line (run f7)
- Floor 7 hub renders; 701 entered: "Construct the mini-bots 0/3", conveyor belts, robot arm with translucent red light beam, parts on the belt; no visual faults seen in the intro or first seconds of play.

### Graphics options: resolution scale, anisotropy, aspect (2026-12-11)
- The game renders natively at 1920x1080 (HDR R11G11B10 scene, D24S8 depth, bloom chain 960x540 → 240x135). Unity on Switch fixes that size: reporting a 3840x2160 display (`KIRIKAE_DISPLAY_RES`, am 60 / omm 11, 50) changes nothing (run td4).
- Patch: `KIRIKAE_RES_SCALE=N` (gpu/vulkan/scale.rs). Block-linear render targets the size of the screen or a power-of-two fraction of it (≥64 px wide) are created N× larger; viewport, scissor, render area and clear rectangles are scaled; copies between images of different scales blit; uploads go through an unscaled stand-in; readbacks (frame dumps, copy-engine reads, `KIRIKAE_TARGET_DUMP`) blit down to guest size first (box filter for colour, nearest for depth/integer). Present blits the large image into the window, so on a 1080p window it is 4× supersampling. Small targets (goo masks 48x48–96x94, UI atlases, LUTs) and pitch-linear targets stay 1×.
- Verified at 2×: targets are 3840x2160 (run rs2, `KIRIKAE_TARGET_DUMP_FULL=1`); title, menu, credits, floor-0 select, floor-4 hub and level 401 render correctly with smoother edges (runs hub1/hub2 side by side, g4); level 401 copy-engine goo reads keep working (3498 reads, no errors); hub uncapped 88 fps at both 1× and 2×, level 401 48–60 fps (same as 1×). kirikae-rt tests 210/210; Linux (WSL) compiles.
- `KIRIKAE_ANISOTROPY=N` raises anisotropic filtering of mipmapped linear colour samplers. `KIRIKAE_KEEP_ASPECT=1` letterboxes the picture in non-16:9 windows (verified in an 800x600 window, run win43).
- Player setting: `goodjob.cfg` keys `resolution_scale`, `anisotropy`, `keep_aspect` (default 1); the plugin copies them into those variables at start.

### Level check at 2× (2026-12-11)
- Patch: a scale-risk detector. The shader translator records texture handles read by texel position or size query (TLD/TLDS/TXQ, `Shader::fetched`); the renderer logs a `scale:` line once per case when such a texture, or a storage image, is a scaled image, or when one draw mixes scaled and unscaled targets.
- Entered at 2× (all_unlocked save, one level per floor): 102 Accounting, 202 Waste Management, 303 Swimming Pool (water, glass, wall see-through), 401 Goo Production, 503 Design Department, 602 Fulfillment Center (conveyor, counter), 802 The Archives, plus every floor hub 1-9 and the floor 9 level intro. All render correctly; **no `scale:` line in any run**.
- **Found: level 703 "Machine Learning" and the floor 9 level hang while loading** (frames stop, 0 fps). Same at 1× (703 reproduced), so not caused by scaling. One guest thread (priority 29, core 2) runs native code without end in `main+0x2a1b…` called from `main+0x2a1e1fc`, with millions of SIMD/FP helper calls; the other core-2 threads wait for the core. Logs: `private/evidence/hang_703_2x.log`, `hang_901_2x.log`.

### Level 703 and floor 9 load hang fixed (2026-12-11)
- Cause: FMOD's mixer thread (priority 29, pinned to core 2) mixes once per audio-renderer tick (5 ms). In these levels its DSP (biquad filters: scalar `fmadd`/`fmsub`, `main+0x2a45ec8`, `main+0x2a1b3e0`, `main+0x29ac6a0`) took longer than a tick in recompiled code, so it never blocked and starved every lower-priority thread pinned to core 2 (loaders, Unity's render thread) while cores 0, 1 and 3 sat idle. Found with a host-side RIP sampler on a relinked exe with a linker map (`kirikae_g_<guest address>` symbols).
- Fix 1 (codegen, big win): the runtime mirrors guest FPCR.FZ into the host (MXCSR FTZ+DAZ; `cpu::host_flush`, called on every FPCR write), so recompiled float ops need no per-op subnormal checks (~20 x86 instructions each). Kept exact: min/max keep the checks (Cranelift's ±0 handling would leak a subnormal), and results equal to ± the smallest normal take the slow path (x86 detects tininess after rounding). Recompiler op tests (incl. flush-to-zero edges) pass with the tests mirroring FZ like the runtime. Floor 9 level mixer: ~80 % → ~42 % of a core, 6 → ~16 fps.
- Fix 2 (scheduler): a thread that has waited ≥ 2 ms (`KIRIKAE_STARVE_MS`) for its core while another emulated core is idle may take the idle core, even outside its affinity mask; waiters re-check periodically. Horizon never needs this; here guest code can be slower than on the console.
- Verified: level 703 at 2× loads, ~29 fps, mixer ~12 %; floor 9 level at 2× loads (several runs), ~16.5 fps. Before: both froze on the loading screen at 1× and 2×.
- Remaining: in the floor 9 level the Unity main thread needs ~57 ms native per frame (heavy SIMD helper use), so it runs ~16 fps.


### 60 fps in every level (2026-12-11/12)
Goal: a locked 60 in 60 fps mode (`fps = 60`). The heaviest level is floor 9 "Gather the Executives"; measured at 1× on the dev laptop (i7-10750H, 6 cores/12 threads, throttles under load), `KIRIKAE_STATS=fps`, after ~110 s once the level runs.

| Step (Kirikae patch) | Floor 9 fps (60 fps mode) |
|---|---|
| Start of this work (after the load-hang fix) | ~16 |
| NEON lifting, 128-bit vector registers, lazy flags, call-site cache, tail calls (da0668a) | 51-54 |
| Small leaf functions inlined, System V guest calls, register-planner fix (cff75af) | 54-56 |
| Mask only the base register of guest accesses, guard pages both sides (32e8566) | 56-58 |
| Hot functions placed together in game.exe (`profiles/goodjob.hot`) (5c33c94) | 57-58 |
| Slow paths moved out as cold blocks (496eeaa) | 57-59, uncapped 61-64 |
| Frame limiter keeps its schedule after a late frame (97afa83) | 58-59 |
| Register cache holds a guest register across blocks only if read soon (2062fd0) | 58-59.6; no limit 60-62 |
| FRSQRTE inlined (Unity job workers called it ~3 M/s) (741aa44) | same; workers cheaper |
| Optional one thread per core (opt-in) | +0-1 |

- Level 703 "Machine Learning" (heaviest before floor 9): a steady 60.0 fps, 150-170 without the limit (run l703).
- Same build: level 101 (`tools/bench_level101.input`) 60.0 fps, 148-195 uncapped; floor hubs 1, 4, 6, 8 60.0 fps, 108-150 uncapped (runs b101, hub1-hub8).
- `KIRIKAE_ONE_THREAD_PER_CORE=1` / `goodjob.cfg one_thread_per_core = 1` keeps one logical processor per physical core. Floor 9 back to back: 57.8-59.0 with it, 57.4-58.8 without, worst frames longer; so it stays off by default.
- Floor 9 frames over 45 ms in the level were only the frame dumps of the measuring runs; about a third of its frames take 18-25 ms, so the frame time varies a lot around 16 ms.
- Floor 9 is bound by the Unity main thread's recompiled code (~15 ms per frame); its hottest instructions wait on guest data loads (pointer chasing through game objects). Not the render thread (removing its core wait changed nothing) and not helpers (~160 k op calls/s).
- Method: relink with a linker map (`cargo rustc ... -C link-arg=/MAP:`), sample one guest thread's RIP from outside, attribute to `kirikae_g_<guest address>`; `tools/hot_list.py` turns such samples into the hot list. `KIRIKAE_HITCH_MS=<ms>` logs long frames; `KIRIKAE_SIMD_HIST=<file>` writes interpreted SIMD words and op-helper counts.
- Measurement noise: other work on the PC (builds) drops fps by 10-40 % for minutes; compare runs back to back and repeat.
- Tried without gain, not kept: a pinned host register for the memory base; register lookahead 0 or `all`; `KIRIKAE_STARVE_MS=0`; keeping callee-saved guest registers (x19-x29, SP) cached across guest calls (57.4-59.2, same as before, and unsafe for compiler-outlined fragments that break AAPCS64).

### Steady frame times: the frame queue (2026-12-12)
The limiter showed each frame as soon as it was done and slept afterwards, so every difference in work reached the screen: floor 9 averaged 60 but a third of its frames came 18 ms or more after the one before. Now a frame is rendered and submitted at once but presented at its 60 Hz slot by its own thread (`crates/rt/src/gpu/vulkan/pacer.rs`), and in 60 fps mode the game may be one finished frame ahead (`KIRIKAE_FRAME_QUEUE=1`, `goodjob.cfg frame_queue`, default on at 60; one more frame of input delay). At 30 fps there is no queue, only the steady slot.

Floor 9 at 1x, 60 fps mode, 90 s in the level (`KIRIKAE_HITCH_MS=17`):

| Build | fps per 10 s | frames ≥ 18 ms | ≥ 25 ms | worst |
|---|---|---|---|---|
| Before | 59.8-60.1 | 34.4 % | 0.39 % | 53 ms |
| Steady slot, no queue | 59.5-60.1 | 4.0 % | 0.15 % | 73 ms |
| Queue of one | 59.9-60.1 | 1.0 % | 0.07 % | 42 ms |
| Queue of one, in a window | 59.9-60.1 | 0.67 % | 0 | 22 ms |
| Before, 3 CPU cores only | 59.1-60.0 | 34.5 % | 0.58 % | 117 ms |
| Queue of one, 3 CPU cores only | 60.0 | 0.83 % | 0.09 % | 39 ms |

- The 57-59 fps reported for floor 9 earlier came from runs with the CPU slowed down: the same build gives 60 capped and about 73 without the limit on a quiet machine, and 30 under heavy outside load. Log the clock (`% Processor Performance`) and outside load with every comparison, and alternate builds.
- Tried, not merged (local branch `experiment/carried-registers`): passing guest registers (x0, SP, also x1/x2) and the return pc between recompiled functions in host registers, with Cranelift's `Tail` convention and real tail calls. Exact (no AAPCS64 assumption) and fully tested, but floor 9 without the limit went from 73.0 to 74.3 fps at best (x0 and SP), and more registers were slower.

### Direct memory: guest addresses used as they are (2026-12-12)
Recompiled code used to turn every guest address into `base + (address & 39-bit mask)`. The recompiler now has three modes (`kirikae build --memory`, `tools/build.py --memory`, `KIRIKAE_MEMORY`); this port builds `direct`. The idea comes from reading Hotel-Luigi (GPL-3.0; no code taken).

Floor 9 at 1x, 60 fps mode, `KIRIKAE_NO_FRAME_LIMIT=1`, three alternating rounds on a quiet PC, only 10 s windows with under 2.5 CPUs of outside load:

| Mode | How | game.exe | median fps | fps per 100 % clock |
|---|---|---|---|---|
| masked | base + (address & mask) | 546 MB | 72.1 | 47.3 |
| unmasked | base + address | 505 MB | 75.0 | 50.2 |
| direct | address | 485 MB | 77.6 (+7.6 %) | 51.6 (+9 %) |

- Direct needs guest memory at its real addresses. The code range (0x800_0000 up to 0x7f00_0000) is fixed; heap, stack and alias regions start at their usual places and move to the next free 4 GB step when Windows has already put something there (`GuestMemory::new_direct`). Without the move about 1 start in 12 failed (12 of 150 moved a region); with it 150 of 150 starts work.
- Found on the way: with the base at null, `ptr.add` lets the compiler assume the result is null too, so checks like `Option<&[u8]>` said "not mapped" (missing pushbuffers). Offsets from the base use `wrapping_add`.
- A bad guest pointer can now reach memory outside the guest. `fault.rs` still names the guest function when recompiled code faults; build with `--memory masked` to isolate such a fault.
- Linux (WSL, software Vulkan): builds, 216 runtime tests pass, 25 of 25 starts show a frame without moving a region.

### All 32 levels at 60 fps (2026-12-12)
Each level entered through a private test shortcut, 60 s of roaming and grabbing, 1x, 60 fps mode, quiet PC. Levels 1-1 to 5-3 except 4-2 and 4-3 ran on the masked build, the rest on the direct one. Every level loads and renders correctly in the pictures taken. The test's own pictures cause about 0.17 % late frames.

| Level | avg fps | lowest 10 s | frames ≥ 18 ms |
|---|---|---|---|
| 7-C Power the giant reactor | 58.6 | 57.2 | 12.5 % |
| 4-2 Heat up the rooms | 58.6 | 55.6 | 8.1 % |
| 5-2 | 59.6 | 58.6 | 2.5 % |
| 5-1 | 59.6 | 58.9 | 2.4 % |
| 4-C | 59.2 | 56.9 | 2.4 % |
| 8-1 Deliver the packages | 59.6 | 59.4 | 2.2 % |
| 6-2 Ship the packages | 59.7 | 58.6 | 1.8 % |
| 5-3 | 59.6 | 59.0 | 1.8 % |
| 3-3 | 59.9 | 58.5 | 1.5 % |
| 1-C | 59.9 | 59.3 | 1.1 % |
| 9-1 Gather the executives | 59.5 | 56.9 | 0.8 % |
| 6-1 Sort the packages | (the test left and reloaded the level) | | |
| the other 20 | 59.8-60.0 | 59.3-60.0 | 0.1-0.7 % |

- Cause of 4-2 and 7-C: see the next section.

### Native vector and float code (2026-12-13)
Cause of the late frames in 4-2 and 7-C: the Unity main thread. While the player carries an object, `HoldableObject.AdjustTargetHeightEnumerator` (main+1353f0) runs several PhysX box casts and overlaps against mesh colliders every frame. That code is mostly NEON, and the recompiler translated it lane by lane through general registers (the hottest function was 44 KB of x86 code).

What changed in the recompiler (all in `patches/kirikae`):

- `crates/recomp/src/clif/vector.rs` compiles most NEON and scalar float instructions directly to host vector instructions: arithmetic, compares, min/max, fused multiply-add, conversions, permutes, shifts, by-element forms. Whole-register loads and stores are one 16-byte access. FCMP and the branch or select that reads it are fused, also across blocks.
- NaN results still go to the exact helper. `--fp fast` (the default in `tools/build.py`, `KIRIKAE_FP`) leaves out one check: with flush-to-zero on, a result just below the smallest normal number that rounds up to it stays, where the Switch gives zero. `--fp exact` keeps every bit.
- FRECPE reads a table, like FRSQRTE.
- The scheduler returns at once when every runnable thread already has its own core, instead of reading the clock and building lists at every system call.
- `profiles/goodjob.hot` now also has the functions sampled in 4-2 and 7-C (4717 functions).

Standing still, 1x, no frame limit, same view in every run, builds alternated twice, CPU at about 110 % of base clock:

| Level | Before (803aab3) | Native vector and float code | Gain |
|---|---|---|---|
| 4-2 | 58-69, median 66 | 83-91, median 86 | +31 % |
| 9-1 | 51-56, median 53 | 61-67, median 64 | +20 % |

Tests: each of 9000 random vector and float instructions, and random 10-instruction sequences, gives the same bits as the reference in both float modes. 40 of 40 starts show a frame.

### Mutexes are freed, not handed over (2026-12-13)
Unity's main thread wakes its job workers through SDK semaphores (a mutex and a condition variable). Horizon makes the woken thread the owner of the mutex at once. Here waking a thread takes the host tens of microseconds, so the main thread's next signal had to wait for the worker it had just woken: about 10 % of the main thread's time in 9-1.

`crates/rt/src/arbiter.rs` now frees the mutex and wakes its waiters to take it. The SDK's lock code checks the owner after ArbitrateLock and tries again; for condition variable waiters the runtime takes the mutex before WaitProcessWideKeyAtomic returns. A thread that misses the mutex once is handed it the next time. `KIRIKAE_LOCK_HANDOFF=1` restores the old behaviour.

9-1, same exe, two alternating rounds: 61-66 fps handed over, 66-71 freed (+10 %).

A new guest test program (`semaphore_nro`) releases a semaphore 12000 times for three workers, with and without timeouts, interpreted and compiled. It fails at once if the re-lock is left out on purpose.

- Tried without gain, not kept: spinning 20 or 50 µs on a mutex whose holder is running, before sleeping; freeing the mutex for ArbitrateLock waiters only.
- Measuring: compare standing still at the start of the level, without the frame limit, and look at the picture of every run. Walking ended in different places, once in the "back to the lobby" dialog, which runs 25 % faster. Roaming runs differ too much for small changes.
- The one 2.5 s stall seen in 7-C runs is the level loading again after a restart, not slow code.

### Levels drawn almost black: stale palettes (2026-12-13)
Now and then a level was drawn almost black for the whole session, with only the background, the UI and shiny parts right (seen in 2-1 and 6-1, in about 1 of 20 starts; the build from before the vector work had it too).

Cause: objects take their colours from small palette textures (32x32 and 16x16). The game writes them to staging memory and copies them with the 2D engine. `Renderer::blit` used the image it already had for the staging address and never looked at guest memory again, so when a level's staging buffer landed on an address used before, the level got an older palette. Staging addresses depend on loading order, hence the rarity.

Fix: `current_surface` in `crates/rt/src/gpu/vulkan/images.rs` reads the surface from guest memory again before a blit, unless the GPU wrote the image. Before: 2 of 48 palette copies were stale in 3 of 4 starts (mostly unseen, the palette was not used by that level). After: 0 of 384 in 8 starts. Test: `a_blit_reads_reused_staging_memory_again` (needs a Vulkan device), which fails without the fix.

- How it was found: start four copies of the game at once (more timing variety), look at the brightness of the picture, and compare one traced frame of a dark run with a normal one. All constant buffers and textures in guest memory were the same; only the palettes, whose contents come from a GPU copy, were left.
- Not checked: storage images (compute) look up an existing image the same way. No fault seen.

### All 32 levels again with the faster build (2026-12-13)
Same test as on 2026-12-12 (60-70 s of roaming and grabbing, 1x, 60 fps mode), two sweeps: last night with commit 1e0dd5b and today with 7a1d355 (same game code, palette fix). Every level loads and looks right in today's pictures. Both sweeps ran with other programs using the CPU at times, unlike the first table, so late frames are an upper limit, and the two sweeps of one level can differ a lot.

| Level | avg fps (both sweeps) | lowest 10 s | frames >= 18 ms | first table |
|---|---|---|---|---|
| 9-1 Gather the executives | 57.4-58.9 | 53.3 | 4.9-15.5 % | 0.8 % (quiet PC) |
| 7-C Power the giant reactor | 58.7-59.6 | 57.9 | 1.5-10.9 % | 12.5 % |
| 1-C | 58.3-59.9 | 56.5 | 1.1-10.1 % | 1.1 % |
| 7-3 | 59.3-60.0 | 55.9 | 0.2-3.9 % | |
| 4-2 Heat up the rooms | 59.3-59.7 | 58.4 | 1.4-3.2 % | 8.1 % |
| 3-3 | 59.7-60.0 | 59.4 | 0.6-3.0 % | 1.5 % |
| 4-3 | 59.5-59.9 | 57.4 | 1.2-2.4 % | |
| 3-1 | 59.3-59.7 | 58.4 | 0.5-2.2 % | |
| 7-1 | 59.6-59.7 | 58.4 | 1.8-2.1 % | |
| 1-2 | 59.7 | 59.3 | 1.7-2.0 % | |
| 6-1 Sort the packages | (the test reloads the level) | | | |
| the other 21 | 59.5-60.0 | 58.9 | 0.1-1.8 % | |

With the old build (803aab3) right next to the new one on the same busy PC, 9-1 went from 49.3 fps (60 % late frames) to 58.2-58.9 fps (5-11 %).
- Linux (WSL, software Vulkan): builds, all recompiler and runtime tests pass, 25 of 25 starts show a frame.

### Shorter recompiled code (2026-12-13)
The late frames in 9-1 are plain main-thread work, spread over about 2400 functions with no hot spot. What they shared was code size: the x86 code of the hottest functions was about 17 times the size of the guest code. Four changes, all in the recompiler and runtime:

- `--fp fast` no longer checks every float result for NaN. The result is NaN in the same cases as on the Switch, but the sign and payload bits of the NaN can differ. `--fp exact` still keeps every bit.
- Calls between recompiled functions are near calls (5 bytes instead of 13), and no longer write the guest pc first.
- Compiled code gets the CPU state pointer plus 0x80, so x0-x30 and sp are reached with one-byte offsets.
- Indirect calls look the target up in one table indexed by guest address (`abi::OFF_TARGETS`), instead of a cache per call site with an address check. TPIDR reads are inline.

`game.exe` went from 432 to 353 MB, the 500 hottest functions from 3978 to 2416 KB.

60 fps mode, 70 s of roaming, old build (f9d2f21) and new build in turns on the same PC:

| Level | frames >= 18 ms before | after |
|---|---|---|
| 9-1 | 22.3, 23.3, 16.4 % | 6.6, 2.5, 11.6 % |
| 9-1, average fps | 56.7, 55.8, 57.7 | 59.1, 59.8, 58.7 |
| 7-C | 2.1, 1.4 % | 0.5, 1.5 % |

One 7-C run of each build is left out: the scripted player went back to the lobby and the level loaded again (a 2.7 s frame). 9-1 is better but still not locked to 60 on this laptop.

- Standing still without the limit the gain is smaller, 3-7 %, with large differences between rounds. The laptop is power limited, so the clock moves with everything else that runs.
- Tried without gain: ranking the hot list again with the roaming samples (+0.6 +- 2.7 %).
- Not tried: leaving out stores of registers that no caller reads. Register stores are about 5 % of the hot instructions, so it could give 1-2 % for a whole-program analysis.

### Characters' arms: the wrong buffer in the skinning shader (2026-12-13)
Every character had its arms stretched out to the sides, with sawtooth edges (reported by the user from the pictures). The game's only compute shader skins the meshes: each vertex blends up to four bone matrices. The bone matrices and weights in guest memory were right, the result was not.

Cause: guest shaders load from plain GPU addresses, and the translator must find out which buffer an address belongs to. `storage_source` in `crates/maxwell/src/translate.rs` walks back through the instructions that made the address. For a register copy (`MOV`) it also followed the first operand, which MOV does not have: the field is encoded as 0, so the search went on with whatever R0 held, here an address in the vertex buffer. Loads of some matrix elements then read the wrong buffer. The search now skips that field, and stops at loaded data, which is never part of an address's base.

Test: `a_copied_address_keeps_its_storage_buffer`. How it was found: dump the inputs of one dispatch, compute the skinning in Python, and compare it with what the GPU wrote.

### The CPU clock decides 9-1: same build, laptop in discrete graphics mode (2026-12-14)
Build 3b974cc, the same roaming test, after the user switched the laptop to discrete graphics mode and restarted it. Two headless and two windowed runs (960x540) per level:

| Level | frames >= 18 ms, 2026-12-13 | now | without the limit | CPU clock before | now |
|---|---|---|---|---|---|
| 9-1 | 2.5-11.6 % | 0.1-0.45 % | 109-135 fps | about 100-130 % | 170-172 % |
| 7-C | 0.5-1.5 % | 0.02-0.12 % | 140-180 fps | about 94-116 % | 171-174 % |

12 minutes of roaming in 9-1 in a window at 2x: 59.6-59.8 fps, 0.6-0.9 % late frames (pictures every 600 frames included), clock 168 % falling to 160 %, thermal zone at 97 C, GPU 95 W and 86 C.

The GPU ran at the same clock (1620 MHz) both days, so the gain is CPU clock, not graphics speed. Not separated: the restart and less background load (the WMI polling of 2026-12-13 was gone) came together with the mode change.

### Controllers of every kind through SDL3 (2026-12-14)
First play test: the user's controller (8BitDo Ultimate 2 over Bluetooth, 2DC8:6012) did nothing. It is a plain HID game controller, and the Windows code only read XInput.

- `input.rs` `mod sdl`: SDL3 loaded at run time (next to the program; also the system's copy on Linux), on its own 250 Hz thread, with rumble and hot-plug. XInput (Windows) and gilrs (Linux) remain the fallback.
- Pads join with their first input, so idle or phantom devices take no player's place. Before, every connected pad counted as a player at once.
- Pads SDL has no layout for get a generic one (`generic_mapping`); `gamecontrollerdb.txt` next to the program adds or corrects layouts.
- `KIRIKAE_GAMEPADS=0` turns controllers off; `drive.py`, `run.py` and `smoke.sh` set it, so a pad in use does not disturb test runs.
- `setup.ps1` fetches the pinned SDL 3.4.22 and layout list. `setup.sh` does not: Linux uses the distribution's SDL3 or gilrs.
- Checked: runtime tests pass on Windows (218) and Linux (219); SDL names the 8BitDo, has its layout and accepts rumble; the game logs it as connected. Not checked: other controller models, two pads at once, the SDL path on Linux with a real pad.

### Settings menu, ultrawide, 120 fps, shadows and contact shading (2026-12-14)
- Runtime `settings.rs`: options that change while the game runs; each still starts from its `KIRIKAE_*` variable. Resolution, anisotropy and shadow scale re-create the affected images with their contents.
- Plugin: `menu.rs` (F1, Home, both sticks; pages Settings, Graphics, Controller, Buttons), `config.rs` (keeps comments), `text.rs` + `font.bin` (DejaVu Sans Bold, `tools/make_font.py`). Drawn by the runtime into the swapchain image after the game's picture.
- Controllers: round, rescaled dead zone; remapping; A/B swap.
- Full screen: borderless, F11 or Alt+Enter. **Not seen running yet** (tests never cover the user's screen).
- 120 fps: the same scripted walk and grab in 1-1 works at 30, 60 and 120. 1-1 holds 119 fps. 9-1 (headless, 1x): 88.6-89.5 in 90 mode; does not hold 120, and the CPU reaches 97 C there. Only walking, grabbing and menus were compared, not throwing or vehicles.
- Ultrawide: the game has its 1920x1080 in the code (Unity's Switch screen manager, back buffer and window textures), not in what the system reports. `kirikae build --patch` replaces instructions before compiling; `patches/goodjob.words` turns the width constants into reads of a made-up system register (`ScreenWidth`), so one build serves every width. The interpreter fallback still sees the original words. Seen right: title, intro, 1-1 and the "level in progress" dialog in 21:9, 9-1 in 21:9 and 32:9; the HUD stays in the corners. The title screen's background is one picture and is stretched.
- Shadows: the game picks a 2048 map at 1920 wide (4096 at 3840). At 2x the stair-steps at 1080p are gone; 4x looks the same as 2x there.
- Contact shading (`contact.rs`, `shaders/`): the scene pass draws all solid objects first, then the see-through ones; the shading goes in between, from the depth buffer, so glass, HUD and menus stay clean. The projection is found in the constant buffers of the first draws. The first version took an object's matrix for the camera; see the test `refuses_other_matrices`. No measurable frame rate cost at 1x.
- `tools/build.py` now updates a checkout patched by an older version: `git checkout` leaves files the old patch had added. Tested from the published patch to this one.
- Heat: at 2x 21:9 in 9-1 the GPU reached 80 C (the test guard's limit) on this laptop.
- Remapping was tried in the game with scripted input (scripts now count as a controller, remapping included); not with a real pad.
- Tests: all recompiler, shader, runtime (223 Windows, 224 Linux) and plugin tests pass. Linux (WSL, software Vulkan): builds, title screen in 16:9 and 21:9 with contact shading and shadows set; no level was played there.

### All settings in the game's own Settings screen (2026-12-14)
- Settings (main menu and pause menu) has a last row "Recomp Options" with every F1 setting. `menu.rs` still decides what the rows are and do; `native.rs` only shows them, in copies of the game's "Language" row, so the look, animation and sounds are the game's.
- How the plugin gets into the game: `svc #0xF000+n` in `patches/goodjob.words` calls `GameHooks::guest` on the game's own thread with all registers, and `games::call` calls the game's functions back. Three places: the window manager's update (every frame), Settings shown, Settings hidden. Unity may only be used there.
- Two traps: a window collects the rows it fades in once, so copies stay invisible until that list is made again (`FADE_LIST`); rows find their neighbours once, so the flag is cleared and the search repeated each time the screen opens (a level hides the Language row).
- The game's font has no "×"; the rows write "x". The texts are English in every language, like F1.
- `GOODJOB_NO_GAME_OPTIONS=1` leaves the game's screen alone.
- Checked with scripted input: all pages, scrolling, reassigning a button, closing and reopening, 21:9, French and Italian, the pause menu in 9-1 with the frame rate (60 to 90) and resolution (1x to 2x) changed there and saved, play going on afterwards. Not checked: a real pad, the sounds by ear, Linux gameplay.
- Linux: 224 runtime tests pass, the game builds and starts (software Vulkan).

### Experiment: the hottest functions through Clang (2026-12-14)
- Question: would "translating the project to native C++" make it faster? The game code is native already; what a C++ build would add is Clang's optimiser. So the 4719 functions of `profiles/goodjob.hot` (of 243 665) go through Clang, the rest stays with Cranelift. `crates/recomp/src/clif/llvm.rs` writes the same Cranelift IR out as LLVM IR, so only the optimiser differs.
- Off by default. `KIRIKAE_LLVM=<zig.exe>` turns it on, `KIRIKAE_LLVM_HOT=<n>` limits the number of functions, `KIRIKAE_LLVM_FLAGS` adds Clang flags. Best so far: `-O3 -mllvm -inline-threshold=1500`. Uses `-mcpu=native`: such a build is for the PC that made it.
- Speed, standing at the level start, no frame limit, copies taking turns, pictures checked (same scene):

| Level | Cranelift | Clang | Difference |
|---|---|---|---|
| 9-1, `-O2` (14 rounds) | 102.8 fps | 106.4 fps | +5.7 % (mean +5.2 ± 2.2) |
| 9-1, more inlining (18 rounds) | 106.6 fps | 113.3 fps | +7.3 % (mean +7.9 ± 1.5) |
| 7-C, more inlining (10 rounds) | 151.4 fps | 168.6 fps | +12.0 % (mean +13.5 ± 2.6) |

- Cost: code generation 59 s -> 148 s, and Clang is needed to build. The CPU ran at 93-97 C in these runs.
- Correctness: the random-instruction tests run on Clang's code too (`KIRIKAE_LLVM` set, Windows). `clif_ops`, `fast_regs` and `flag_conds` pass. `vector_regs` FAILS: 1 of 9000 single instructions and 45 runs of 10-instruction sequences keep a subnormal (below 1.2e-38) that flush-to-zero should make 0. Must be fixed before this could become the default. Only level starts of 9-1 and 7-C were looked at, no play-through.
- Memory order: LLVM may reorder plain accesses, Cranelift does not. LDAR/STLR and exclusives become acquire/release accesses, the weaker DMBs compiler fences. No test covers this yet.
- `KIRIKAE_NO_FRAME_LIMIT=<path>` now lifts the limit when that file appears, so menus stay cool. A measurement only counts with a picture: twice a copy was still in a menu (a cooling pause ate its input), giving false results such as "+52 %".

### Clang for the hottest functions is the default (2026-12-14)
- Subnormal mismatch fixed: LLVM drops `x * 1.0` and float -> double -> float, which flush subnormals at run time, and computes roots of subnormal constants when compiling; the `denormal-fp-math` attribute did not stop it. +, -, x, /, fma, sqrt and the float/double conversions are now LLVM's constrained operations. `clif_ops`, `fast_regs`, `flag_conds` and `vector_regs` pass on Clang's code, with the final flags. (A product of two constants of which one is subnormal is still folded; no test or game code is known to need it.)
- New test `llvm_order`: LDAR/LDAXR/STLR and the DMB/DSB forms keep their order in the LLVM IR; LDXR and plain accesses stay plain.
- Scripted play, 60 s measured per run, two runs each, alternating, 60 fps limit, 1x:

| Level | Headroom Cranelift | Headroom Clang | Difference | Late frames (>= 18 ms) of ~7180, Cranelift / Clang |
|---|---|---|---|---|
| 9-1 | 111, 124 fps | 127, 130 fps | +8.9 % | 14 / 24 |
| 7-C | 149, 153 fps | 160, 170 fps | +9.4 % | 9 / 9 |
| 4-2 | 128, 120 fps | 137, 136 fps | +10.0 % | 6 / 5 |

- "Headroom" is the fps without the limit that the stats line estimates. Late frames leave out the test's own screenshot every 600 frames (50-76 ms each); earlier "worst frame" figures from this script include those. Late frames did not get fewer: their cause is not average code speed. The 9-1 difference (14 / 24) comes from the first pair of runs (12 / 19); the second had 2 / 5.
- `tools/build.py` uses Zig 0.17 when it finds it (PATH or `../_Tools/zig-*`), Windows only; `--no-clang` or no Zig gives the Cranelift build. Code generation 61 s -> 148 s. Not tested: the Clang path on Linux, whole levels played to the end, a person playing.

### Exit Game in the menus (2026-12-14)
- Settings (main menu and pause menu) has a row "Exit Game" below "Recomp Options"; the F1 menu has one above "Close". Both open a page "Exit Game?" with "Keep playing" selected, so pressing twice by accident does not end a level.
- Choosing "Exit Game" does the same as the window's close button: `display::close` in the runtime asks the window's thread to end the program; without a window (headless) it ends the process directly.
- Checked with scripted input: "Keep playing" returns to the row, Recomp Options still opens, exit from the main menu, from the pause menu in 9-1 and from F1 in a window; each time the program ended by itself with exit code 0 and no panic. The final Clang build was checked from the main menu only. Not checked: a real pad, full screen, Linux, and exiting while the game is writing a save.

### Button pictures for the controller in use (2026-12-15)
- The game only has neutral diamond pictures. `plugin/src/pictures.rs` lays its own over them (`Image.overrideSprite`)
  for Xbox, PlayStation, Nintendo and keyboard; `badge.rs` draws them. Hooks 4/5 in `goodjob.words` (Image
  OnEnable/OnDisable) report visible images; once per frame new ones get a picture, and all of them when the
  controller in use or the button mapping changes. Menus: by the picture's turn (180° back, 270° confirm).
- The runtime (`input.rs`) now tells which kind of controller player 1 used last (SDL button labels and names,
  XInput = Xbox, keyboard). Test scripts count as `KIRIKAE_SCRIPT_PAD` (default xbox).
- Textures that are not square with power-of-two sides showed nothing: pictures are padded into such a square.
- Checked in headless runs with each kind: title, main menu, Settings, Exit Game, floor select, elevator and
  pick-up prompts, pause menu, intro "Hold to skip", changing the setting in the game, `original`. Not seen in a
  run yet: the hold-to-use ring and the shoulder-button prompt; real PlayStation/Nintendo pads.

### Clean-copy build check (2026-12-22)
- A fresh clone built the way `setup.ps1` does (game already unpacked, PC's own tools, no Zig): 2¼ min, plays
  9th floor at 60 fps. It showed that `profiles/goodjob.profile` had never been committed (`*.profile` in
  .gitignore), so player builds ran part of the game in the interpreter (145 M interpreted calls in 2 min).
  Now shipped (470 addresses): 0 interpreted, same as the dev build.
- `patches/kirikae/goodjob.patch` applies to a clean checkout of the pinned commit; a full build from it (own
  cargo target, 6 min) plays with 0 interpreted calls.
- `setup.ps1` fetches hactool only when it has an NSP to unpack.
- Not repeated: unpacking an NSP (the keys are no longer on this PC) and the downloads of the portable tools.
- Linux (WSL, software Vulkan): fresh clone, clean pinned Kirikae, `tools/setup.sh` without an NSP: builds; headless
  run reaches the Reception hub with PlayStation pictures. `tools/setup.sh` was stored without its executable bit,
  so the README's `tools/setup.sh ...` failed with "Permission denied": fixed (also `tools/linux/smoke.sh`).
  Runtime tests 225/225 on Linux.

### Levels finished (reported 2026-12-30)
- The owner played a few levels all the way to the results screen. Which levels and which build were not noted;
  rewards and progress after a restart were not reported either way.
