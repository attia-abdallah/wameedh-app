"""Design stand-in pictures for the P5 Media screens in Figma.

These are NOT for the app. The app shows only real photos from the club Drive,
and renders nothing when there are none (vision rule 1). Run:
    python make_photos.py
Writes 24 JPGs into ./photos/.
"""
import math, os, random
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "photos")
os.makedirs(OUT, exist_ok=True)
W, H = 1600, 1067


def new(w, h, top, bottom):
    t = np.linspace(0, 1, h)[:, None, None]
    a = np.array(top, float)[None, None, :] * (1 - t) + np.array(bottom, float)[None, None, :] * t
    return np.repeat(a, w, axis=1)


def glow(img, cx, cy, r, color, k=1.0):
    h, w, _ = img.shape
    y, x = np.ogrid[:h, :w]
    d = np.sqrt((x - cx) ** 2 + (y - cy) ** 2) / r
    g = np.exp(-d ** 2)[..., None] * k
    return img + g * np.array(color, float)[None, None, :]


def layer(img, draw_fn, blur=0):
    base = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))
    lay = Image.new("RGBA", base.size, (0, 0, 0, 0))
    draw_fn(ImageDraw.Draw(lay), lay)
    if blur:
        lay = lay.filter(ImageFilter.GaussianBlur(blur))
    base = base.convert("RGBA")
    base.alpha_composite(lay)
    return np.asarray(base.convert("RGB")).astype(float)


def finish(img, name, warm=1.0, blur=0.6, grain=7, vignette=0.45, expose=1.0, motion=0):
    img = img * expose
    img[..., 0] *= 1 + 0.06 * warm
    img[..., 2] *= 1 - 0.06 * warm
    h, w, _ = img.shape
    y, x = np.ogrid[:h, :w]
    d = np.sqrt(((x - w / 2) / (w / 2)) ** 2 + ((y - h / 2) / (h / 2)) ** 2)
    img *= (1 - vignette * np.clip(d - 0.35, 0, 1) ** 1.6)[..., None]
    img += np.random.normal(0, grain, img.shape)
    im = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))
    if motion:
        k = ImageFilter.BoxBlur(motion)
        im = im.filter(k)
    if blur:
        im = im.filter(ImageFilter.GaussianBlur(blur))
    im.save(os.path.join(OUT, name), quality=88)


SKIN = [(198, 150, 118), (160, 112, 84), (214, 172, 140), (120, 84, 62), (184, 136, 104)]
HAIR = [(28, 22, 20), (44, 32, 26), (60, 44, 34), (20, 18, 18)]
CLOTH = [(40, 52, 70), (120, 34, 40), (210, 210, 205), (30, 30, 34), (70, 90, 60), (150, 120, 80), (52, 70, 110)]


def person(d, cx, base_y, s, rnd, facing=True, hijab=None):
    skin = rnd.choice(SKIN)
    cloth = rnd.choice(CLOTH)
    hair = rnd.choice(HAIR)
    # shoulders and torso
    d.rounded_rectangle([cx - 0.62 * s, base_y - 1.25 * s, cx + 0.62 * s, base_y + 0.6 * s], radius=int(0.35 * s), fill=cloth + (255,))
    d.rectangle([cx - 0.14 * s, base_y - 1.45 * s, cx + 0.14 * s, base_y - 1.2 * s], fill=skin + (255,))
    hx0, hy0, hx1, hy1 = cx - 0.3 * s, base_y - 2.05 * s, cx + 0.3 * s, base_y - 1.3 * s
    if hijab is None:
        hijab = rnd.random() < 0.35
    if hijab:
        hc = rnd.choice([(30, 30, 40), (120, 60, 70), (200, 190, 175), (60, 80, 110), (90, 70, 60)])
        d.ellipse([hx0 - 0.1 * s, hy0 - 0.08 * s, hx1 + 0.1 * s, hy1 + 0.25 * s], fill=hc + (255,))
        d.ellipse([hx0 + 0.07 * s, hy0 + 0.12 * s, hx1 - 0.07 * s, hy1 - 0.02 * s], fill=skin + (255,))
    else:
        d.ellipse([hx0, hy0, hx1, hy1], fill=skin + (255,))
        if facing:
            d.chord([hx0 - 0.02 * s, hy0 - 0.06 * s, hx1 + 0.02 * s, hy1 - 0.25 * s], 180, 360, fill=hair + (255,))
        else:
            d.ellipse([hx0 - 0.02 * s, hy0 - 0.04 * s, hx1 + 0.02 * s, hy1 - 0.05 * s], fill=hair + (255,))


