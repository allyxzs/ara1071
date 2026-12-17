#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real dark UI: amber #ffb340 route comparator with score bars.
Demo numbers match `./bin/ara1071 demo` (fixed fictional routes).
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#ffb340"
ACCENT2 = "#ff8a3d"
ROUTES = [  # name, score, total cost, minutes
    ("River Valley Road", 82.62, 225.00, 315),
    ("Old Town Shortcut", 79.98, 170.00, 430),
    ("Highland Pass", 79.88, 194.50, 360),
    ("Coastal Highway", 77.00, 258.00, 330),
]


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (18, 13, 6))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(18 + 14 * y / H), int(13 + 9 * y / H), int(6 + 4 * y / H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2) + (42,))
    # top bar pills
    d.rounded_rectangle([48, 36, 560, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1071 · Road Guide", font=font(26, True), fill=(255, 246, 229))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(58, 36, 3) if i == 0 else (255, 227, 179))
    d.text((52, 118), "Route comparator · cost 40 + time 30 + pavement 20 + stops 10",
           font=font(27, True), fill=(255, 246, 229))
    # dashed road centre line, dashes slide with t in the gif
    d.rounded_rectangle([48, 164, 1152, 176], 6, fill=(36, 26, 12))
    off = int(t * 76) % 76
    for x in range(48 - 76 + off, 1152, 76):
        x0, x1 = max(x, 52), min(x + 44, 1148)
        if x1 > x0:
            d.rounded_rectangle([x0, 167, x1, 173], 3, fill=hx(ACCENT) + (210,))
    # hero comparator panel
    d.rounded_rectangle([48, 196, 760, 702], 32, fill=(255, 255, 255, 16), outline=(255, 255, 255, 50), width=2)
    for i, (name, score, total, minutes) in enumerate(ROUTES):
        y = 224 + i * 118
        win = i == 0
        d.rounded_rectangle([76, y, 732, y + 100], 22,
                            fill=(255, 179, 64, 26) if win else (255, 255, 255, 12),
                            outline=hx(ACCENT) + (230,) if win else (255, 255, 255, 40),
                            width=3 if win else 1)
        d.text((98, y + 14), name, font=font(23, True), fill=(255, 246, 229))
        if win:
            d.rounded_rectangle([430, y + 12, 590, y + 42], 15, fill=hx(ACCENT))
            d.text((448, y + 17), "RECOMMENDED", font=font(15, True), fill=(58, 36, 3))
        d.text((640, y + 8), f"{score:.1f}", font=font(36, True), fill=hx(ACCENT))
        d.rounded_rectangle([98, y + 56, 560, y + 72], 8, fill=(255, 255, 255, 35))
        w = 462 * score / 100 * (0.82 + 0.18 * t)
        d.rounded_rectangle([98, y + 56, 98 + w, y + 72], 8, fill=hx(ACCENT) if win else (138, 106, 53))
        d.text((98, y + 78), f"total {total:.2f} · {minutes} min", font=font(17), fill=(232, 207, 159))
    # side cards
    cards = [("RECOMMENDED", "River Valley"), ("CHEAPEST", "Old Town · 170"), ("FASTEST", "River · 315 min")]
    for i, (lab, val) in enumerate(cards):
        y = 196 + i * 132
        d.rounded_rectangle([792, y, 1152, y + 112], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
        d.text((822, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((822, y + 48), val, font=font(30, True), fill=(255, 255, 255))
    d.rounded_rectangle([792, 592, 1152, 702], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((822, 610), "FUEL 6.00/L · 12 KM/L", font=font(19, True), fill=hx(ACCENT))
    d.text((822, 640), "tolls + fuel = total", font=font(24, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
