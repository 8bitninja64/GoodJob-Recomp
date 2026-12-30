# Third-party parts of a release

The port itself is MIT licensed (`LICENSE` beside the program). On Linux programs have no `.exe`.

| Part | What it is | Licence |
|---|---|---|
| `GoodJob.exe` | Built with Kirikae (https://github.com/Cor3Duo/kirikae), commit in `tools/kirikae.commit`, with the changes in `patches/kirikae` of this project | MIT or Apache-2.0, `kirikae-MIT.txt`, `kirikae-APACHE.txt` |
| | Rust packages, Rust's standard library | `rust-packages.txt`; the standard library is MIT or Apache-2.0 (https://github.com/rust-lang/rust) |
| | Letters of the F1 menu: DejaVu Sans Bold, as pictures | `dejavu.txt` |
| | The mug on F1's "Buy me a coffee" button: Ko-fi's "Rainbow mug" (https://ko-fi.com) | Belongs to Ko-fi; Ko-fi's terms for its brand material apply. Projects that reuse this code should remove it (`plugin/src/mug.rgba`) |
| `SDL3.dll`, `libSDL3.so.0` | SDL 3 (https://libsdl.org), unmodified: 3.4.22 for Windows, for Linux the build of Valve's Steam Runtime 3 | Zlib, `sdl3.txt` |
| `gamecontrollerdb.txt` | SDL_GameControllerDB (https://github.com/mdqinc/SDL_GameControllerDB) | Zlib, as `sdl3.txt` |
| `setup/zig` | Three unmodified files of the Zig 0.17.1 release (https://ziglang.org): the program, its licence and `std.zig`. It compiles and joins the game's code in the first setup, and contains LLVM, Clang and LLD | MIT, `zig.txt`; LLVM: Apache-2.0 with LLVM exceptions (https://llvm.org/LICENSE.txt) |
| `launcher.exe` | Recomp Hub 0.4.0, unmodified (https://github.com/8bitninja64/recomp-hub) | GPL-3.0-or-later, `LICENSE-launcher.txt`, `THIRD_PARTY_NOTICES.txt` |
| The start of `GoodJob-linux-x64.AppImage` | AppImage type 2 runtime 20251108, unmodified (https://github.com/AppImage/type2-runtime) | MIT; it holds squashfuse, libfuse, zstd, zlib, mimalloc and musl under their own licences, see that repository |

Good Job! is a game by Nintendo and Paladin Studios. Nothing of it is in a release.
