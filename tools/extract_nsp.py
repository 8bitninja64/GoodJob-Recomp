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


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("nsp")
    ap.add_argument("--keys", required=True)
    ap.add_argument("--hactool", default=str(ROOT.parent / "_Tools" / "hactool" / "hactool.exe"))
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
    print("extracted to", out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
