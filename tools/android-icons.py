"""Puts the identity's Android icons (identity/logo/app-icon) into the Android project
that `cargo tauri android init` generates on GitHub Actions.

Usage: python3 tools/android-icons.py src-tauri/gen/android
"""

from __future__ import annotations

import pathlib
import sys

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
ICONS = ROOT / "identity" / "logo" / "app-icon"

# density: (legacy icon file, adaptive layer size in px = 108 dp at that density)
DENSITIES = {
    "mdpi": ("android-legacy-mdpi-48.png", 108),
    "hdpi": ("android-legacy-hdpi-72.png", 162),
    "xhdpi": ("android-legacy-xhdpi-96.png", 216),
    "xxhdpi": ("android-legacy-xxhdpi-144.png", 324),
    "xxxhdpi": ("android-legacy-xxxhdpi-192.png", 432),
}

ADAPTIVE_XML = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background"/>
    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>
"""


def main(project: str) -> None:
    res = pathlib.Path(project) / "app" / "src" / "main" / "res"
    if not res.is_dir():
        sys.exit(f"no Android res folder at {res}")
    layers = {
        "ic_launcher_background": Image.open(ICONS / "android-adaptive-background-432.png").convert("RGBA"),
        "ic_launcher_foreground": Image.open(ICONS / "android-adaptive-foreground-432.png").convert("RGBA"),
        "ic_launcher_monochrome": Image.open(ICONS / "android-adaptive-monochrome-432.png").convert("RGBA"),
    }
    for density, (legacy, size) in DENSITIES.items():
        folder = res / f"mipmap-{density}"
        folder.mkdir(parents=True, exist_ok=True)
        icon = Image.open(ICONS / legacy).convert("RGBA")
        icon.save(folder / "ic_launcher.png")
        icon.save(folder / "ic_launcher_round.png")
        for name, img in layers.items():
            img.resize((size, size), Image.LANCZOS).save(folder / f"{name}.png")
    anydpi = res / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    for name in ("ic_launcher.xml", "ic_launcher_round.xml"):
        (anydpi / name).write_text(ADAPTIVE_XML, encoding="utf-8")
    print(f"icons written into {res}")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "src-tauri/gen/android")
