"""The routine checks of a feature, in one go.

    python tools/check.py --db certificate --pages me/certificates,verify --photos "^(mc|cc|check)-" --server

Always: formatting, design rules, French spaces, lint, app tests. With
    --db WORDS       the database tests with one of these words in their name (comma between); all: every one
    --server         the server's lint and tests
    --pages PLACES   the click test on these pages (the names in PLACES, tools/walk.mjs)
    --deep, --most   as tools/walk.mjs takes them
    --photos REGEX   a picture of every debug address that matches (without -ar and -phone), and
                     contact sheets of them, PC apart from phone, to open and compare with Figma
    --editor         writes in the formatted text editor as a person does (tools/editor.mjs)
    --no-build       the site built the last time, for photos or clicks taken again
    --only STEPS     only these steps, after a fix: fmt,rules,spaces,db,lint,build,tests,server,clicks,editor,photos

Every log is whole in target/check/<branch>/. Here: a line for each step, and every failure and
warning in full. When a step fails or looks odd, read its log. It fails (exit code 1) when a
step does. It compiles in this PC's one build lock, so two of these wait for each other.
"""

import argparse
import os
import re
import subprocess
import sys
import threading
import time
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
ROOT = Path(__file__).resolve().parent.parent
# Every working copy compiles into the main folder's target.
MAIN = Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout.strip()).parent
TARGET = MAIN / "target"
LOCK = Path(os.environ.get("TEMP", "/tmp")) / "wameedh-build-lock"
WASM = ["--target", "wasm32-unknown-unknown"]
STEPS = ["fmt", "rules", "spaces", "db", "lint", "build", "tests", "server", "clicks", "editor", "photos"]
# What says nothing is wrong, though it has a word that would.
FINE = re.compile(r"\b0 (findings?|finding\(s\)|failed|files with a problem|with an error|not settled|wrong|lines changed)"
                  r"|^test .*\.\.\. ok$|\bINFO\b|-D warnings", re.I)
ODD = re.compile(r"warn|error|fail|panick|wrong|not settled|frozen|not pressed|taken again|ignored", re.I)


def said(*command):
    return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout.strip()


class Lock:
    """One heavy job at a time on this PC, whoever asks. Touched every 30 s while held; left
    untouched for three minutes, whoever had it is gone."""

    def __enter__(self):
        told = False
        while True:
            try:
                LOCK.mkdir()
                break
            except FileExistsError:
                try:
                    if time.time() - LOCK.stat().st_mtime > 180:
                        LOCK.rmdir()
                        continue
                except OSError:
                    pass
                if not told:
                    print("another build has the PC: waiting", flush=True)
                    told = True
                time.sleep(2)
        self.over = threading.Event()
        threading.Thread(target=self.beat, daemon=True).start()

    def beat(self):
        while not self.over.wait(30):
            try:
                os.utime(LOCK)
            except OSError:
                return

    def __exit__(self, *_):
        self.over.set()
        try:
            LOCK.rmdir()
        except OSError:
            pass


def built_from_here():
    """The working copies share one build folder, and cargo tells the club's own crates apart by
    their place in the repository and by their files' dates: after a build in another copy, it can
    take that copy's for ours (29 Dec: the tickets were compiled with the workshop tasks' notes).
    So when another copy built last, ours count as changed."""
    last = TARGET / "built-from"
    if last.is_file() and last.read_text(encoding="utf-8") == str(ROOT):
        return
    for f in said("git", "ls-files", "crates", "server", "src-tauri").splitlines():
        try:
            os.utime(ROOT / f)
        except OSError:
            pass
    last.write_text(str(ROOT), encoding="utf-8")


def worth_saying(text, failed):
    """The parts of a log that name a failure or a warning, each to its end; the end of the log
    when it failed and no part does."""
    lines = re.sub(r"\x1b\[[0-9;]*m", "", text).splitlines()
    keep, block = set(), False
    for n, line in enumerate(lines):
        head = re.match(r"(error|warning)(\[|:)|---- .* stdout ----|not ok |failures:", line)
        if head:
            block = True
        elif block and not line.strip() and not (n + 1 < len(lines) and lines[n + 1].startswith((" ", "note", "thread"))):
            block = False
        if block or (ODD.search(line) and not FINE.search(line)):
            keep.add(n)
        # What the click and database tests list under a heading.
        if line.startswith("  ") and n and (n - 1) in keep:
            keep.add(n)
    out = [lines[n] for n in sorted(keep)]
    if failed and (not out or len(lines) <= 60):
        out = lines[-80:]
    return out


