#!/usr/bin/env python3
"""Draws the Almighty 24 app icon and writes every size the apps and stores need.

Run from the repository root:  python3 tools/make-icons.py
Needs Pillow and numpy. The drawing is made once at 1024 x 1024 and scaled down.
"""
import math
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

BIG = 1024
FONT = "web/fonts/DejaVuSans-Bold.ttf"
OUT_LINE = (122, 90, 58)


def lerp(a, b, t):
    return a + (b - a) * t


def gradient(size, top, bottom):
    """A vertical gradient picture."""
    t = np.linspace(0, 1, size)[:, None, None]
    top = np.array(top, dtype=float)[None, None, :]
    bottom = np.array(bottom, dtype=float)[None, None, :]
    img = (top + (bottom - top) * t).repeat(size, axis=1)
    return Image.fromarray(img.astype(np.uint8), "RGB").convert("RGBA")


def radial(size, cx, cy, r, inner, outer):
    """A round gradient with transparency (inner colour in the middle, outer colour at the edge)."""
    y, x = np.mgrid[0:size, 0:size].astype(float)
    d = np.clip(np.hypot(x - cx, y - cy) / r, 0, 1)[..., None]
    inner = np.array(inner, dtype=float); outer = np.array(outer, dtype=float)
    img = inner + (outer - inner) * d
    return Image.fromarray(img.astype(np.uint8), "RGBA")


def paste_masked(base, layer, mask):
    base.paste(layer, (0, 0), mask)


def circle_mask(size, cx, cy, r):
    m = Image.new("L", (size, size), 0)
    ImageDraw.Draw(m).ellipse([cx - r, cy - r, cx + r, cy + r], fill=255)
    return m


def sparkle(draw, cx, cy, r, color):
    """A four-pointed star."""
    pts = []
    for i in range(8):
        rr = r if i % 2 == 0 else r * 0.28
        a = math.pi / 4 * i - math.pi / 2
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    draw.polygon(pts, fill=color)


def background(size=BIG):
    """Morning sky: blue at the top, warm light at the bottom, a soft sun, clouds and sparkles."""
    bg = gradient(size, (64, 132, 246), (255, 214, 150))
    sun = radial(size, size * 0.5, size * 0.56, size * 0.62, (255, 246, 200, 255), (255, 230, 160, 0))
    bg.alpha_composite(sun)
    d = ImageDraw.Draw(bg, "RGBA")
    # rays of light, very soft
    rays = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    rd = ImageDraw.Draw(rays)
    cx, cy = size * 0.5, size * 0.56
    for i in range(16):
        a0 = i * math.tau / 16; a1 = a0 + math.tau / 32
        rd.polygon([(cx, cy), (cx + size * math.cos(a0), cy + size * math.sin(a0)), (cx + size * math.cos(a1), cy + size * math.sin(a1))], fill=(255, 255, 255, 34))
    bg.alpha_composite(rays.filter(ImageFilter.GaussianBlur(size * 0.004)))
    # clouds at the bottom
    for (x, y, w, h, a) in ((0.14, 0.9, 0.46, 0.17, 235), (0.5, 0.95, 0.6, 0.19, 245), (0.86, 0.88, 0.4, 0.15, 230), (0.34, 1.0, 0.5, 0.15, 255)):
        d.ellipse([size * (x - w / 2), size * (y - h / 2), size * (x + w / 2), size * (y + h / 2)], fill=(255, 255, 255, a))
    # sparkles
    for (x, y, r, a) in ((0.17, 0.2, 0.055, 235), (0.84, 0.16, 0.04, 220), (0.9, 0.42, 0.028, 200), (0.1, 0.5, 0.03, 190), (0.72, 0.08, 0.02, 190)):
        sparkle(d, size * x, size * y, size * r, (255, 255, 255, a))
    return bg


