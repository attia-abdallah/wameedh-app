"""Puts the version that is live into the app the Windows shortcut opens.

    python tools/update-desktop.py [commit]

The shortcut (tools/run-desktop.ps1) opens the build kept in target/desktop-site. This takes
the web build GitHub already made and tested for the commit (main's newest, unless one is
named), so nothing is compiled here. An open window keeps working: the build before this one
stays until the next update, and the new one shows at the next opening.
"""

import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
SITE = ROOT / "target" / "desktop-site"


def said(*command: str) -> str:
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(f"{command[0]} {command[1]}: {done.stderr.strip()}")
    return done.stdout


def main() -> None:
    if len(sys.argv) < 2:
        said("git", "fetch", "-q", "origin", "main")
    commit = said("git", "rev-parse", sys.argv[1] if len(sys.argv) > 1 else "origin/main").strip()
    runs = json.loads(said("gh", "run", "list", "--workflow", "clicks.yml", "--commit", commit, "--json", "databaseId,conclusion"))
    run = next((r for r in runs if r["conclusion"] == "success"), None)
    if run is None:
        sys.exit(f"{commit[:7]}: no full click test passed on it, so there is no tested build to take")
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as folder:
        said("gh", "run", "download", str(run["databaseId"]), "-n", "site", "-D", folder)
        new = pathlib.Path(folder)
        if not (new / "index.html").is_file():
            sys.exit("the build has no index.html: the kept one stays")
        SITE.mkdir(parents=True, exist_ok=True)
        list_file = SITE / "version.json"
        last = json.loads(list_file.read_text("utf-8"))["files"] if list_file.is_file() else [
            p.relative_to(SITE).as_posix() for p in SITE.rglob("*") if p.is_file()]
        files = sorted(p.relative_to(new).as_posix() for p in new.rglob("*") if p.is_file())
        # The page itself goes last: until then an opening gets the whole build before.
        for name in sorted(files, key=lambda f: f == "index.html"):
            (SITE / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(new / name, SITE / name)
        keep = {*files, *last, "version.json"}
        for p in SITE.rglob("*"):
            if p.is_file() and p.relative_to(SITE).as_posix() not in keep:
                p.unlink()
        list_file.write_text(json.dumps({"commit": commit, "files": files}), "utf-8")
    print(f"the Windows shortcut opens {commit[:7]} from its next opening")


if __name__ == "__main__":
    main()
