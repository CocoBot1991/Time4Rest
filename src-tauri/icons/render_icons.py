#!/usr/bin/env python3
"""Rasterise app-icon.svg / tray.svg geometry into Tauri icon PNGs (needs Pillow).
Geometry mirrors the SVG sources 1:1. Run: python3 render_icons.py, then
`npx tauri icon src-tauri/icons/app-icon.png` is NOT required (icns/ico built here)."""
import os
from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
SS = 4


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def hexc(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def _vgrad(w, h, top, bot):
    g = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(g)
    for y in range(h):
        d.line([(0, y), (w, y)], fill=lerp(top, bot, y / max(1, h - 1)) + (255,))
    return g


def _hgrad(w, h, stops):
    g = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(g)
    for x in range(w):
        t = x / max(1, w - 1)
        for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
            if t0 <= t <= t1:
                c = lerp(c0, c1, (t - t0) / (t1 - t0))
                break
        d.line([(x, 0), (x, h)], fill=c + (255,))
    return g


def _squircle(S, k, inset=100, n=5.0):
    import math
    cx = cy = S / 2
    r = (1024 - 2 * inset) / 2 * k
    pts = []
    for i in range(720):
        t = i / 720 * 2 * math.pi
        c, s_ = math.cos(t), math.sin(t)
        pts.append((cx + r * math.copysign(abs(c) ** (2 / n), c),
                    cy + r * math.copysign(abs(s_) ** (2 / n), s_)))
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).polygon(pts, fill=255)
    return m


def _capsule_mask(S, k, box):
    m = Image.new("L", (S, S), 0)
    x0, y0, x1, y1 = [v * k for v in box]
    ImageDraw.Draw(m).rounded_rectangle([x0, y0, x1, y1], (y1 - y0) / 2, fill=255)
    return m


def app(size=1024):
    """Sand/terracotta squircle; recessed progress capsule above a raised
    ivory capsule (a 90-degree-rotated 'pause' glyph)."""
    k = SS
    S = 1024 * k
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    sq = _squircle(S, k)

    # soft ground shadow
    sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    sh.paste((70, 40, 25, 90), (0, 14 * k), sq)
    img = Image.alpha_composite(img, sh.filter(ImageFilter.GaussianBlur(18 * k)))

    # body: sand -> terracotta, with a thin lighter top rim
    body = _vgrad(S, S, hexc("#E9CFAE"), hexc("#D39577"))
    img.paste(body, (0, 0), sq)
    rim = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    rim.paste((255, 244, 226, 120), (0, 0), sq)
    inner = sq.filter(ImageFilter.MinFilter(1))
    rim_mask = ImageChops.subtract(sq, ImageChops.offset(sq, 0, 5 * k))
    rimlayer = Image.new("RGBA", (S, S), (255, 246, 230, 150))
    img.paste(rimlayer, (0, 0), rim_mask)

    x0, x1, h = 262, 762, 132
    top_box = (x0, 330, x1, 330 + h)
    bot_box = (x0, 540, x1, 540 + h)

    # recessed track with inner shadow
    tm = _capsule_mask(S, k, top_box)
    track = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    track.paste(_vgrad(S, S, hexc("#C98F70"), hexc("#E3BC9A")), (0, 0), tm)
    img = Image.alpha_composite(img, track)
    inv = ImageChops.invert(tm)
    shadow = Image.new("RGBA", (S, S), (90, 45, 30, 150))
    sh_mask = ImageChops.multiply(
        ImageChops.offset(inv, 0, 10 * k).filter(ImageFilter.GaussianBlur(9 * k)), tm)
    img.paste(shadow, (0, 0), sh_mask)

    # progress fill (sage -> amber), 62 %, with glossy top light
    fx1 = x0 + (x1 - x0) * 0.62
    pad = 14
    fbox = (top_box[0] + pad, top_box[1] + pad, fx1, top_box[3] - pad)
    fm = _capsule_mask(S, k, fbox)
    fill = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    fw = int((fbox[2] - fbox[0]) * k)
    grad = _hgrad(fw, S, [(0, hexc("#7FA58B")), (0.55, hexc("#B7B26A")), (1, hexc("#EBA84E"))])
    fill.paste(grad, (int(fbox[0] * k), 0))
    layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    layer.paste(fill, (0, 0), fm)
    gloss = Image.new("RGBA", (S, S), (255, 255, 255, 55))
    gh = fbox[1] + (fbox[3] - fbox[1]) * 0.34
    gm = ImageChops.multiply(fm, _capsule_mask(S, k, (fbox[0] + 14, fbox[1] + 6, fbox[2] - 14, gh)))
    layer.paste(gloss, (0, 0), gm.filter(ImageFilter.GaussianBlur(2 * k)))
    img = Image.alpha_composite(img, layer)

    # raised ivory capsule + drop shadow
    bm = _capsule_mask(S, k, bot_box)
    ds = Image.new("RGBA", (S, S), (95, 50, 30, 120))
    dsm = ImageChops.offset(bm, 0, 12 * k).filter(ImageFilter.GaussianBlur(11 * k))
    img.paste(ds, (0, 0), dsm)
    ivory = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ivory.paste(_vgrad(S, S, hexc("#FBF6EC"), hexc("#E9DDC8")), (0, 0), bm)
    img = Image.alpha_composite(img, ivory)
    hl = ImageChops.subtract(bm, ImageChops.offset(bm, 0, 4 * k))
    img.paste(Image.new("RGBA", (S, S), (255, 255, 255, 190)), (0, 0), hl)

    return img.resize((size, size), Image.LANCZOS)


