"""Puts the notifications (P2.15) into the Android project that `cargo tauri android init`
generates on GitHub Actions: the two classes of src-tauri/android, Firebase's library, the
service in the manifest, the small icon, and where Firebase finds the club's project.

That last part comes from the file Firebase gives (google-services.json), in the environment
variable FIREBASE_ANDROID. Without it the app builds and works; it only gets no notification.

Usage: python3 tools/android-notes.py src-tauri/gen/android
"""

from __future__ import annotations

import json
import os
import pathlib
import sys
from xml.sax.saxutils import escape

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = "tech.wameedh.app"
LIBRARY = "com.google.firebase:firebase-messaging:24.1.2"
# No address is asked of Google before someone is signed in and said yes.
SERVICE = f"""        <meta-data android:name="firebase_messaging_auto_init_enabled" android:value="false" />
        <service android:name="{APP}.NotesService" android:exported="false">
            <intent-filter>
                <action android:name="com.google.firebase.MESSAGING_EVENT" />
            </intent-filter>
        </service>
"""
# Tauri finds the class and its commands by name, so the release build may not rename them.
KEEP = f"-keep class {APP}.NotesPlugin {{ *; }}\n"
# 24 dp at each density. The mark in one flat colour: Android colours it.
SIZES = {"mdpi": 24, "hdpi": 36, "xhdpi": 48, "xxhdpi": 72, "xxxhdpi": 96}


def once(path: pathlib.Path, before: str, add: str) -> None:
    """Adds `add` in front of the first `before`, unless it is there."""
    text = path.read_text(encoding="utf-8")
    if add in text:
        return
    if before not in text:
        sys.exit(f"no {before.strip()!r} in {path}")
    path.write_text(text.replace(before, add + before, 1), encoding="utf-8")


def firebase(given: str) -> str:
    """The values Google's own Gradle plugin would write, as Android resources."""
    try:
        file = json.loads(given)
        client = next(
            c for c in file["client"]
            if c["client_info"]["android_client_info"]["package_name"] == APP
        )
        values = {
            "google_app_id": client["client_info"]["mobilesdk_app_id"],
            "gcm_defaultSenderId": file["project_info"]["project_number"],
            "google_api_key": client["api_key"][0]["current_key"],
            "project_id": file["project_info"]["project_id"],
        }
    except (ValueError, KeyError, IndexError, TypeError, StopIteration):
        # Never the file itself: this log is public.
        sys.exit(f"FIREBASE_ANDROID isn't the google-services.json of {APP}")
    rows = "".join(
        f'    <string name="{k}" translatable="false">{escape(str(v))}</string>\n' for k, v in values.items()
    )
    return f'<?xml version="1.0" encoding="utf-8"?>\n<resources>\n{rows}</resources>\n'


def main(project: str) -> None:
    app = pathlib.Path(project) / "app"
    main_ = app / "src" / "main"
    code = main_ / "java" / pathlib.Path(*APP.split("."))
    if not (code / "MainActivity.kt").is_file():
        sys.exit(f"no MainActivity.kt in {code}")
    for kt in sorted((ROOT / "src-tauri" / "android").glob("*.kt")):
        (code / kt.name).write_text(kt.read_text(encoding="utf-8"), encoding="utf-8")
    (app / "wameedh-notes.pro").write_text(KEEP, encoding="utf-8")
    once(main_ / "AndroidManifest.xml", "    </application>", SERVICE)
    once(app / "build.gradle.kts", 'apply(from = file("tauri.build.gradle.kts"))',
         f'dependencies {{ implementation("{LIBRARY}") }}\n')

    mark = Image.open(ROOT / "identity/logo/app-icon/android-adaptive-monochrome-432.png").convert("RGBA").getchannel("A")
    mark = mark.crop(mark.getbbox())
    side = max(mark.size)
    square = Image.new("L", (side, side))
    square.paste(mark, ((side - mark.width) // 2, (side - mark.height) // 2))
    for density, size in SIZES.items():
        folder = main_ / "res" / f"drawable-{density}"
        folder.mkdir(parents=True, exist_ok=True)
        # Android's own margin around a small icon: 1 dp of the 24 on each side.
        inner = round(size * 22 / 24)
        icon = Image.new("L", (size, size))
        icon.paste(square.resize((inner, inner), Image.LANCZOS), ((size - inner) // 2,) * 2)
        white = Image.new("RGBA", (size, size), (255, 255, 255, 0))
        white.putalpha(icon)
        white.save(folder / "ic_note.png")

    given = os.environ.get("FIREBASE_ANDROID", "").strip()
    if given:
        (main_ / "res" / "values" / "firebase.xml").write_text(firebase(given), encoding="utf-8")
        print("notifications: ready")
    else:
        print("::warning::FIREBASE_ANDROID isn't set: this build gets no notification")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "src-tauri/gen/android")
