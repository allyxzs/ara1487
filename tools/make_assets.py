#!/usr/bin/env python3
"""Generate print.png and demo.gif with PIL (dark UI, accent #e2e8f0)."""
import math, pathlib
from PIL import Image, ImageDraw, ImageFont
ROOT = pathlib.Path(__file__).resolve().parent.parent
ACC = tuple(int("#e2e8f0"[i:i+2], 16) for i in (1, 3, 5))
BG, CARD, TXT, MUT = (7, 11, 20), (22, 30, 46), (229, 231, 235), (159, 176, 201)
def font(s):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        try: return ImageFont.truetype(p, s)
        except OSError: pass
    return ImageFont.load_default()
def frame(t=0.0):
    img = Image.new("RGB", (1200, 675), BG); d = ImageDraw.Draw(img)
    d.rounded_rectangle([40, 36, 1160, 639], 28, fill=CARD)
    d.text((72, 64), "ARA 1487", font=font(30), fill=ACC)
    d.text((72, 104), "Human Spaceflight Timeline", font=font(42), fill=TXT)
    d.text((72, 162), "EN  PT  ES   ·   127.0.0.1:14870", font=font(24), fill=MUT)
    var = "ribbon"
    if var == "map":
        d.rounded_rectangle([72, 220, 1128, 520], 24, fill=(11, 18, 32))
        for x in range(132, 1128, 60): d.line([x, 220, x, 520], fill=(40, 50, 70))
        for y in range(280, 520, 60): d.line([72, y, 1128, y], fill=(40, 50, 70))
        d.line([72, 370, 1128, 370], fill=ACC, width=2)
        for i, (x, y) in enumerate([(300, 385), (260, 350), (760, 320), (880, 300), (430, 265), (950, 255), (1050, 480), (800, 185)]):
            r = 10 + 3 * math.sin(t * 6.28 + i)
            d.ellipse([x-r, y-r, x+r, y+r], fill=ACC)
    elif var == "wall":
        for i in range(8):
            x, y = 72 + (i % 4) * 268, 220 + (i // 4) * 160
            d.rounded_rectangle([x, y, x+248, y+140], 20, fill=(16, 24, 40), outline=ACC if i == int(t*8) % 8 else (50, 62, 84), width=3)
            d.text((x+22, y+20), str([100, 80, 65, 100, 100, 80, 0, 35][i]), font=font(46), fill=ACC)
            d.rounded_rectangle([x+22, y+92, x+180, y+108], 8, fill=(60, 72, 94))
    elif var == "ribbon":
        d.line([72, 420, 1128, 420], fill=ACC, width=4)
        for i in range(7):
            x = 120 + i * 150; lift = int(8 * math.sin(t * 6.28 + i))
            d.rounded_rectangle([x, 250-lift, x+104, 470-lift], 52, fill=(20, 28, 44), outline=ACC, width=3)
            d.ellipse([x+30, 278-lift, x+74, 322-lift], fill=ACC)
            d.text((x+14, 350-lift), str(1961 + i*10), font=font(26), fill=TXT)
    else:
        for i in range(6):
            x, y = 110 + (i % 3) * 360, 240 + (i // 3) * 190
            d.rounded_rectangle([x-60, y-20, x+240, y+150], 24, fill=(16, 24, 40))
            for a in range(0, 360, 18):
                px, py = x+50+52*math.cos(math.radians(a)), y+55+52*math.sin(math.radians(a))
                d.ellipse([px-3, py-3, px+3, py+3], fill=ACC)
            d.ellipse([x+22, y+27, x+78, y+83], fill=ACC)
            d.rounded_rectangle([x+120, y+34, x+220, y+52], 8, fill=(90, 100, 122))
            d.rounded_rectangle([x+120, y+66, x+190, y+82], 8, fill=(60, 72, 94))
    d.text((72, 560), "Local-first · trilingual EN/PT/ES · zero dependencies", font=font(26), fill=MUT)
    return img
if __name__ == "__main__":
    (ROOT / "assets").mkdir(exist_ok=True)
    frame(0.0).save(ROOT / "assets" / "print.png")
    frames = [frame(i / 24) for i in range(24)]
    frames[0].save(ROOT / "assets" / "demo.gif", save_all=True, append_images=frames[1:], duration=110, loop=0)
    print("assets/print.png assets/demo.gif")