def tray(size=32, color=(0, 0, 0)):
    """Template glyph: faint track with partial fill above a solid capsule."""
    k = size * SS // 32
    S = 32 * k
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([4 * k, 8 * k, 28 * k, 14 * k], 3 * k, fill=color + (89,))
    d.rounded_rectangle([4 * k, 8 * k, 19 * k, 14 * k], 3 * k, fill=color + (255,))
    d.rounded_rectangle([4 * k, 18 * k, 28 * k, 24 * k], 3 * k, fill=color + (255,))
    return img.resize((size, size), Image.LANCZOS)


def main():
    a = app(1024)
    a.save(os.path.join(HERE, "app-icon.png"))
    a.resize((512, 512), Image.LANCZOS).save(os.path.join(HERE, "icon.png"))
    a.resize((128, 128), Image.LANCZOS).save(os.path.join(HERE, "128x128.png"))
    a.resize((256, 256), Image.LANCZOS).save(os.path.join(HERE, "128x128@2x.png"))
    a.resize((32, 32), Image.LANCZOS).save(os.path.join(HERE, "32x32.png"))
    a.save(os.path.join(HERE, "icon.ico"), sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
    tray(32).save(os.path.join(HERE, "tray.png"))               # macOS template (used by tray.rs)
    tray(64).save(os.path.join(HERE, "tray@2x.png"))            # retina variant
    # Windows: coloured-friendly light glyph for dark taskbars
    tray(32, (240, 244, 242)).save(os.path.join(HERE, "tray-windows.png"))
    # icns via iconutil
    import subprocess, tempfile, shutil
    tmp = tempfile.mkdtemp(suffix=".iconset")
    for s in (16, 32, 128, 256, 512):
        a.resize((s, s), Image.LANCZOS).save(f"{tmp}/icon_{s}x{s}.png")
        a.resize((s * 2, s * 2), Image.LANCZOS).save(f"{tmp}/icon_{s}x{s}@2x.png")
    subprocess.run(["iconutil", "-c", "icns", tmp, "-o", os.path.join(HERE, "icon.icns")], check=True)
    shutil.rmtree(tmp)


if __name__ == "__main__":
    main()
