#!/usr/bin/env python3
"""Draws the program's own icon (nothing from the game) to assets/icon: python tools/make_icon.py"""
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "assets" / "icon"
TICK = [(58, 134), (108, 184), (200, 80)]
SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
<rect x="8" y="8" width="240" height="240" rx="56" fill="#0A2236"/>
<path d="M58 134L108 184L200 80" fill="none" stroke="#FFB02E" stroke-width="34" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
"""


def main() -> None:
    k = 4
    im = Image.new("RGBA", (256 * k, 256 * k))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([8 * k, 8 * k, 248 * k, 248 * k], 56 * k, fill="#0A2236")
    d.line([(x * k, y * k) for x, y in TICK], fill="#FFB02E", width=34 * k)
    for x, y in TICK:
        d.ellipse([(x - 17) * k, (y - 17) * k, (x + 17) * k, (y + 17) * k], fill="#FFB02E")
    im = im.resize((256, 256), Image.LANCZOS)
    OUT.mkdir(parents=True, exist_ok=True)
    im.save(OUT / "goodjob.png")
    im.save(OUT / "goodjob.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
    (OUT / "goodjob.svg").write_text(SVG, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
