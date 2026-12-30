# Project checklist

_Generated from docs/CHECKLIST.json by checklist.py render. Do not edit by hand._

Game: Good Job! | Targets: windows, linux, steamos | Skill 4.2.0 | Current phase: 1

## Phase 1: Discovery and foundation (gates G0, G1, G2) - 0/17 closed

Exit: Method documented, tools build, game files identified, next tasks known.

- [ ] **P1-IDENTITY** Exact game, region, build ID and SHA-256 of every original input; inputs kept out of Git
- [ ] **P1-GIT** Git, .gitignore, CLAUDE.md and the privacy audit of staged files
- [ ] **P1-CI** GitHub Actions CI manual-only (workflow_dispatch); no automatic builds on commits or pull requests
- [ ] **P1-LEGAL** What the player must supply, what is never distributed, licences of every tool used
- [ ] **P1-HARDWARE** CPU, coprocessors, executable format, ABI and memory map
- [ ] **P1-ENGINE** Engine, middleware, graphics, audio, input and filesystem APIs, asset formats
- [ ] **P1-SYMBOLS** Symbols, map files, debug or development builds
- [ ] **P1-PRIOR-WORK** Existing ports, recompilers, decompilations and reusable related-game code; shared knowledge base checked
- [ ] **P1-REFERENCE** Original reference run with repeatable captures of boot, menu and gameplay
- [ ] **P1-FRAMEWORK** Framework evaluation of 2-3 candidates with real probes on this binary
- [ ] **P1-METHOD** Method chosen and justified (static recomp, source reconstruction, compatibility port, hybrid)
- [ ] **P1-BUILD** Toolchain builds from documented commands
- [ ] **P1-TARGETS** Target systems, test hardware available, Linux plan
- [ ] **P1-INVENTORY** Test matrix of every level, mode and system to verify
- [ ] **P1-DIAG** First tests and diagnostics; unknown instructions and missing APIs fail loudly
- [ ] **P1-CHECKLIST** Project checklist adapted: facts filled, tasks added, inapplicable tasks marked na
- [ ] **HUB-CONTRACT** Recomp Hub contract: game id, program names, data, saves, logs and mods folders, settings file, required player files with hashes

## Phase 2: Native boot and runtime (gates G3, G4) - 0/14 closed

Exit: Title screen and real gameplay, natively. A successful build is not enough.

- [ ] **P2-DATA** Extract and validate the player's data; a wrong file is reported clearly
- [ ] **P2-DISCOVERY** Entry points, functions, control flow, indirect branches and jump tables
- [ ] **P2-CODEGEN** Generated or rebuilt native code compiles; unknown instructions fail loudly
- [ ] **P2-RUNTIME** Memory, OS services, threads, synchronization, files and timing
- [ ] **P2-DEVICES** Graphics, audio and input start
- [ ] **P2-ASSETS** Original assets load from the player's data
- [ ] **P2-TITLE** Title screen reached natively
- [ ] **P2-GAMEPLAY** Real gameplay entered
- [ ] **P2-LOGS** Crash reports and runtime logs
- [ ] **P2-NATIVE** No emulator secretly doing the work
- [ ] **P2-REPRO-BUILD** Reproducible clean build on every target
- [ ] **HUB-CLI** Game starts from arguments alone; --version prints and exits; works from any folder and paths with spaces
- [ ] **HUB-PREPARE** Player-PC preparation step: progress lines, wrong-input lines, result file written last, exit 0 only on success, cancel and rerun safe
- [ ] **HUB-MANIFEST** First recomp-hub.toml: game, launch, paths, inputs, prepare

## Phase 3: Original game parity (gates G5, G6, G7) - 0/15 closed

Exit: The whole game is playable within the declared scope with no known progression blocker.

- [ ] **P3-MENUS** All original menus work
- [ ] **P3-CONTROLS** Controls, movement, character handling and original camera
- [ ] **P3-WORLD** Collision and physics
- [ ] **P3-AI** AI behaviour
- [ ] **P3-ANIM** Animation, combat and gameplay interactions
- [ ] **P3-SCRIPT** Game scripting and events
- [ ] **P3-RENDER** Rendering, materials, lighting, effects, textures and models
- [ ] **P3-AUDIO** Sound effects, music and audio sync
- [ ] **P3-CUTSCENES** Cutscenes and loading transitions
- [ ] **P3-SAVE** Save creation, loading and persistent progression
- [ ] **P3-MULTI** Original multiplayer, if the game had it and it is in scope
- [ ] **P3-LEVELS** Every level, mission or stage in the test matrix
- [ ] **P3-STABILITY** No known crash, softlock or critical rendering error
- [ ] **P3-FULLRUN** Full-game progression from new game to the end (owner check)
- [ ] **P3-DIFFS** Known differences from the original documented with consequences

## Phase 4: Modern PC features (gates G5) - 0/18 closed

Exit: Each chosen feature proven alone; the original baseline still passes with every feature off and on.

