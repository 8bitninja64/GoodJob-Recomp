#!/usr/bin/env bash
# Headless Linux smoke run: tools/linux/smoke.sh <game binary> <run dir> <seconds> [input script]
set -u
exe=$(realpath "$1"); run=$2; secs=$3; input=${4:-}
rm -rf "$run"; mkdir -p "$run/frames"; cd "$run"
KIRIKAE_HEADLESS=1 KIRIKAE_STATS=1 KIRIKAE_MUTE=1 KIRIKAE_GAMEPADS=0 KIRIKAE_SAVES="$PWD/saves" KIRIKAE_FRAME_DUMP="$PWD/frames" \
KIRIKAE_FRAME_DUMP_EVERY=150 KIRIKAE_INPUT="$input" timeout "$secs" "$exe" > run.log 2>&1
echo "rc=$? (124 = stopped by timeout, expected)"
grep -v "^kirikae:   " run.log | grep -v "coverage: new" | head -20
grep -E "\[ *[0-9]+s\]" run.log | tail -1 | cut -c1-120
ls frames | tail -2
