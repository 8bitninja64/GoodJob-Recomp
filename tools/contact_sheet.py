#!/usr/bin/env python3
"""Tile a run's dumped frames into one labelled image: python tools/contact_sheet.py <run label> [cols]"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

run = Path(__file__).resolve().parent.parent / "private" / "runs" / sys.argv[1]
cols = int(sys.argv[2]) if len(sys.argv) > 2 else 6
frames = sorted((run / "frames").glob("*.png"))
w, h = 320, 180
rows = (len(frames) + cols - 1) // cols
sheet = Image.new("RGB", (cols * w, rows * h), "black")
d = ImageDraw.Draw(sheet)
for i, f in enumerate(frames):
    im = Image.open(f).convert("RGB").resize((w, h))
    x, y = (i % cols) * w, (i // cols) * h
    sheet.paste(im, (x, y))
    d.text((x + 4, y + 4), f.stem.replace("frame", ""), fill="yellow")
out = run / "sheet.png"
sheet.save(out)
print(out)