def bird(size=BIG, scale=1.0, dy=0.0, shadow=True):
    """The cockatiel: a round head, crest, cheeks, eyes and beak, with soft light and shade."""
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    k = size / 100.0 * 0.92 * scale
    ox = size / 2 - 50 * k
    oy = size / 2 - 50 * k + dy * size + size * 0.02
    P = lambda x, y: (ox + x * k, oy + y * k)
    d = ImageDraw.Draw(layer, "RGBA")
    if shadow:
        sh = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        ImageDraw.Draw(sh).ellipse([*P(14, 90), *P(86, 101)], fill=(90, 60, 20, 90))
        layer.alpha_composite(sh.filter(ImageFilter.GaussianBlur(size * 0.012)))
    # crest (three feathers)
    for pts, col in ((((40, 36), (34, 14), (40, 3), (48, 18), (50, 34)), (247, 220, 79)),
                     (((50, 34), (48, 10), (56, 0), (62, 14), (58, 34)), (250, 228, 100)),
                     (((58, 34), (62, 18), (74, 12), (74, 28), (66, 38)), (240, 208, 60))):
        d.polygon([P(*p) for p in pts], fill=col + (255,), outline=OUT_LINE + (255,), width=int(2.4 * k))
    # head with a gradient
    hx, hy, hr = P(50, 58)[0], P(50, 58)[1], 38 * k
    head = radial(size, hx - hr * 0.3, hy - hr * 0.45, hr * 1.6, (255, 244, 150, 255), (240, 200, 50, 255))
    m = circle_mask(size, hx, hy, hr)
    layer.paste(head, (0, 0), m)
    d.ellipse([hx - hr, hy - hr, hx + hr, hy + hr], outline=OUT_LINE + (255,), width=int(2.6 * k))
    # shine on the head
    shine = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(shine).ellipse([hx - hr * 0.62, hy - hr * 0.8, hx - hr * 0.12, hy - hr * 0.5], fill=(255, 255, 240, 150))
    layer.alpha_composite(shine.filter(ImageFilter.GaussianBlur(size * 0.012)))
    # cheeks
    # (kept inside the outline of the face)
    for cx in (26, 74):
        c = radial(size, P(cx, 65)[0], P(cx, 65)[1], 12 * k, (255, 120, 60, 255), (240, 90, 40, 255))
        layer.paste(c, (0, 0), circle_mask(size, *P(cx, 65), 10.5 * k))
        d.ellipse([P(cx - 4.5, 60)[0], P(cx - 4.5, 60)[1], P(cx + 0.5, 65)[0], P(cx + 0.5, 65)[1]], fill=(255, 170, 120, 190))
    # eyes
    for ex in (36, 64):
        x, y = P(ex, 52)
        d.ellipse([x - 6.2 * k, y - 6.2 * k, x + 6.2 * k, y + 6.2 * k], fill=(58, 31, 30, 255))
        d.ellipse([x - 2.6 * k + 1.2 * k, y - 3.2 * k, x + 1.2 * k + 2.6 * k, y + 1.6 * k], fill=(255, 255, 255, 255))
        d.ellipse([x - 1.2 * k - 1.8 * k, y + 1.2 * k, x - 1.8 * k + 1.2 * k, y + 3.6 * k], fill=(255, 255, 255, 200))
    # eyelashes
    for (a, b, c2, e) in ((30.5, 50.5, 26, 47), (31, 48.5, 27.5, 44), (69.5, 50.5, 74, 47), (69, 48.5, 72.5, 44)):
        d.line([P(a, b), P(c2, e)], fill=(58, 31, 30, 255), width=int(1.6 * k))
    # beak
    d.polygon([P(43, 62), P(50, 57), P(57, 62), P(55, 71), P(50, 74.5), P(45, 71)], fill=(232, 160, 150, 255), outline=OUT_LINE + (255,), width=int(2.2 * k))
    d.line([P(46.5, 64.5), P(50, 66.8), P(53.5, 64.5)], fill=OUT_LINE + (255,), width=int(1.4 * k))
    return layer


