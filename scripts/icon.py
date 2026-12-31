"""Draws the dibs icon: a stack of cards with the front one claimed.

    python scripts/icon.py      writes crates/app/assets/dibs.{ico,png}

Needs Pillow. Small sizes get fewer, thicker shapes so they stay sharp.
"""
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).parent.parent / "crates/app/assets"
BACK, EDGE = (17, 18, 21, 255), (62, 66, 75, 255)
BEHIND, CARD, CLAIM = (74, 79, 90, 255), (236, 238, 242, 255), (62, 201, 138, 255)


def draw(size: int) -> Image.Image:
    k = 8  # drawn large, then scaled down for smooth edges
    n = size * k
    im = Image.new("RGBA", (n, n))
    d = ImageDraw.Draw(im)

    def box(x0, y0, x1, y1, r, **look):
        d.rounded_rectangle([x0 * n, y0 * n, x1 * n - 1, y1 * n - 1], r * n, **look)

    if size < 32:  # hardly any room: no edge, bigger cards
        box(0, 0, 1, 1, 0.22, fill=BACK)
        box(0.36, 0.12, 0.88, 0.62, 0.10, fill=BEHIND)
        box(0.09, 0.25, 0.75, 0.91, 0.12, fill=BACK)
        box(0.13, 0.29, 0.71, 0.87, 0.10, fill=CARD)
        box(0.25, 0.56, 0.59, 0.70, 0.06, fill=CLAIM)
        return im.resize((size, size), Image.LANCZOS)

    line = max(k, round(n * 0.018))
    box(0.02, 0.02, 0.98, 0.98, 0.23, fill=BACK, outline=EDGE, width=line)
    box(0.36, 0.20, 0.80, 0.62, 0.09, fill=BEHIND)
    box(0.17, 0.31, 0.69, 0.81, 0.11, fill=BACK)  # a gap between the two
    box(0.20, 0.34, 0.66, 0.78, 0.09, fill=CARD)
    box(0.29, 0.595, 0.57, 0.685, 0.045, fill=CLAIM)
    box(0.29, 0.455, 0.50, 0.515, 0.03, fill=(168, 173, 184, 255))
    return im.resize((size, size), Image.LANCZOS)


OUT.mkdir(exist_ok=True)
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
images = [draw(s) for s in sizes]
images[-1].save(OUT / "dibs.ico", sizes=[(s, s) for s in sizes], append_images=images[:-1])
images[-1].save(OUT / "dibs.png")
