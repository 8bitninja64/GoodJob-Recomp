#!/usr/bin/env python3
"""Renders the settings menu's letters into plugin/src/font.bin: python tools/make_font.py <DejaVuSans-Bold.ttf>

Format (little endian): u16 count, u16 ascent, u16 line height; per glyph u32 code point, u16 width, u16 height,
i16 left, i16 top, u16 advance; then every glyph's coverage bytes, in the same order."""
import struct
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

SIZE = 48
CHARS = [chr(c) for c in range(32, 127)] + list("×–•…◀▶✓°")


def main() -> None:
    font = ImageFont.truetype(sys.argv[1], SIZE)
    ascent, descent = font.getmetrics()
    table, data = b"", b""
    for ch in CHARS:
        left, top, right, bottom = font.getbbox(ch)
        w, h = max(0, right - left), max(0, bottom - top)
        img = Image.new("L", (max(w, 1), max(h, 1)))
        ImageDraw.Draw(img).text((-left, -top), ch, font=font, fill=255)
        table += struct.pack("<IHHhhH", ord(ch), w, h, left, top, round(font.getlength(ch)))
        data += img.tobytes()[: w * h] if w * h else b""
    out = Path(__file__).resolve().parent.parent / "plugin" / "src" / "font.bin"
    out.write_bytes(struct.pack("<HHH", len(CHARS), ascent, ascent + descent) + table + data)
    print(out, out.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
