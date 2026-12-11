# Lessons learned

Record evidence, failures and transferable discoveries.

## Horizon OpenMode_AllowAppend is not POSIX append (verified 2026-12-11)
A runtime that maps AllowAppend to "seek to end before every write" corrupts any save that is resized and rewritten at offset 0 (Unity's PlayerPrefs/save code does this). Symptom: saves grow by a full copy each time and progress is lost on reload. Fix: always write at the given offset.

## GPU readbacks through the copy engine need the host image
Unity `AsyncGPUReadback` on Switch becomes a DMA copy from a block-linear render target. If the emulated GPU keeps render targets only as host (Vulkan) images, any DMA read of that surface must come from the host image, not guest memory. Symptom: game logic that counts pixels (progress %, paint coverage) stays at zero while the screen looks right. Find it with a DMA trace that lists the images at the source address.
