#!/usr/bin/env python3
"""
make-wallpaper.py — generuje tapete HWL OS w palecie systemu.

Tapeta jest rysowana, nie pobierana: ten sam plik mozna odtworzyc w CI i nie
zalezy od licencji zdjecia. Motyw: blueprint — siatka hairline, isometryczne
linie i akcent #00aaff na tle #0c0e12.

Uzycie:
    python3 hwl-os/tools/make-wallpaper.py [-o plik.jpg] [--width 2560] [--height 1440]
"""

from __future__ import annotations

import argparse
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

BG = (12, 14, 18)
SURFACE = (20, 23, 29)
ACCENT = (0, 170, 255)
TEXT = (230, 230, 230)


def hex_to_rgb(value: str) -> tuple[int, int, int]:
    v = value.lstrip("#")
    return tuple(int(v[i:i + 2], 16) for i in (0, 2, 4))

HERE = Path(__file__).resolve().parent
DEFAULT_OUT = HERE.parent / "mkosi.extra/usr/share/backgrounds/hwl-os/default.jpg"


def vertical_gradient(size: tuple[int, int]) -> Image.Image:
    """Tlo: #0c0e12 u dolu, lekko rozjasnione ku gorze (glebia, nie plaskosc)."""
    w, h = size
    img = Image.new("RGB", (1, h))
    px = img.load()
    for y in range(h):
        t = 1.0 - y / max(h - 1, 1)
        mix = 0.55 * t
        px[0, y] = tuple(round(BG[i] + (SURFACE[i] - BG[i]) * mix) for i in range(3))
    return img.resize(size, Image.BILINEAR)


def draw_grid(img: Image.Image, step: int = 48) -> None:
    w, h = img.size
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for x in range(0, w, step):
        major = (x // step) % 5 == 0
        a = 26 if major else 11
        d.line([(x, 0), (x, h)], fill=(*ACCENT, a), width=1)
    for y in range(0, h, step):
        major = (y // step) % 5 == 0
        a = 26 if major else 11
        d.line([(0, y), (w, y)], fill=(*ACCENT, a), width=1)
    img.alpha_composite(layer) if img.mode == "RGBA" else img.paste(
        Image.alpha_composite(img.convert("RGBA"), layer).convert("RGB"), (0, 0)
    )


def draw_arcs(img: Image.Image) -> None:
    """Koncentryczne luki w lewym dolnym rogu — sygnatura HWL."""
    w, h = img.size
    cx, cy = -int(w * 0.04), int(h * 1.04)
    glow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    for i, r in enumerate(range(int(h * 0.30), int(h * 0.95), max(1, int(h * 0.085)))):
        alpha = max(10, 70 - i * 9)
        gd.arc([cx - r, cy - r, cx + r, cy + r], start=268, end=356,
               fill=(*ACCENT, alpha), width=2)
    glow = glow.filter(ImageFilter.GaussianBlur(radius=9))
    sharp = Image.new("RGBA", img.size, (0, 0, 0, 0))
    sd = ImageDraw.Draw(sharp)
    for i, r in enumerate(range(int(h * 0.30), int(h * 0.95), max(1, int(h * 0.085)))):
        sd.arc([cx - r, cy - r, cx + r, cy + r], start=268, end=356,
               fill=(*ACCENT, max(24, 120 - i * 16)), width=1)
    img.paste(Image.alpha_composite(img.convert("RGBA"), glow).convert("RGB"), (0, 0))
    img.paste(Image.alpha_composite(img.convert("RGBA"), sharp).convert("RGB"), (0, 0))


def draw_isometric(img: Image.Image) -> None:
    """Kilka dlugich linii pod katem 30 stopni, jak w rysunku technicznym."""
    w, h = img.size
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    angle = math.radians(30)
    dx, dy = math.cos(angle), -math.sin(angle)
    base_y = int(h * 0.86)
    for i, offset in enumerate(range(-w, w, int(w * 0.16))):
        x0 = offset
        y0 = base_y + i * 18
        x1 = x0 + dx * w * 1.4
        y1 = y0 + dy * w * 1.4
        a = 40 if i % 2 else 24
        d.line([(x0, y0), (x1, y1)], fill=(*TEXT, a), width=1)
    img.paste(Image.alpha_composite(img.convert("RGBA"), layer).convert("RGB"), (0, 0))


def draw_corner_marks(img: Image.Image, pad: int = 56, length: int = 28) -> None:
    """Narożne znaczniki kadru — detal blueprintu."""
    w, h = img.size
    d = ImageDraw.Draw(img)
    for x, y, sx, sy in (
        (pad, pad, 1, 1),
        (w - pad, pad, -1, 1),
        (pad, h - pad, 1, -1),
        (w - pad, h - pad, -1, -1),
    ):
        d.line([(x, y), (x + sx * length, y)], fill=(*ACCENT, 90), width=1)
        d.line([(x, y), (x, y + sy * length)], fill=(*ACCENT, 90), width=1)


def add_grain(img: Image.Image, strength: int = 3) -> Image.Image:
    """Ziarno: bez niego duze plaskie powierzchnie wygladaja jak gradient z CSS."""
    rnd = random.Random(20261212)
    px = img.load()
    w, h = img.size
    for y in range(0, h, 1):
        for x in range(0, w, 1):
            n = rnd.randint(-strength, strength)
            r, g, b = px[x, y]
            px[x, y] = (
                max(0, min(255, r + n)),
                max(0, min(255, g + n)),
                max(0, min(255, b + n)),
            )
    return img


def build(width: int, height: int) -> Image.Image:
    img = vertical_gradient((width, height))
    draw_grid(img)
    draw_arcs(img)
    draw_isometric(img)
    draw_corner_marks(img)
    return add_grain(img)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("-o", "--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--width", type=int, default=2560)
    ap.add_argument("--height", type=int, default=1440)
    ap.add_argument("--accent", default="#00aaff", help="kolor akcentu, np. #ff8a3d")
    args = ap.parse_args()
    global ACCENT
    ACCENT = hex_to_rgb(args.accent)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    build(args.width, args.height).save(args.out, quality=92, optimize=True)
    print(f"OK {args.out} ({args.out.stat().st_size // 1024} KiB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
