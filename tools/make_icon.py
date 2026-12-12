"""Draws StellarZIP's icon: StellarHub's planet-with-orbit mark, coral planet and ice ring, with a zipper down its middle.
Run: python tools/make_icon.py   (needs Pillow). Writes assets/icon/stellarzip.png (512) and stellarzip.ico (16 to 256)."""
import math, os
from PIL import Image, ImageDraw, ImageFilter

S = 2048  # drawn large, then scaled down for clean edges
CORAL, CORAL_HI, ICE = (255, 122, 102), (255, 168, 146), (158, 214, 255)

def radial(size, c_in, c_out, center, radius):
    img = Image.new("RGBA", (size, size))
    px = img.load()
    for y in range(size):
        for x in range(size):
            d = min(1.0, math.hypot(x - center[0], y - center[1]) / radius)
            px[x, y] = tuple(int(c_in[i] + (c_out[i] - c_in[i]) * d) for i in range(3)) + (255,)
    return img

def main():
    base = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    # the tile: deep space with a soft glow from the top
    tile = Image.new("RGBA", (S, S))
    td = ImageDraw.Draw(tile)
    for y in range(S):
        t = y / S
        td.line([(0, y), (S, y)], fill=(int(16 + 6 * (1 - t)), int(26 + 10 * (1 - t)), int(51 + 14 * (1 - t)), 255))
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([40, 40, S - 40, S - 40], radius=470, fill=255)
    base.paste(tile, (0, 0), mask)
    d = ImageDraw.Draw(base)
    for (x, y, r) in [(330, 420, 9), (1700, 330, 7), (1560, 1620, 10), (420, 1500, 6), (1000, 260, 6), (1750, 1000, 5)]:
        d.ellipse([x - r, y - r, x + r, y + r], fill=(207, 230, 255, 200))

    cx = cy = S // 2
    R = 560
    # planet
    planet = radial(S, CORAL_HI, (240, 92, 74), (cx - 180, cy - 200), R * 1.7)
    pm = Image.new("L", (S, S), 0)
    ImageDraw.Draw(pm).ellipse([cx - R, cy - R, cx + R, cy + R], fill=255)
    # zipper: two rows of teeth down the middle, a pull at the top, dark navy
    zl = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    zd = ImageDraw.Draw(zl)
    top = cy - R + 120
    n = 0
    y = top
    while y < cy + R - 40:
        off = -34 if n % 2 == 0 else 6
        zd.rounded_rectangle([cx + off, y, cx + off + 28, y + 54], radius=10, fill=(28, 10, 6, 150))
        y += 70
        n += 1
    zd.rounded_rectangle([cx - 56, top - 150, cx + 56, top + 10], radius=40, fill=(28, 10, 6, 215))
    zd.ellipse([cx - 22, top - 112, cx + 22, top - 68], fill=(255, 140, 120, 255))
    planet = Image.alpha_composite(planet, zl)

    # ring: an ellipse, tilted; the back half goes behind the planet, the front half in front
    ring = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(ring).ellipse([cx - 860, cy - 250, cx + 860, cy + 250], outline=ICE + (255,), width=64)
    front = Image.new("L", (S, S), 0)
    ImageDraw.Draw(front).rectangle([0, cy, S, S], fill=255)
    back_ring = Image.composite(Image.new("RGBA", (S, S), (0, 0, 0, 0)), ring, front)   # top half only
    front_ring = Image.composite(ring, Image.new("RGBA", (S, S), (0, 0, 0, 0)), front)  # bottom half only
    back_ring = back_ring.rotate(20, resample=Image.BICUBIC, center=(cx, cy))
    front_ring = front_ring.rotate(20, resample=Image.BICUBIC, center=(cx, cy))

    base = Image.alpha_composite(base, back_ring)
    base.paste(planet, (0, 0), pm)
    base = Image.alpha_composite(base, front_ring)

    out = os.path.join(os.path.dirname(__file__), "..", "assets", "icon")
    os.makedirs(out, exist_ok=True)
    big = base.resize((512, 512), Image.LANCZOS)
    big.save(os.path.join(out, "stellarzip.png"))
    sizes = [16, 24, 32, 48, 64, 128, 256]
    base.resize((256, 256), Image.LANCZOS).save(os.path.join(out, "stellarzip.ico"), sizes=[(s, s) for s in sizes])
    print("written", out)

main()
