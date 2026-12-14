#!/usr/bin/env python3
"""Run the recompiled game for a fixed time with diagnostics, for automated tests.

Every run gets its own folder under private/runs/<label>: log, frame dumps, profile,
coverage report and a private save folder (copied from --save-from when given).

    python tools/run.py title --seconds 60
    python tools/run.py menu --input "20:A,25:A" --seconds 90 --every 60
    python tools/run.py look --window          # visible (small) window instead of headless
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PRIVATE = ROOT / "private"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("label")
    ap.add_argument("--exe", default=str(PRIVATE / "kk" / "game.exe"))
    ap.add_argument("--seconds", type=int, default=60)
    ap.add_argument("--input", default="", help="KIRIKAE_INPUT schedule, seconds since hid start")
    ap.add_argument("--every", type=int, default=150, help="dump one frame every N frames")
    ap.add_argument("--from-frame", type=int, default=0)
    ap.add_argument("--window", action="store_true", help="open a window instead of headless")
    ap.add_argument("--sound", action="store_true", help="open the audio device")
    ap.add_argument("--save-from", default="", help="copy this save folder in first")
    ap.add_argument("--env", action="append", default=[], help="extra NAME=VALUE")
    ap.add_argument("--keep", action="store_true", help="keep an existing run folder")
    a = ap.parse_args()

    run = PRIVATE / "runs" / a.label
    if run.exists() and not a.keep:
        shutil.rmtree(run)
    (run / "frames").mkdir(parents=True, exist_ok=True)
    saves = run / "saves"
    if a.save_from:
        shutil.copytree(a.save_from, saves, dirs_exist_ok=True)
    saves.mkdir(exist_ok=True)

    env = dict(os.environ)
    env.update(
        KIRIKAE_STATS="1",
        KIRIKAE_SAVES=str(saves),
        KIRIKAE_FRAME_DUMP=str(run / "frames"),
        KIRIKAE_FRAME_DUMP_EVERY=str(a.every),
        KIRIKAE_FRAME_DUMP_FROM=str(a.from_frame),
        KIRIKAE_PROFILE=str(run / "game.profile"),
        KIRIKAE_COVERAGE=str(run / "game.coverage.json"),
    )
    if not a.window:
        env["KIRIKAE_HEADLESS"] = "1"
    if not a.sound:
        env["KIRIKAE_MUTE"] = "1"
    env["KIRIKAE_GAMEPADS"] = "0"
    if a.input:
        env["KIRIKAE_INPUT"] = a.input
    for kv in a.env:
        k, _, v = kv.partition("=")
        env[k] = v

    log = run / "run.log"
    with open(log, "wb") as f:
        p = subprocess.Popen([str(Path(a.exe).resolve())], cwd=run, env=env, stdout=f, stderr=subprocess.STDOUT)
        try:
            code = p.wait(timeout=a.seconds)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
            code = "timeout (expected)"
    text = log.read_text(errors="replace")
    stats = re.findall(r"\[ *(\d+)s\] (\d+) frames \(([\d.]+) fps", text)
    frames = sorted((run / "frames").glob("*.png"))
    print(f"run {a.label}: exit {code}; {len(frames)} frames dumped; log {log}")
    if stats:
        t, n, fps = stats[-1]
        print(f"  last stats: {t}s, {n} frames, {fps} fps")
    for line in text.splitlines():
        if any(w in line.lower() for w in ("panic", "error", "missing", "unimplemented", "abort", "fatal")):
            print("  !", line[:220])
    if frames:
        print("  last frame:", frames[-1])
    return 0


if __name__ == "__main__":
    sys.exit(main())
