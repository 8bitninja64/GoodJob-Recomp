#!/usr/bin/env bash
# Makes Good Job! for Linux / Steam Deck from your own copy of the Switch game.
#
#   tools/setup.sh --nsp <your Good Job! NSP> --keys <your prod.keys> [--out GoodJob] [--keep-tools] [--keep-build]
#
# Needs git, python3, make and a C compiler (gcc or clang) from your distribution. Rust (pinned) and
# hactool 1.4.0 are fetched into private/toolchain when missing and removed again afterwards unless
# --keep-tools. The result, <out>/game, contains the game: keep it to yourself.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NSP="" KEYS="" OUT="$ROOT/GoodJob" KEEP_TOOLS=0 KEEP_BUILD=0
while [ $# -gt 0 ]; do
    case "$1" in
        --nsp) NSP="$(realpath "$2")"; shift 2 ;;
        --keys) KEYS="$(realpath "$2")"; shift 2 ;;
        --out) OUT="$(realpath -m "$2")"; shift 2 ;;
        --keep-tools) KEEP_TOOLS=1; shift ;;
        --keep-build) KEEP_BUILD=1; shift ;;
        *) echo "unknown option $1"; exit 2 ;;
    esac
done
GAME="$ROOT/private/game"
TOOLS="$ROOT/private/toolchain"
step() { printf '\n=== %s\n' "$1"; }
for t in git python3 make; do command -v "$t" >/dev/null || { echo "$t is required (install it with your package manager)"; exit 1; }; done
command -v cc >/dev/null || { echo "a C compiler is required (gcc or clang)"; exit 1; }
if [ ! -f "$GAME/exefs/main" ]; then
    [ -f "$NSP" ] || { echo "give your Good Job! NSP with --nsp <file>"; exit 1; }
    [ -f "$KEYS" ] || { echo "give the prod.keys from your own Switch with --keys <file>"; exit 1; }
fi
cleanup() { [ "$KEEP_TOOLS" = 1 ] || rm -rf "$TOOLS"; }
trap cleanup EXIT
mkdir -p "$TOOLS"

step "Build tools"
if ! command -v cargo >/dev/null; then
    export RUSTUP_HOME="$TOOLS/rust/rustup" CARGO_HOME="$TOOLS/rust/cargo"
    if [ ! -x "$CARGO_HOME/bin/cargo" ]; then
        init="$TOOLS/rustup-init"
        curl -sSfL -o "$init" https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init
        echo "b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55  $init" | sha256sum -c --quiet - || { rm -f "$init"; echo "rustup-init hash mismatch"; exit 1; }
        chmod +x "$init"
        "$init" -y --no-modify-path --profile minimal --default-toolchain 1.100.1
    fi
    export PATH="$CARGO_HOME/bin:$PATH"
    echo "Rust: portable 1.100.1"
else
    echo "Rust: $(command -v cargo)"
fi
HACTOOL="$(command -v hactool || true)"
if [ -n "$NSP" ] && [ -z "$HACTOOL" ]; then
    if [ ! -x "$TOOLS/hactool/hactool" ]; then
        git clone -q --depth 1 --branch 1.4.0 https://github.com/SciresM/hactool "$TOOLS/hactool"
        cp "$TOOLS/hactool/config.mk.template" "$TOOLS/hactool/config.mk"
        make -s -C "$TOOLS/hactool" >/dev/null
    fi
    HACTOOL="$TOOLS/hactool/hactool"
    echo "hactool: built 1.4.0"
fi

if [ -n "$NSP" ]; then
    step "Unpacking your NSP"
    python3 "$ROOT/tools/extract_nsp.py" "$NSP" --keys "$KEYS" --hactool "$HACTOOL" --out "$GAME"
fi

step "Recompiling the game (several minutes)"
python3 "$ROOT/tools/build.py" --game "$GAME" --out "$OUT"
[ -f "$OUT/goodjob.cfg" ] || printf '# Good Job! PC settings\n# In the game: F1, Home or both sticks opens the settings menu, F11 is full screen.\n# fps = 60 presents every frame (the Switch game runs at 30).\nfps = 30\n# resolution_scale = 2 renders at 2x (3840x2160); anisotropy = 16 sharper angled textures.\n# resolution_scale = 1\n# anisotropy = 16\n' > "$OUT/goodjob.cfg"
if [ "$KEEP_BUILD" = 0 ]; then
    step "Removing build intermediates"
    rm -rf "$OUT/game-build" "$OUT/goodjob-plugin" "$ROOT/build/target"
fi
step "Done: $OUT/game"
echo "Keep the game file to yourself: it contains the game."
