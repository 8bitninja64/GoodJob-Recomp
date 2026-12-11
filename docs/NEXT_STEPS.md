# Next steps

1. **Finish a level end to end** (101 "Set up the projector" or any) and confirm the results screen, rewards and save. Blind agent navigation was too slow (session 2026-12-11); a human play-through is fastest.
2. **Physical controller test**: two XInput pads for co-op (players 2-4 are only scripted so far) and rumble feel (curve `(a+√a)/2`, `KIRIKAE_RUMBLE_GAIN`).
3. **Portable-MSVC path of `tools/setup.ps1`** on a PC without Visual Studio (needs accepting Microsoft's Build Tools licence).
4. **Real Linux GPU** (desktop or Steam Deck): performance, gamepads via gilrs; Linux rumble via gilrs force feedback is untested on hardware.
5. **Floor 9 at a locked 60**: "Gather the Executives" runs 58-60 fps in 60 fps mode on the i7-10750H laptop (60-62 without the limit); every other level checked holds 60. Its Unity main thread is bound by recompiled code (~15 ms/frame) with large frame-to-frame variation. Next levers: pass guest arguments/results in host registers between recompiled functions (calls still go through the CPU state), cheaper guest address checks on pointer chains, and inlining small non-leaf functions (needs return addresses remapped). Method and history in PROGRESS ("60 fps in every level").
6. **Hot list coverage**: `profiles/goodjob.hot` comes from floor 9 only; add samples from other levels and hubs (`tools/hot_list.py` merges any number of dumps).
7. Sweep the remaining levels (35 total) for rendering/logic gaps like the goo counter; `private/fixtures/all_unlocked` opens every floor.
8. Before any public release: decide GitHub repo name/visibility (ask the user), consider upstreaming the generic Kirikae fixes (AllowAppend, copy-engine readback, multi-player HID, rumble) to Cor3Duo/kirikae (ask first).
