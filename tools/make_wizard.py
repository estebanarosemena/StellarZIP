"""Draws the installer's side image and small header image into packaging/windows/. Run: python tools/make_wizard.py (needs Pillow)."""
import math, os, random
from PIL import Image, ImageDraw, ImageFont, ImageFilter

ROOT = os.path.join(os.path.dirname(__file__), "..")
FONT = os.path.join(ROOT, "assets", "fonts", "Unbounded-SemiBold.ttf")
ONEST = os.path.join(ROOT, "assets", "fonts", "Onest-Regular.ttf")
icon = Image.open(os.path.join(ROOT, "assets", "icon", "stellarzip.png")).convert("RGBA")
OUT = os.path.join(ROOT, "packaging", "windows")

def sky(w, h, seed):
    rnd = random.Random(seed)
    img = Image.new("RGB", (w, h))
    px = img.load()
    for y in range(h):
        t = y / h
        for x in range(w):
            px[x, y] = (int(7 + 12 * (1 - t)), int(11 + 20 * (1 - t)), int(24 + 34 * (1 - t)))
    glow = Image.new("RGB", (w, h), (0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([-w * 0.4, h * 0.55, w * 1.4, h * 1.5], fill=(80, 38, 40))
    gd.ellipse([w * 0.1, -h * 0.25, w * 1.6, h * 0.3], fill=(26, 52, 86))
    glow = glow.filter(ImageFilter.GaussianBlur(w * 0.35))
    img = Image.blend(img, Image.composite(glow, img, Image.new("L", (w, h), 255)), 0.55)
    d = ImageDraw.Draw(img)
    for _ in range(int(w * h / 900)):
        x, y = rnd.randrange(w), rnd.randrange(h)
        c = rnd.choice([(200, 222, 255), (255, 200, 190), (160, 190, 230)])
        a = rnd.uniform(0.25, 0.9)
        d.point((x, y), fill=tuple(int(img.getpixel((x, y))[i] * (1 - a) + c[i] * a) for i in range(3)))
    return img

def side(scale):
    w, h = 164 * scale, 314 * scale
    img = sky(w, h, 7)
    s = int(w * 0.78)
    ic = icon.resize((s, s), Image.LANCZOS)
    img.paste(ic, ((w - s) // 2, int(h * 0.12)), ic)
    d = ImageDraw.Draw(img)
    f1 = ImageFont.truetype(FONT, int(17 * scale))
    f2 = ImageFont.truetype(ONEST, int(9.5 * scale))
    for text, f, y, col in [("StellarZIP", f1, 0.66, (240, 244, 255)), ("Free archive manager", f2, 0.74, (150, 165, 195)), ("ZIP · RAR · 7Z · TAR · ISO", f2, 0.78, (120, 135, 165))]:
        tw = d.textlength(text, font=f)
        d.text(((w - tw) / 2, h * y), text, font=f, fill=col)
    d.rectangle([0, h - 3 * scale, w, h], fill=(255, 122, 102))
    return img

def small(scale):
    w = h = 55 * scale
    img = sky(w, h, 3)
    s = int(w * 0.8)
    ic = icon.resize((s, s), Image.LANCZOS)
    img.paste(ic, ((w - s) // 2, (h - s) // 2), ic)
    return img

side_sizes = small_sizes = [1, 1.25, 1.5, 2]  # Windows display scales: 100, 125, 150, 200 %
# Inno wants BMP; draw each at its real size
for k in side_sizes:
    w, h = int(164 * k), int(314 * k)
    base = side(4).resize((w, h), Image.LANCZOS)
    base.save(os.path.join(OUT, f"wizard-{w}.bmp"))
for k in small_sizes:
    w = int(55 * k)
    small(4).resize((w, w), Image.LANCZOS).save(os.path.join(OUT, f"wizard-small-{w}.bmp"))
print("ok")
