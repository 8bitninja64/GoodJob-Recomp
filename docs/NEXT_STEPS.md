# Next steps

1. **Finish a level end to end** (101 "Set up the projector" or any) and confirm the results screen, rewards and save. Blind agent navigation was too slow (session 2026-12-11); a human play-through is fastest.
2. **Physical controller test**: two XInput pads for co-op (players 2-4 are only scripted so far) and rumble feel (curve `(a+√a)/2`, `KIRIKAE_RUMBLE_GAIN`).
3. **Portable-MSVC path of `tools/setup.ps1`** on a PC without Visual Studio (needs accepting Microsoft's Build Tools licence).
4. **Real Linux GPU** (desktop or Steam Deck): performance, gamepads via gilrs; Linux rumble via gilrs force feedback is untested on hardware.
5. **Performance**: main thread is codegen-bound (~15 ms native/frame in levels; hub ~90 fps uncapped). Copy-engine image reads wait for the GPU each time; batch them if a level hitches.
6. **Busy-level speed**: the floor 9 level runs ~16 fps (main thread ~57 ms native/frame, many SIMD helper calls; FMOD mixer ~42 % of a core). Profile with a linker-map relink + host RIP sampler (method in PROGRESS) and inline the hottest SIMD helpers. Then check the remaining levels at 2× (one per floor done).
7. Sweep the remaining levels (35 total) for rendering/logic gaps like the goo counter; `private/fixtures/all_unlocked` opens every floor.
8. Before any public release: decide GitHub repo name/visibility (ask the user), consider upstreaming the generic Kirikae fixes (AllowAppend, copy-engine readback, multi-player HID, rumble) to Cor3Duo/kirikae (ask first).
