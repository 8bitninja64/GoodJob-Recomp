#!/usr/bin/env python3
"""Drive a running game by hand (for an agent or a person) through Kirikae's KIRIKAE_INPUT_FILE.

    python tools/drive.py start <label> [--window] [--save-from DIR]   # starts the game, returns at once
    python tools/drive.py send <label> "0-2:LUP" "2.5:A" --wait 3          # append input, wait, save shot.png
    python tools/drive.py shot <label>                                     # copy the newest frame to shot.png
    python tools/drive.py stop <label>
    (--p2 on start adds a second player; --p2 on send drives that player)

Input items are KIRIKAE_INPUT items timed from the moment the game reads them. Frames are dumped every
--every frames; older dumps are deleted on each shot so the folder stays small.
"""
import argparse
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run_dir(label: str) -> Path:
    return ROOT / "private" / "runs" / label


def newest_frame(run: Path) -> Path | None:
    frames = sorted((run / "frames").glob("*.png"))
    return frames[-1] if frames else None


def shot(run: Path, scale: float) -> None:
    f = newest_frame(run)
    if not f:
        print("no frame yet")
        return
    out = run / "shot.png"
    try:
        from PIL import Image
        im = Image.open(f)
        if scale != 1.0:
            im = im.resize((int(im.width * scale), int(im.height * scale)))
        im.save(out)
    except Exception:
        shutil.copy(f, out)
    for old in sorted((run / "frames").glob("*.png"))[:-3]:
        old.unlink(missing_ok=True)
    print(f"{out} ({f.name})")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["start", "send", "shot", "stop"])
    ap.add_argument("label")
    ap.add_argument("items", nargs="*")
    ap.add_argument("--wait", type=float, default=2.0)
    ap.add_argument("--every", type=int, default=10)
    ap.add_argument("--scale", type=float, default=0.5)
    ap.add_argument("--window", action="store_true")
    ap.add_argument("--save-from", default="")
    ap.add_argument("--p2", action="store_true", help="start: add player 2 (input2.txt); send: input for player 2")
    ap.add_argument("--env", action="append", default=[], help="start: extra K=V environment")
    ap.add_argument("--exe", default=str(ROOT / "private" / "kk" / "game.exe"))
    a = ap.parse_args()
    run = run_dir(a.label)

    if a.cmd == "start":
        if run.exists():
            shutil.rmtree(run)
        (run / "frames").mkdir(parents=True)
        saves = run / "saves"
        if a.save_from:
            shutil.copytree(a.save_from, saves)
        saves.mkdir(exist_ok=True)
        (run / "input.txt").write_text("")
        env = dict(os.environ, KIRIKAE_STATS="1", KIRIKAE_SAVES=str(saves), KIRIKAE_FRAME_DUMP=str(run / "frames"),
                   KIRIKAE_FRAME_DUMP_EVERY=str(a.every), KIRIKAE_INPUT_FILE=str(run / "input.txt"),
                   KIRIKAE_PROFILE=str(run / "game.profile"), KIRIKAE_COVERAGE=str(run / "game.coverage.json"),
                   KIRIKAE_MUTE="1", KIRIKAE_GAMEPADS="0")
        env.update(kv.split("=", 1) for kv in a.env)
        if a.p2:
            (run / "input2.txt").write_text("")
            env["KIRIKAE_INPUT_FILE_P2"] = str(run / "input2.txt")
        if a.window:
            env["KIRIKAE_WINDOW_SIZE"] = "960x540"
        else:
            env["KIRIKAE_HEADLESS"] = "1"
        log = open(run / "run.log", "wb")
        flags = subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0
        p = subprocess.Popen([str(Path(a.exe).resolve())], cwd=run, env=env, stdout=log, stderr=subprocess.STDOUT, creationflags=flags)
        (run / "pid").write_text(str(p.pid))
        print("started pid", p.pid)
        return 0
    if a.cmd == "send":
        with open(run / ("input2.txt" if a.p2 else "input.txt"), "a") as f:
            for item in a.items:
                f.write(item + "\n")
        time.sleep(a.wait)
        shot(run, a.scale)
        return 0
    if a.cmd == "shot":
        shot(run, a.scale)
        return 0
    if a.cmd == "stop":
        pid = int((run / "pid").read_text())
        if os.name == "nt":
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True)
        else:
            os.kill(pid, 9)
        print("stopped", pid)
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