def badge(size=BIG, cx=0.8, cy=0.8, r=0.15):
    """A round gold badge with the number 24."""
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    x, y, rr = size * cx, size * cy, size * r
    sh = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(sh).ellipse([x - rr, y - rr + rr * 0.1, x + rr, y + rr + rr * 0.14], fill=(80, 40, 0, 110))
    layer.alpha_composite(sh.filter(ImageFilter.GaussianBlur(size * 0.01)))
    g = radial(size, x - rr * 0.3, y - rr * 0.4, rr * 1.7, (255, 214, 90, 255), (240, 128, 31, 255))
    layer.paste(g, (0, 0), circle_mask(size, x, y, rr))
    d = ImageDraw.Draw(layer, "RGBA")
    d.ellipse([x - rr, y - rr, x + rr, y + rr], outline=(255, 255, 255, 255), width=int(size * 0.012))
    font = ImageFont.truetype(FONT, int(rr * 1.05))
    d.text((x, y + rr * 0.04), "24", font=font, fill=(255, 255, 255, 255), anchor="mm", stroke_width=max(1, int(size * 0.004)), stroke_fill=(170, 80, 10, 255))
    return layer


def full_icon(size=BIG):
    """The complete icon: sky, cockatiel and badge, edge to edge."""
    img = background(size)
    img.alpha_composite(bird(size, 0.8, -0.03))
    img.alpha_composite(badge(size, 0.82, 0.82, 0.13))
    return img


def foreground(size=BIG):
    """Only the cockatiel and the badge, inside the safe area (for the Android adaptive icon)."""
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    img.alpha_composite(bird(size, 0.58, -0.02))
    img.alpha_composite(badge(size, 0.69, 0.71, 0.09))
    return img


def silhouette(size=BIG):
    """One-colour shape of the foreground (for the themed icon of Android 13)."""
    f = foreground(size)
    a = f.split()[3].point(lambda v: 255 if v > 40 else 0)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste((255, 255, 255, 255), (0, 0), a)
    return out


def save(img, path, size):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    img.resize((size, size), Image.LANCZOS).save(path)


def wide(bg_full, w, h):
    """A wide tile: the icon on the left half of a sky, with the name."""
    sky = background(max(w, h)).crop((0, 0, w, h)) if w >= h else background(h).crop((0, 0, w, h))
    b = bird(h * 2, 0.95, -0.02).resize((h, h), Image.LANCZOS)
    sky.alpha_composite(b, (int(w * 0.5 - h * 0.5), 0))
    return sky


def main():
    big = full_icon()
    fg = foreground()
    # Google Play, Microsoft Store and web
    save(big, "store/play/icon-512.png", 512)
    save(big, "web/site/icons/icon-512.png", 512)
    save(big, "web/site/icons/icon-192.png", 192)
    # maskable web icon: the drawing stays inside the centre 80 %
    mask_img = background(BIG)
    mask_img.alpha_composite(bird(BIG, 0.78, -0.02)); mask_img.alpha_composite(badge(BIG, 0.74, 0.74, 0.125))
    save(mask_img, "web/site/icons/icon-maskable-512.png", 512)
    for name, s in (("Square44x44Logo.png", 44), ("Square44x44Logo.scale-200.png", 88), ("Square44x44Logo.targetsize-48.png", 48), ("Square44x44Logo.targetsize-256.png", 256),
                    ("Square71x71Logo.png", 71), ("Square150x150Logo.png", 150), ("Square150x150Logo.scale-200.png", 300), ("Square310x310Logo.png", 310),
                    ("StoreLogo.png", 50), ("StoreLogo.scale-200.png", 100)):
        save(big, "store/assets/" + name, s)
    for name, (w, h) in (("Wide310x150Logo.png", (310, 150)), ("Wide310x150Logo.scale-200.png", (620, 300)), ("SplashScreen.png", (620, 300))):
        wide(big, w * 3, h * 3).resize((w, h), Image.LANCZOS).save("store/assets/" + name)
    # Android: adaptive icon (background is a gradient drawable, foreground and themed icon are pictures)
    save(background(), "app/src/main/res/drawable-nodpi/ic_launcher_background.png", 432)
    save(fg, "app/src/main/res/drawable-nodpi/ic_launcher_foreground.png", 432)
    save(silhouette(), "app/src/main/res/drawable-nodpi/ic_launcher_monochrome.png", 432)
    # Windows program icon
    big.resize((256, 256), Image.LANCZOS).save("windows/assets/almighty24.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])


if __name__ == "__main__":
    main()
