#!/usr/bin/env python3
"""Local helper: unpack an NSP of your own game into exefs/ and romfs/ with hactool.

    python tools/extract_nsp.py <game.nsp> --keys <prod.keys from your own console> [--hactool hactool.exe] [--out private/game]

Uses the title key from the NSP's own ticket. Nothing here is shipped; the output stays in private/.
"""
import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# SHA-256 of exefs/main of the version this port is tested with (0100B0500FE4E000 v0).
TESTED_MAIN = "6b3db8168d83a4426933d681e0611162fd27fa3b1993ec5f35170ce060e3efb2"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("nsp")
    ap.add_argument("--keys", required=True)
    ap.add_argument("--hactool", default=str(ROOT.parent / "_Tools" / "hactool" / "hactool.exe"))  # setup.ps1 passes its own
    ap.add_argument("--out", default=str(ROOT / "private" / "game"))
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    quiet = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        subprocess.run([a.hactool, "-k", a.keys, "-t", "pfs0", f"--outdir={tmp}", a.nsp], check=True, **quiet)
        tiks = list(Path(tmp).glob("*.tik"))
        if not tiks:
            sys.exit("no ticket in the NSP")
        titlekey = tiks[0].read_bytes()[0x180:0x190].hex()
        program = max(Path(tmp).glob("*.nca"), key=lambda p: p.stat().st_size)
        for sub in ("exefs", "romfs"):
            shutil.rmtree(out / sub, ignore_errors=True)
        subprocess.run([a.hactool, "-k", a.keys, f"--titlekey={titlekey}", f"--exefsdir={out / 'exefs'}",
                        f"--romfsdir={out / 'romfs'}", program], check=True, **quiet)
    if not (out / "exefs" / "main").exists():
        sys.exit("extraction failed: no exefs/main")
    import hashlib
    main_hash = hashlib.sha256((out / "exefs" / "main").read_bytes()).hexdigest()
    if main_hash != TESTED_MAIN:
        print(f"warning: this is not the tested Good Job! (v0, exefs/main {TESTED_MAIN[:12]}...): got {main_hash[:12]}...; it may not work")
    else:
        print("Good Job! v0: the tested version")
    print("extracted to", out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
