# Next steps

1. **Finish a level end to end** (101 "Set up the projector" or any) and confirm the results screen, rewards and save. Blind agent navigation was too slow (session 2026-12-11); a human play-through is fastest.
2. **Physical controller test**: two XInput pads for co-op (players 2-4 are only scripted so far) and rumble feel (curve `(a+√a)/2`, `KIRIKAE_RUMBLE_GAIN`).
3. **Portable-MSVC path of `tools/setup.ps1`** on a PC without Visual Studio (needs accepting Microsoft's Build Tools licence).
4. **Real Linux GPU** (desktop or Steam Deck): performance, gamepads via gilrs; Linux rumble via gilrs force feedback is untested on hardware.
5. **Headroom on slower CPUs**: floor 9 holds 60 on the i7-10750H laptop (about 78 without the limit), but a slower or throttled CPU will drop below. Passing guest registers in host registers was tried for under 2 % (branch `experiment/carried-registers`). Address checks are gone (direct memory, +7.6 %). Left to try: inlining small non-leaf functions, an optimising compiler (clang) for the hottest functions only. The frame queue is untested on Linux.
6. **Hot list coverage**: `profiles/goodjob.hot` comes from floor 9 only; add samples from other levels and hubs (`tools/hot_list.py` merges any number of dumps).
7. **Levels that miss 60**: 7-C (12.5 % late frames) and 4-2 (8 %), then 4-C and 5-1/5-2 (about 2.5 %); cause unknown, profile the main thread there first (table in PROGRESS.md). All 32 levels were swept for loading and rendering.
8. Before any public release: decide GitHub repo name/visibility (ask the user), consider upstreaming the generic Kirikae fixes (AllowAppend, copy-engine readback, multi-player HID, rumble) to Cor3Duo/kirikae (ask first).
