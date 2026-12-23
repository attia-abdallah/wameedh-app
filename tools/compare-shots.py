"""Compares two folders of pictures made by tools/shots.mjs, one per debug address.

python tools/compare-shots.py shots-before shots-after [differences-folder]
Lists every picture that is missing or not the same, pixel for pixel. With a third folder,
each different one is written there as before, after and where they differ, side by side.
The browser smooths the rounded corners of pictures a little differently each time, even for
the same build: a few dozen pixels by up to 7 of 255. Those are counted apart, by name.
Needs Pillow. Exits 1 when anything differs.
"""

import pathlib
import sys

from PIL import Image, ImageChops

before, after = (pathlib.Path(p) for p in sys.argv[1:3])
out = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else None
names = sorted({p.name for p in before.glob("*.png")} | {p.name for p in after.glob("*.png")})
bad = 0
smoothed = []
for n in names:
    a, b = before / n, after / n
    if not a.exists() or not b.exists():
        print(f"{n}: only in {before if a.exists() else after}")
        bad += 1
        continue
    if a.read_bytes() == b.read_bytes():
        continue
    x, y = Image.open(a).convert("RGB"), Image.open(b).convert("RGB")
    d = ImageChops.difference(x, y) if x.size == y.size else None
    if d and not d.getbbox():
        continue
    if d:
        off = d.convert("RGB").split()
        most = ImageChops.lighter(ImageChops.lighter(off[0], off[1]), off[2])
        counts = most.histogram()
        if sum(counts[1:]) < 200 and not any(counts[8:]):
            smoothed.append(n)
            continue
    bad += 1
    print(f"{n}: differs in {d.getbbox() if d else 'size'}")
    if out and d:
        out.mkdir(parents=True, exist_ok=True)
        s = Image.new("RGB", (x.width * 3 + 20, x.height), "grey")
        for i, im in enumerate((x, y, d.point(lambda v: min(255, v * 8)))):
            s.paste(im, (i * (x.width + 10), 0))
        s.save(out / n)
if smoothed:
    print("only smoothed corners:", " ".join(smoothed))
print(f"{len(names)} pictures, {bad} different, {len(smoothed)} with smoothed corners")
sys.exit(1 if bad else 0)