- [ ] **P4-EVALUATE** Evaluate modern features; owner chooses; the rest become declined or na (owner check)
- [ ] **P4-ORIGINAL-MODE** Original mode: --original argument and menu switch turn off mods, cheats, gameplay changes and experiments
- [ ] **P4-DISPLAY** Desktop resolutions up to 4K; windowed, borderless and fullscreen
- [ ] **P4-PACING** V-Sync, frame limit, stable pacing, simulation separate from rendering
- [ ] **P4-PADS** Xbox, PlayStation and Nintendo-style pads, Steam Input, hotplug (owner check)
- [ ] **P4-REMAP** Button remapping and dead zones
- [ ] **P4-SHADER-CACHE** Shader and pipeline cache
- [ ] **P4-ULTRAWIDE** Ultrawide with correct field of view, menus and HUD
- [ ] **P4-HIGH-FPS** High or uncapped frame rate, refresh-rate choice
- [ ] **P4-RES-AA** Internal resolution, antialiasing, texture filtering
- [ ] **P4-HD-TEXTURES** HD texture replacement
- [ ] **P4-LIGHTING** Ambient occlusion, shadows, lighting, HDR
- [ ] **P4-UPSCALERS** FSR, DLSS, XeSS, frame generation where the renderer supports it
- [ ] **P4-DRAW-DISTANCE** Draw distance and render culling (separate from AI activation)
- [ ] **P4-INPUT-EXTRA** Keyboard and mouse, modern camera, sensitivity, triggers, vibration, gyro
- [ ] **P4-QOL** Loading, accessibility, UI scale, subtitles, save management, presets
- [ ] **HUB-SHADERS** Shader step that fills the cache and exits, plus [shaders]
- [ ] **HUB-PRESETS** Graphics presets that only set implemented keys

## Phase 5: In-game Recomp Settings - 1/8 closed

Exit: Every implemented feature can be changed in a menu that looks like the game's.

- [ ] **P5-MENU-STUDY** Original Options menu studied: construction, focus, widgets, fonts, sounds, controller behaviour
- [ ] **P5-ENTRY** Recomp Settings entry in the game's own style, keyboard and controller, main and pause menus
- [ ] **P5-SETTINGS** Only implemented settings shown; saved, applied safely, restart-needed marked, defaults restorable
- [ ] **P5-ORIGINAL-OPTIONS** Original Options unchanged
- [ ] **P5-SHARED-FILE** One settings file, same keys and values for menu, command line and Recomp Hub
- [ ] **HUB-OPTIONS** Recomp Hub option pages (Display, Graphics, Sound, Controls, Game as they apply)
- [-] **HUB-CHEATS** Cheats readable from the settings file; off by default and in original mode (na; the game port has no cheats)
- [ ] **HUB-RETURN** Open Launcher entry in the game's menu (RECOMP_HUB_RETURN, else --show-hub, else hidden)

## Phase 6: Mods - 1/7 closed

Exit: Mods install, switch and uninstall with the original data untouched; unsupported types documented.

- [ ] **P6-LOADING** Asset loading architecture understood
- [ ] **P6-OVERRIDES** File overrides from documented folders and ZIP mods, original files untouched
- [ ] **P6-MANAGE** Per-mod switch, load order, conflicts, dependencies if needed, clear errors
- [ ] **P6-TYPES** Texture, model, animation and sound replacement where feasible; gameplay hooks investigated
- [ ] **P6-SEVERAL** Several mods at once; saves and progression safe
- [ ] **P6-DOCS** Mod authoring guide and tools where justified
- [-] **HUB-MODS** [mods] describes the game's own mod folders, switches and order (na; the port has no mods)

## Phase 7: Recomp Hub - 1/7 closed

Exit: A player can install, prepare, configure and play through Recomp Hub on Windows and native Linux.

- [ ] **HUB-LOOK** Art step makes logo, background and menu font from the player's files; theme like the game's menu
- [ ] **HUB-INSTALL** [install]: the player chooses the install folder
- [-] **HUB-ONLINE** [online] for the game's multiplayer (na; the game has no online play)
- [ ] **HUB-SAFE** [safe_mode] uses original mode; [diagnostics] with log and crash folders and redact
- [!] **HUB-UPDATES** [updates] with exact release file names, preserve, version_args; one updater only (blocked; Needs a public release of this game to update from)
- [ ] **HUB-FIRST-RUN** Complete first setup on a clean folder as a player would
- [ ] **HUB-PAD** Launcher and game with a real controller; Steam Deck Game Mode if available (owner check)

## Phase 8: Game-specific extras - 0/1 closed

Exit: Optional; never blocks a release. Each chosen extra works and can be switched off.

- [ ] **P8-IDEAS** Game-specific extras listed with feasibility; owner picks which become tasks (owner check)

## Phase 9: Platforms and release (gates G8, G9) - 0/12 closed

Exit: Ordinary players can install and play on every advertised system; untested systems labelled experimental.

- [ ] **P9-WINDOWS** Windows release build and gameplay
- [ ] **P9-LINUX** Native Linux release build and gameplay (not Proton)
- [ ] **P9-STEAMOS** SteamOS and Steam Deck (owner check)
- [ ] **P9-PADS-HW** Real controllers on every target (owner check)
- [ ] **P9-OTHER** Android or macOS, only if in scope
- [ ] **P9-RELEASE-VERIFY** Everything above re-verified on the release build
- [ ] **P9-INSTALL-TESTS** Clean install, upgrade, rollback, low disk, missing or damaged files, offline, mod conflicts, crash reports, safe mode
- [ ] **P9-NO-ASSETS** No copyrighted game data, art, audio or fonts in the package
- [ ] **P9-DOCS** Install guide, known limitations, checksums, maintenance plan
- [ ] **P9-RELEASE-AUTO** Release automation, only if the owner asks: manual-only workflow documented in docs/RELEASE_AUTOMATION.md
- [ ] **P9-ENHANCED** Shipped enhancements toggle independently with an original-equivalent fallback
- [!] **HUB-PACKAGE** Launcher, manifest, licence and notices in the release package (blocked; The owner must confirm the MIT licence of this repository and the release; the launcher (Recomp Hub 0.4.0, GPL-3.0) is public with its source; owner check)