def pcb(d, x, y, w, h, rnd, color=(24, 88, 52)):
    d.rounded_rectangle([x, y, x + w, y + h], radius=10, fill=color + (255,))
    for _ in range(26):
        px, py = x + rnd.uniform(0.08, 0.92) * w, y + rnd.uniform(0.08, 0.92) * h
        d.line([px, py, px + rnd.choice([-1, 1]) * rnd.uniform(20, 120), py], fill=(170, 150, 90, 200), width=3)
    for _ in range(7):
        cw, ch = rnd.uniform(30, 90), rnd.uniform(20, 60)
        cx, cy = x + rnd.uniform(0.1, 0.8) * w, y + rnd.uniform(0.1, 0.8) * h
        d.rectangle([cx, cy, cx + cw, cy + ch], fill=(22, 22, 24, 255))
    for i in range(14):
        d.ellipse([x + 20 + i * (w - 40) / 14, y + 12, x + 28 + i * (w - 40) / 14, y + 20], fill=(200, 180, 120, 255))


def bench(name, seed, kind):
    rnd = random.Random(seed)
    img = new(W, H, (40, 34, 30), (88, 70, 56))
    img = glow(img, rnd.uniform(300, 1300), 120, 700, (120, 90, 50), 1.0)

    def f(d, lay):
        d.rectangle([0, 620, W, H], fill=(54, 92, 78, 255))  # cutting mat
        for gx in range(0, W, 80):
            d.line([gx, 620, gx - 120, H], fill=(70, 112, 96, 255), width=2)
        if kind in ("pcb", "solder"):
            pcb(d, 420, 560, 760, 360, rnd)
        if kind == "breadboard":
            d.rounded_rectangle([360, 600, 1240, 900], radius=12, fill=(232, 230, 222, 255))
            for r in range(10):
                for c in range(44):
                    d.rectangle([400 + c * 19, 630 + r * 26, 405 + c * 19, 636 + r * 26], fill=(60, 60, 60, 255))
            for _ in range(9):
                col = rnd.choice([(200, 40, 40), (30, 30, 30), (40, 90, 200), (230, 190, 40), (40, 160, 70)])
                a = (rnd.uniform(400, 1200), rnd.uniform(640, 880))
                b = (rnd.uniform(400, 1200), rnd.uniform(640, 880))
                d.line([a, ((a[0] + b[0]) / 2, min(a[1], b[1]) - 60), b], fill=col + (255,), width=7)
        if kind == "solder":
            d.line([1500, 200, 980, 640], fill=(40, 40, 44, 255), width=34)
            d.line([980, 640, 900, 700], fill=(180, 180, 185, 255), width=8)
        if kind == "hands" or kind == "solder":
            sk = rnd.choice(SKIN)
            d.ellipse([180, 700, 520, 980], fill=sk + (255,))
            d.rounded_rectangle([0, 780, 330, 1000], radius=80, fill=rnd.choice(CLOTH) + (255,))
        if kind == "hands":
            pcb(d, 520, 600, 600, 300, rnd, (30, 60, 120))
            sk = rnd.choice(SKIN)
            d.ellipse([1050, 640, 1380, 900], fill=sk + (255,))
        if kind == "scope":
            d.rounded_rectangle([380, 240, 1220, 820], radius=18, fill=(210, 210, 205, 255))
            d.rectangle([440, 300, 1000, 720], fill=(14, 22, 30, 255))
            pts = [(440 + i * 4, 510 + 120 * math.sin(i / 14)) for i in range(140)]
            d.line(pts, fill=(120, 230, 210, 255), width=4)
            for k in range(6):
                d.ellipse([1060, 320 + k * 70, 1120, 380 + k * 70], fill=(50, 50, 55, 255))

    img = layer(img, f, blur=1.2)
    img = glow(img, W * 0.55, 500, 500, (60, 45, 20), 0.6)
    finish(img, name, warm=1.2)


def room(name, seed, rows=3):
    rnd = random.Random(seed)
    img = new(W, H, (52, 56, 62), (30, 30, 34))

    def f(d, lay):
        d.rectangle([520, 120, 1180, 500], fill=(236, 236, 230, 255))  # projected slide
        d.rectangle([560, 160, 1000, 190], fill=(40, 60, 90, 255))
        for i in range(5):
            d.rectangle([560, 230 + i * 44, 560 + rnd.uniform(200, 520), 246 + i * 44], fill=(90, 96, 104, 255))
        for r in range(rows):
            y = 760 + r * 150
            s = 70 + r * 38
            d.rectangle([0, y + 0.2 * s, W, y + 0.6 * s], fill=(110, 86, 64, 255))
            for i in range(6 - r):
                person(d, 120 + i * (W - 200) / (5.5 - r) + rnd.uniform(-30, 30), y, s, rnd, facing=False)
        person(d, 1330, 620, 95, rnd, facing=True)

    img = layer(img, f, blur=2.0)
    img = glow(img, 850, 300, 500, (50, 50, 46), 0.7)
    finish(img, name, warm=0.6)


