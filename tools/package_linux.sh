#!/bin/bash
# Builds the Linux release in a container with an old system (Steam Runtime 3, glibc 2.31), so that it runs on newer
# ones, then the AppImage. Needs podman (or docker), and Rust in ~/.cargo and ~/.rustup.
#   tools/package_linux.sh [work folder, default ~/goodjob-linux]
# Result: dist/GoodJob-linux-x64.tar.xz and dist/GoodJob-linux-x64.AppImage. Nothing is uploaded.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$HOME/goodjob-linux}
image=${GOODJOB_IMAGE:-registry.gitlab.steamos.cloud/steamrt/sniper/sdk:latest}
engine=$(command -v podman || command -v docker) || { echo "podman or docker is missing" >&2; exit 1; }
rust=${RUST_TOOLCHAIN_NAME:-1.97.1-x86_64-unknown-linux-gnu}
mkdir -p "$work" "$root/dist"
# A checkout of its own: on Windows' disk Git would see other line ends.
source=${KIRIKAE_SOURCE:-$root/../_Tools/kirikae}
[ -d "$source/.git" ] || source=https://github.com/Cor3Duo/kirikae.git
if [ ! -d "$work/kirikae/.git" ]; then
  git -c safe.directory='*' clone -q "$source" "$work/kirikae"
fi
git -C "$work/kirikae" checkout -q "$(tr -d '\r\n' < "$root/tools/kirikae.commit")"
"$engine" run --rm --security-opt label=disable \
  -v "$root:$root:ro" -v "$work:/work" -v "$HOME/.rustup:/rustup:ro" -v "$HOME/.cargo:/cargo" \
  -e RUSTUP_HOME=/rustup -e CARGO_HOME=/cargo -e RUSTUP_TOOLCHAIN="$rust" -e CARGO_TARGET_DIR=/work/target -e KIRIKAE_SRC=/work/kirikae \
  -e RUST_MIN_STACK=67108864 -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-8}" -e PYTHONDONTWRITEBYTECODE=1 -e HOME=/work/home \
  -w /work "$image" bash -c 'mkdir -p "$HOME"; git config --global --add safe.directory "*"; PATH=/cargo/bin:$PATH exec python3 "$0" --work /work --dist /work/dist' "$root/tools/package.py"
cp "$work/dist/GoodJob-linux-x64.tar.xz" "$root/dist/"
"$root/tools/package_appimage.sh" "$work"
