"""After a merge: throws away what the checks left on this PC, and says how much room it gave.

    python tools/clean-up.py             test sites, photos, logs of the checks
    python tools/clean-up.py --builds    the compiled files too, when the disk is short (the next
                                         build takes long); never the Windows app's own

Only folders this project's tools make inside target/ are named here. Nothing else is touched:
not target/desktop-site or wameedh.exe (the icon on the desktop), not target/fig (Figma's
frames, still needed for comparing), not local/, not a working copy.
"""

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAIN = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout.strip()).parent
LEFT = ["target/sites", "target/shots", "target/check", "target/walks", "target/cmp"]
BUILDS = ["target/wasm32-unknown-unknown", "target/debug/deps", "target/debug/build", "target/debug/incremental",
          "target/debug/.fingerprint", "server/target"]


def size(folder):
    return sum(f.stat().st_size for f in folder.rglob("*") if f.is_file())


def main():
    # Anything else asked deletes nothing: --help once threw a test site away.
    if set(sys.argv[1:]) - {"--builds"}:
        print(__doc__)
        return
    gave = 0
    for name in LEFT + (BUILDS if "--builds" in sys.argv[1:] else []):
        folder = MAIN / name
        if folder.is_dir():
            was = size(folder)
            shutil.rmtree(folder, ignore_errors=True)
            now = size(folder) if folder.is_dir() else 0
            gave += was - now
            print(f"{name}: {(was - now) / 1e9:.1f} GB" + (" (some of it is in use)" if now else ""))
    free = shutil.disk_usage(MAIN).free
    print(f"{gave / 1e9:.1f} GB given back, {free / 1e9:.0f} GB free")


if __name__ == "__main__":
    main()