def group(name, seed, n=6, outdoor=False):
    rnd = random.Random(seed)
    if outdoor:
        img = new(W, H, (150, 186, 214), (226, 214, 190))
    else:
        img = new(W, H, (60, 66, 74), (40, 42, 46))

    def f(d, lay):
        if outdoor:
            pts = [(0, 620)] + [(x, 560 + 60 * math.sin(x / 210 + seed)) for x in range(0, W + 40, 40)] + [(W, H), (0, H)]
            d.polygon(pts, fill=(120, 116, 86, 255))
            d.rectangle([0, 860, W, H], fill=(176, 160, 128, 255))
        else:
            d.rectangle([180, 90, 1420, 520], fill=(26, 30, 38, 255))  # banner wall
            d.ellipse([740, 180, 860, 330], outline=(220, 220, 214, 255), width=10)  # bulb hint of the club mark
            d.rectangle([782, 330, 818, 370], fill=(220, 220, 214, 255))
        s = 120
        xs = np.linspace(260, W - 260, n)
        for i, x in enumerate(xs):
            person(d, x + rnd.uniform(-20, 20), 1000 + rnd.uniform(-10, 20), s + rnd.uniform(-10, 14), rnd)

    img = layer(img, f, blur=1.4)
    if not outdoor:
        img = glow(img, 800, 400, 900, (40, 36, 30), 0.8)
    finish(img, name, warm=0.8)


def whiteboard(name, seed):
    rnd = random.Random(seed)
    img = new(W, H, (226, 228, 224), (204, 206, 202))

    def f(d, lay):
        col = (30, 60, 140, 255)
        x, y = 200, 300
        for _ in range(6):  # a schematic in marker
            nx = x + rnd.uniform(120, 260)
            d.line([x, y, nx, y], fill=col, width=6)
            if rnd.random() < 0.5:
                for k in range(6):
                    d.line([nx + k * 14, y - 18 * (k % 2 * 2 - 1), nx + (k + 1) * 14, y + 18 * (k % 2 * 2 - 1)], fill=col, width=6)
                nx += 84
            x = nx
        d.line([x, y, x, y + 300], fill=col, width=6)
        d.line([x - 40, y + 300, x + 40, y + 300], fill=col, width=6)
        d.line([x - 24, y + 318, x + 24, y + 318], fill=col, width=6)
        for i in range(4):
            d.line([220, 700 + i * 60, 220 + rnd.uniform(300, 700), 700 + i * 60 + rnd.uniform(-8, 8)], fill=(180, 40, 40, 255), width=5)

    img = layer(img, f, blur=0.8)
    img = glow(img, 1300, 150, 500, (30, 30, 30), 0.4)
    finish(img, name, warm=0.4, vignette=0.3)


def robot(name, seed):
    rnd = random.Random(seed)
    img = new(W, H, (190, 190, 184), (230, 230, 226))

    def f(d, lay):
        pts = [(x, 640 + 180 * math.sin(x / 300 + seed)) for x in range(-40, W + 40, 20)]
        d.line(pts, fill=(18, 18, 18, 255), width=46)
        cx = 760
        cy = 640 + 180 * math.sin(cx / 300 + seed)
        d.rounded_rectangle([cx - 150, cy - 110, cx + 150, cy + 90], radius=24, fill=(20, 80, 160, 255))
        pcb(d, cx - 110, cy - 90, 220, 120, rnd)
        for wx in (-170, 150):
            d.rounded_rectangle([cx + wx, cy - 60, cx + wx + 26, cy + 60], radius=8, fill=(28, 28, 28, 255))
        for i in range(5):
            person(d, 140 + i * 340, 260, 70, rnd)

    img = layer(img, f, blur=1.0)
    finish(img, name, warm=0.5, vignette=0.35)


def stage(name, seed):
    rnd = random.Random(seed)
    img = new(W, H, (18, 20, 30), (40, 34, 40))

    def f(d, lay):
        d.rectangle([300, 820, 700, 1067], fill=(200, 196, 186, 255))
        d.rectangle([700, 760, 1000, 1067], fill=(220, 216, 206, 255))
        d.rectangle([1000, 860, 1300, 1067], fill=(190, 186, 176, 255))
        for x, y in ((850, 760), (500, 820), (1150, 860)):
            for k in (-60, 60):
                person(d, x + k, y, 80, rnd)

    img = layer(img, f, blur=1.4)
    img = glow(img, 850, 300, 600, (120, 110, 90), 0.9)
    finish(img, name, warm=0.7)


