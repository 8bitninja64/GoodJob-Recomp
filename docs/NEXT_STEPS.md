# Next steps

0. **Done 2026-12-22:** clean-copy builds on Windows and Linux (WSL) checked; fixed the missing shipped profile
   and the non-executable `tools/setup.sh`. Still untested there: unpacking an NSP (keys not on this PC) and the
   portable-tool downloads.
1. **Finish a level end to end** (101 "Set up the projector" or any) and confirm the results screen, rewards and save. Blind agent navigation was too slow (session 2026-12-11); a human play-through is fastest. Tried 2026-12-22 to trigger the game's own "all objectives completed" handler from a test build: the rebuilt name table maps `ObjectiveService` methods onto invoker stubs there, so the real addresses are not known yet.
2. **Physical controller test**: two XInput pads for co-op (players 2-4 are only scripted so far) and rumble feel (curve `(a+√a)/2`, `KIRIKAE_RUMBLE_GAIN`).
3. **Portable-MSVC path of `tools/setup.ps1`** on a PC without Visual Studio (needs accepting Microsoft's Build Tools licence).
4. **Real Linux GPU** (desktop or Steam Deck): performance, gamepads via gilrs; Linux rumble via gilrs force feedback is untested on hardware.
5. **Headroom on slower CPUs**: 9-1 is the heaviest level (64-71 fps without the limit, standing still, on the warm i7-10750H laptop), so a slower or throttled CPU drops below 60. The profile is flat now (no function above 2 %, lock waits below 1 %). Passing guest registers in host registers was tried for under 2 % (branch `experiment/carried-registers`). Left to try: inlining small non-leaf functions, an optimising compiler (clang) for the hottest functions only. The frame queue is untested on a real Linux GPU.
6. **Hot list coverage**: `profiles/goodjob.hot` has samples from 9-1, 4-2 and 7-C; other levels and hubs can be added (`tools/hot_list.py --add`).
7. **Levels that miss 60 now and then**: 9-1 (2.5-12 % late frames in roaming runs at a 100-130 % CPU clock, below 0.5 % at 170 %) is the only one that clearly does; 7-C is at 0.5-1.5 %. The time is flat main-thread game code. Next idea: leave out stores of registers nobody reads (1-2 %). Tables in PROGRESS.md.
8. Before any public release: decide GitHub repo name/visibility (ask the user), consider upstreaming the generic Kirikae fixes (AllowAppend, copy-engine readback, multi-player HID, rumble) to Cor3Duo/kirikae (ask first).
9. **Look at full screen** (F11) on a real screen, remap a button with a real controller, and play at 120 fps with throwing and vehicles.
