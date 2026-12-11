# Next steps

1. **Finish a level end to end** (101 "Set up the projector" or any) and confirm the results screen, rewards and save. Blind agent navigation was too slow (session 2026-12-11); a human play-through is fastest.
2. **Physical controller test**: two XInput pads for co-op (players 2-4 are only scripted so far) and rumble feel (curve `(a+√a)/2`, `KIRIKAE_RUMBLE_GAIN`).
3. **Portable-MSVC path of `tools/setup.ps1`** on a PC without Visual Studio (needs accepting Microsoft's Build Tools licence).
4. **Real Linux GPU** (desktop or Steam Deck): performance, gamepads via gilrs; Linux rumble via gilrs force feedback is untested on hardware.
5. **Performance**: main thread is codegen-bound (~15 ms native/frame in levels; hub ~90 fps uncapped). Copy-engine image reads wait for the GPU each time; batch them if a level hitches.
6. **Fix the load hang in level 703 and the floor 9 level** (thread spinning in `main+0x2a1b…` from `main+0x2a1e1fc`, 1× and 2×): name the IL2CPP method (Il2CppDumper on `main` + `global-metadata.dat`), then compare its loop condition with the SIMD/FP helpers it calls. Resolution scale is checked in one level per floor (PROGRESS); the other levels are unchecked at 2×.
7. Sweep the remaining levels (35 total) for rendering/logic gaps like the goo counter; `private/fixtures/all_unlocked` opens every floor.
8. Before any public release: decide GitHub repo name/visibility (ask the user), consider upstreaming the generic Kirikae fixes (AllowAppend, copy-engine readback, multi-player HID, rumble) to Cor3Duo/kirikae (ask first).