class Checks:
    def __init__(self, logs):
        self.logs, self.bad, self.saying = logs, [], threading.Lock()

    def step(self, name, commands, cwd=ROOT, env=None):
        began, text, code = time.time(), "", 0
        for command in commands:
            r = subprocess.run([str(c) for c in command], cwd=cwd, env={**os.environ, **(env or {})},
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            text += f"$ {' '.join(map(str, command))}\n" + r.stdout.decode("utf-8", "replace")
            code = code or r.returncode
        log = self.logs / f"{name}.txt"
        log.parent.mkdir(parents=True, exist_ok=True)  # a clean-up meanwhile takes the folder
        log.write_text(text, encoding="utf-8")
        out = worth_saying(text, code)
        last = next((x for x in reversed(text.splitlines()) if x.strip() and not x.startswith("$")), "")
        with self.saying:
            print(f"{'FAILED' if code else 'ok    '} {name}, {time.time() - began:.0f} s" + ("" if code or out else f": {last[:200]}" if last else ""))
            for line in out:
                print("    " + line)
            if code or out:
                print(f"    the whole log: {log}")
            sys.stdout.flush()
        if code:
            self.bad.append(name)
        return code == 0


def sheets(folder):
    """The pictures side by side: PC two wide, phone eight wide, small enough to open and big
    enough to read."""
    from PIL import Image

    for old in folder.glob("sheet-*.png"):
        old.unlink()
    pictures = sorted(folder.glob("*.png"))
    for kind, each, columns, width in (("pc", 4, 2, 900), ("phone", 8, 8, 270)):
        of = [p for p in pictures if p.stem.endswith("-phone") == (kind == "phone")]
        for n in range(0, len(of), each):
            images = []
            for p in of[n:n + each]:
                i = Image.open(p).convert("RGB")
                images.append(i.resize((width, round(i.height * width / i.width)), Image.LANCZOS))
            tall = max(i.height for i in images)
            sheet = Image.new("RGB", (columns * (width + 12), -(-len(images) // columns) * (tall + 12)), (200, 0, 120))
            for k, i in enumerate(images):
                sheet.paste(i, ((k % columns) * (width + 12), (k // columns) * (tall + 12)))
            to = folder / f"sheet-{kind}-{n // each + 1:02}.png"
            sheet.save(to)
            print(f"    {to}: {', '.join(p.stem for p in of[n:n + each])}")


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--db")
    ask.add_argument("--server", action="store_true")
    ask.add_argument("--pages")
    ask.add_argument("--deep")
    ask.add_argument("--most")
    ask.add_argument("--photos")
    ask.add_argument("--editor", action="store_true")
    ask.add_argument("--no-build", action="store_true")
    ask.add_argument("--only")
    ask.add_argument("--browsers", default="4")
    a = ask.parse_args()
    only = a.only.split(",") if a.only else STEPS
    if set(only) - set(STEPS):
        sys.exit(f"No such step: {', '.join(set(only) - set(STEPS))}")
    branch = re.sub(r"[^\w.-]+", "-", said("git", "branch", "--show-current") or "detached")
    logs, site, photos = (TARGET / x / branch for x in ("check", "sites", "shots"))
    logs.mkdir(parents=True, exist_ok=True)
    dirty = len(said("git", "status", "--porcelain").splitlines())
    print(f"{branch} {said('git', 'rev-parse', '--short', 'HEAD')}" + (f" and {dirty} files not committed" if dirty else ""))
    c, py = Checks(logs), sys.executable
    env = {"CARGO_TARGET_DIR": str(TARGET), "CARGO_BUILD_JOBS": os.environ.get("CARGO_BUILD_JOBS", "4"),
           "PYTHONIOENCODING": "utf8", "WAMEEDH_BROWSERS": a.browsers}
    server = {**env, "CARGO_TARGET_DIR": str(MAIN / "server" / "target")}

    def quick():
        if "fmt" in only:
            c.step("fmt", [["cargo", "fmt", "--all", "--check"]])
            c.step("fmt-server", [["cargo", "fmt", "--all", "--check"]], cwd=ROOT / "server")
        if "rules" in only:
            c.step("rules", [[py, "tools/check-design-rules.py"], [py, "tools/db-update.py", "check"]], env=env)
        if "spaces" in only:
            c.step("spaces", [[py, "tools/fr-spaces.py", "--check"]], env=env)
        if "db" in only and a.db:
            c.step("db", [[py, "tools/db-tests.py", *([] if a.db == "all" else a.db.split(","))]], env=env)

    # The quick ones run beside the first compile.
    beside = threading.Thread(target=quick)
    beside.start()
    # Without anything heavy there is nothing to wait for.
    if not set(only) - {"fmt", "rules", "spaces", "db"}:
        beside.join()
        done(c)
    with Lock():
        built_from_here()
        if "lint" in only:
            c.step("lint", [["cargo", "clippy", "-q", "-p", "wameedh-ui", "-p", "wameedh-supa", *WASM, "--", "-D", "warnings"]], env=env)
        built = True
        if "build" in only and not a.no_build and (a.pages or a.photos or a.editor or a.only):
            ui = ROOT / "crates" / "ui"
            built = c.step("build", [["trunk", "build", "--config", ui / "Trunk.toml", "--dist", site]], cwd=ui, env=env)
        if "tests" in only:
            c.step("tests", [["cargo", "test", "-q", "-p", "wameedh-core", "-p", "wameedh-supa", "-p", "wameedh-ui"]], env=env)
        if "server" in only and a.server:
            c.step("server", [["cargo", "clippy", "-q", "--workspace", "--all-targets", "--", "-D", "warnings"],
                              ["cargo", "test", "-q", "--workspace"]], cwd=ROOT / "server", env=server)
        looks = [x for x, asked in (("clicks", a.pages), ("editor", a.editor), ("photos", a.photos)) if x in only and asked]
        if looks and not (built and (site / "index.html").is_file()):
            print(f"not run, there is no build: {', '.join(looks)}")
            c.bad += looks
            looks = []
        if "clicks" in looks:
            more = [x for k in ("deep", "most") if getattr(a, k) for x in (f"--{k}", getattr(a, k))]
            c.step("clicks", [["node", "tools/walk.mjs", site, logs / "walk.json", "--only", a.pages, "--browsers", a.browsers, *more]], env=env)
        if "editor" in looks:
            c.step("editor", [["node", "tools/editor.mjs", site]], env=env)
        if "photos" in looks:
            for old in photos.glob("*.png"):
                old.unlink()
            c.step("photos", [["node", "tools/shots.mjs", site, photos, a.photos]], env=env)
            sheets(photos)
    beside.join()
    done(c)


def done(c):
    print(f"\n{'FAILED: ' + ', '.join(c.bad) if c.bad else 'everything asked passed'}")
    sys.exit(1 if c.bad else 0)


if __name__ == "__main__":
    main()
