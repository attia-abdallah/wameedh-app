"""Lets the Android app use the camera (the check-in scanner, and scanning a page in
Secretary): adds the permission to the manifest that `cargo tauri android init` generates
on GitHub Actions. The phone still asks its owner the first time. A camera isn't
required, so a tablet without one can install the app.

Usage: python3 tools/android-camera.py src-tauri/gen/android
"""

from __future__ import annotations

import pathlib
import sys

LINES = """    <uses-permission android:name="android.permission.CAMERA" />
    <uses-feature android:name="android.hardware.camera" android:required="false" />
"""


def main(project: str) -> None:
    manifest = pathlib.Path(project) / "app" / "src" / "main" / "AndroidManifest.xml"
    text = manifest.read_text(encoding="utf-8")
    if "android.permission.CAMERA" in text:
        return
    if "    <application" not in text:
        sys.exit(f"no <application> in {manifest}")
    manifest.write_text(text.replace("    <application", LINES + "    <application", 1), encoding="utf-8")
    print(f"camera allowed in {manifest}")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "src-tauri/gen/android")
