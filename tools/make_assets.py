#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 2027 with PIL (deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
ACCENT = "#2dd4bf"
NAMES = ['Flight 104 bags', 'Tow stand 12', 'Flight 220 bags', 'Guidance gate 7', 'Flight 318 bags']
SCORES = [82, 54, 91, 38, 24]
HERO = "apron"

def font(size):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def hexrgb(h):
    return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))

def draw_hero(d, scan_x):
    c = hexrgb(ACCENT)
    if HERO == "bridge":
        d.arc([80, 60, 1120, 430], 180, 360, fill=c, width=7)
        d.line([80, 245, 1120, 245], fill=(226, 232, 240), width=5)
        for x in range(140, 1100, 96):
            d.line([x, 245 - int(120 * (1 - abs(x - 600) / 520)), x, 245], fill=(100, 116, 139), width=3)
    elif HERO == "pylon":
        for cx in (240, 600, 960):
            d.line([cx - 90, 260, cx, 80, cx + 90, 260], fill=(100, 116, 139), width=6)
            d.line([cx - 55, 185, cx + 55, 185], fill=(100, 116, 139), width=4)
        d.line([40, 95, 1160, 95], fill=c, width=5)
    elif HERO == "pipe":
        for cx, r in ((240, 82), (600, 96), (960, 72)):
            d.ellipse([cx - r, 170 - r, cx + r, 170 + r], outline=c, width=14)
            d.ellipse([cx - r // 2, 170 - r // 2, cx + r // 2, 170 + r // 2], outline=(51, 65, 85), width=5)
    elif HERO == "pit":
        for i in range(6):
            y = 258 - i * 30
            d.line([60 + i * 70, y, 1140, y], fill=(71, 85, 105), width=16)
        d.line([80, 268, 1120, 84], fill=c, width=5)
    elif HERO == "yard":
        cols = [c, (56, 189, 248), (250, 204, 21), (74, 222, 128), (148, 163, 184)]
        for i in range(9):
            for j in range(1 + (i * 7) % 3):
                x, y = 70 + i * 118, 226 - j * 42
                d.rounded_rectangle([x, y, x + 104, y + 36], 5, fill=cols[(i + j) % 5])
        d.line([90, 66, 1110, 66], fill=c, width=7)
    else:  # apron
        for i in range(7):
            d.line([-60 + i * 200, 280, 160 + i * 200, 60], fill=c if i % 2 else (71, 85, 105), width=6)
    d.line([scan_x, 60, scan_x, 275], fill=c, width=3)
    d.ellipse([scan_x - 12, 96, scan_x + 12, 120], outline=c, width=5)

def frame(scan_x):
    img = Image.new("RGB", (1200, 750), (7, 11, 22))
    d = ImageDraw.Draw(img)
    c = hexrgb(ACCENT)
    d.rounded_rectangle([36, 28, 300, 62], 17, outline=c, width=2)
    d.text((56, 36), "ARA 2027 · 127.0.0.1:20270", font=font(19), fill=c)
    d.text((36, 76), "Airport Ground Robot Planner", font=font(37), fill=(232, 238, 252))
    draw_hero(d, scan_x)
    for i, (name, score) in enumerate(zip(NAMES, SCORES)):
        x = 36 + (i % 3) * 382
        y = 310 + (i // 3) * 196
        d.rounded_rectangle([x, y, x + 362, y + 176], 18, fill=(17, 24, 42), outline=(45, 58, 86), width=2)
        d.text((x + 20, y + 16), name, font=font(22), fill=(232, 238, 252))
        d.text((x + 20, y + 52), f"{score:.1f}", font=font(52), fill=c)
        d.rounded_rectangle([x + 20, y + 132, x + 342, y + 146], 7, fill=(38, 48, 72))
        d.rounded_rectangle([x + 20, y + 132, x + 20 + int(322 * score / 100), y + 146], 7, fill=c)
    return img

def main():
    os.makedirs(ROOT, exist_ok=True)
    frame(600).save(os.path.join(ROOT, "print.png"))
    frames = [frame(140 + i * 150) for i in range(7)]
    frames[0].save(os.path.join(ROOT, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=220, loop=0)
    print("assets written to", ROOT)

if __name__ == "__main__":
    main()