def notebook(name, seed):
    rnd = random.Random(seed)
    img = new(W, H, (70, 56, 44), (60, 48, 38))

    def f(d, lay):
        d.polygon([(260, 140), (1360, 180), (1320, 980), (220, 940)], fill=(240, 236, 224, 255))
        for i in range(22):
            y = 200 + i * 36
            d.line([250, y, 1350, y + 40], fill=(160, 190, 210, 255), width=2)
        for _ in range(5):
            x, y = rnd.uniform(380, 1100), rnd.uniform(300, 800)
            d.rectangle([x, y, x + 160, y + 90], outline=(40, 40, 60, 255), width=4)
            d.line([x + 160, y + 45, x + 260, y + 45], fill=(40, 40, 60, 255), width=4)

    img = layer(img, f, blur=0.9)
    img = glow(img, 1200, 200, 700, (90, 70, 40), 0.7)
    finish(img, name, warm=1.0)


def portrait_bench(name, seed):
    rnd = random.Random(seed)
    w, h = 1067, 1600
    img = new(w, h, (36, 32, 30), (80, 64, 52))
    img = glow(img, 700, 300, 600, (130, 96, 50), 0.9)

    def f(d, lay):
        person(d, 520, 1250, 260, rnd, facing=True)
        d.rectangle([0, 1250, w, h], fill=(110, 86, 64, 255))
        pcb(d, 200, 1290, 600, 240, rnd)

    img = layer(img, f, blur=1.6)
    finish(img, name, warm=1.1)


random.seed(7)
np.random.seed(7)
jobs = [
    ("01-bench-pcb.jpg", lambda: bench("01-bench-pcb.jpg", 1, "pcb")),
    ("02-soldering.jpg", lambda: bench("02-soldering.jpg", 2, "solder")),
    ("03-breadboard.jpg", lambda: bench("03-breadboard.jpg", 3, "breadboard")),
    ("04-hands-on-board.jpg", lambda: bench("04-hands-on-board.jpg", 4, "hands")),
    ("05-oscilloscope.jpg", lambda: bench("05-oscilloscope.jpg", 5, "scope")),
    ("06-session-room.jpg", lambda: room("06-session-room.jpg", 6, 3)),
    ("07-session-room-2.jpg", lambda: room("07-session-room-2.jpg", 7, 2)),
    ("08-session-room-3.jpg", lambda: room("08-session-room-3.jpg", 8, 3)),
    ("09-whiteboard.jpg", lambda: whiteboard("09-whiteboard.jpg", 9)),
    ("10-whiteboard-2.jpg", lambda: whiteboard("10-whiteboard-2.jpg", 10)),
    ("11-group.jpg", lambda: group("11-group.jpg", 11, 6)),
    ("12-group-small.jpg", lambda: group("12-group-small.jpg", 12, 3)),
    ("13-group-big.jpg", lambda: group("13-group-big.jpg", 13, 8)),
    ("14-robot-line.jpg", lambda: robot("14-robot-line.jpg", 14)),
    ("15-robot-line-2.jpg", lambda: robot("15-robot-line-2.jpg", 15)),
    ("16-podium.jpg", lambda: stage("16-podium.jpg", 16)),
    ("17-trip.jpg", lambda: group("17-trip.jpg", 17, 7, outdoor=True)),
    ("18-trip-2.jpg", lambda: group("18-trip-2.jpg", 18, 4, outdoor=True)),
    ("19-notebook.jpg", lambda: notebook("19-notebook.jpg", 19)),
    ("20-bench-pcb-2.jpg", lambda: bench("20-bench-pcb-2.jpg", 20, "pcb")),
    ("23-portrait-bench.jpg", lambda: portrait_bench("23-portrait-bench.jpg", 23)),
    ("24-portrait-bench-2.jpg", lambda: portrait_bench("24-portrait-bench-2.jpg", 24)),
]
for n, fn in jobs:
    fn()
# two bad shots, for rating F and Hide
group_bad = lambda: None
rnd = random.Random(21)
img = new(W, H, (40, 42, 46), (26, 26, 30))
img = layer(img, lambda d, l: [person(d, 500 + i * 300, 1000, 130, rnd) for i in range(3)], blur=3)
finish(img, "21-blurry.jpg", motion=14, expose=0.7)
img = new(W, H, (240, 240, 236), (220, 220, 214))
img = layer(img, lambda d, l: [person(d, 400 + i * 400, 1050, 150, rnd) for i in range(3)], blur=1)
finish(img, "22-overexposed.jpg", expose=1.25, vignette=0.1)
print(sorted(os.listdir(OUT)))
