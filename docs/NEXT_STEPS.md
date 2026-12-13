# Next steps

1. **Finish a level end to end** (101 "Set up the projector" or any) and confirm the results screen, rewards and save. Blind agent navigation was too slow (session 2026-12-11); a human play-through is fastest.
2. **Physical controller test**: two XInput pads for co-op (players 2-4 are only scripted so far) and rumble feel (curve `(a+√a)/2`, `KIRIKAE_RUMBLE_GAIN`).
3. **Portable-MSVC path of `tools/setup.ps1`** on a PC without Visual Studio (needs accepting Microsoft's Build Tools licence).
4. **Real Linux GPU** (desktop or Steam Deck): performance, gamepads via gilrs; Linux rumble via gilrs force feedback is untested on hardware.
5. **Headroom on slower CPUs**: 9-1 is the heaviest level (64-71 fps without the limit, standing still, on the warm i7-10750H laptop), so a slower or throttled CPU drops below 60. The profile is flat now (no function above 2 %, lock waits below 1 %). Passing guest registers in host registers was tried for under 2 % (branch `experiment/carried-registers`). Left to try: inlining small non-leaf functions, an optimising compiler (clang) for the hottest functions only. The frame queue is untested on a real Linux GPU.
6. **Hot list coverage**: `profiles/goodjob.hot` has samples from 9-1, 4-2 and 7-C; other levels and hubs can be added (`tools/hot_list.py --add`).
7. **Levels that miss 60 now and then**: 9-1 (5-15 % late frames with other programs running) and 7-C (1.5-11 %), then 3-3, 4-2, 4-3 and 7-3 (0.2-4 %). All run above 60 without the limit on average, so it is single slow frames. Table in PROGRESS.md.
8. Before any public release: decide GitHub repo name/visibility (ask the user), consider upstreaming the generic Kirikae fixes (AllowAppend, copy-engine readback, multi-player HID, rumble) to Cor3Duo/kirikae (ask first).
