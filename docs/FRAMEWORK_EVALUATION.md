# Framework evaluation — Good Job! (Nintendo Switch, 0100B0500FE4E000, v0)

- Project and exact executable: Switch ExeFS of the program NCA — `rtld`, `main` (Unity 2018.4.14f1 + IL2CPP game code), `sdk` (nnSdk 9.4.0), `subsdk0`; `main.npdm`.
- SHA-256 (see `docs/PROJECT_ASSESSMENT.md` for all modules):
  - NSP `a03fd30c0df4c770867a6eb0fac07d23b0124389ed2ae2fcca4f031d95fe7401`
  - `main` (compressed NSO) `6b3db8168d83a4426933d681e0611162fd27fa3b1993ec5f35170ce060e3efb2`
- Target architecture: AArch64 (Cortex-A57), NVIDIA Maxwell GM20B through NVN, Horizon OS services, FMOD Studio audio (banks in RomFS).
- Review date: 2026-12-11.
- Legal source/provenance: the user's own NSP; decrypted locally with keys already on the user's PC. Nothing derived from the game is committed.

| Candidate / pinned version | Role | Repo verified? | Built? | Actual binary parsed? | Translation test? | Native run? | Windows | Linux | Test evidence | Key gaps |
|---|---|---|---|---|---|---|---|---|---|---|
| **Kirikae** (Cor3Duo/kirikae @ 304a109, 2026-11-07), MIT/Apache-2.0, Rust | AArch64→Cranelift static recompiler + full runtime (Horizon kernel/services, Maxwell command processor on Vulkan, audio, video) with interpreter fallback | Yes (README, LEGAL, releases v0.1.0–0.1.2) | Yes, rustc 1.100.1 + VS 2022 Build Tools, 2m49s | Yes: `kirikae info` 13.68 M instructions, 97.4 % lifted | Yes: 243 157 functions, 13.0 M instructions reachable, 125 s | **Yes: boots, title, main menu, loading, intro cutscene** (30 fps, game's own cap) | Yes | Not yet tested (upstream claims X11/Wayland) | `private/runs/in1` (sheet.png), first run 2026-12-11 | interpreter still runs ~22 % of calls (profile rebuild fixes); some stubs (pctl, am ISelfController, hid 109/201) |
| SwitchRECOMP (SwitchRECOMP-Dev @ 2026-11-08), AGPL-3.0 + attribution/startup-screen terms, Python→C | recompiler + C runtime (Horizon, Maxwell, GL/Vulkan) | Yes (README) | Not tested | Not tested | Not tested | Not tested | — | — | — | licence adds a mandatory startup screen; not needed since Kirikae works |
| Game-specific NVN-level runtimes (OdysseyRecomp, xc2-ns2-recomp/fefw-recomp) | NVN API reimplemented on Vulkan | Yes (README) | Not tested | — | — | — | — | — | — | per-game NVN usage; Unity's NVN backend would need its own work; reference only |

## Test environment

Windows 11 Home 10.0.26300, i7-10750H, RTX 3070 Laptop (driver 621.47), Rust 1.100.1 (in `_Tools/rust`), VS 2022 Build Tools. Commands: `tools/run.py`, logs under `private/runs/<label>/run.log`.

## Decision

- Selected candidate: **Kirikae**, pinned at 304a109.
- Reason: the generic Maxwell-level runtime needs no Unity-specific graphics work, and the very first build reached the title, menu and in-engine cutscene with correct rendering. Permissive licence; Windows + Linux runtime in one codebase; per-game code goes in a plugin crate (`--plugin`), so the framework stays unmodified or carries a small patch.
- Known unresolved risks: Kirikae is an early preview (one maintainer, started 2026-10); stubs may hide game bugs; performance of the command processor on heavy scenes; audio (FMOD over audren) not yet listened to.
- Alternative/fallback: SwitchRECOMP (AGPL) for a second opinion on a runtime bug.
- Next practical test: reach gameplay with scripted input; profile-guided rebuild; check audio; Linux build in WSL.
- Linux/SteamOS plan: build the same plugin + Kirikae on WSL2 Ubuntu (Rust, ALSA, udev headers), headless smoke run, then a real SteamOS test at a milestone.

**Do not count found repositories, generated source or a successful compiler invocation as working gameplay.**
