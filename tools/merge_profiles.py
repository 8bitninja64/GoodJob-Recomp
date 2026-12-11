#!/usr/bin/env python3
"""Merge the shipped profile (profiles/goodjob.profile) and every run's interpreter profile into private/profile/merged.profile (used by tools/build.py)."""
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "private" / "profile" / "merged.profile"


def merge() -> Path:
    counts: dict[str, int] = {}
    sources = [ROOT / "profiles" / "goodjob.profile", OUT] + sorted((ROOT / "private" / "runs").glob("*/game.profile"))
    for f in sources:
        if not f.exists():
            continue
        for line in f.read_text().splitlines():
            if line.startswith("#") or not line.strip():
                continue
            addr, _, n = line.partition(" ")
            counts[addr] = counts.get(addr, 0) + int(n or 1)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    lines = ["# kirikae: addresses the interpreter ran, for `kirikae build` (address, times entered)"]
    lines += [f"{a} {n}" for a, n in sorted(counts.items(), key=lambda kv: int(kv[0], 16))]
    OUT.write_text("\n".join(lines) + "\n")
    print(f"{OUT}: {len(counts)} addresses")
    return OUT


if __name__ == "__main__":
    merge()
