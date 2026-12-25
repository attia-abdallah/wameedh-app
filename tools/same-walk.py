"""Did two click tests of the same code see the same? For proving one place against another.

    python tools/same-walk.py pc.json github/*/walk-*.json [the PC's address]

The first is the one to match. Every page it saw has to be among the others' pages, and every
button pressed in both has to give the same page, questions to the server and errors.
"""
import glob
import json
import re
import sys

FIELDS = ["html", "at", "asked", "panics", "reached", "calm"]


def plain(v):
    return re.sub(r"127\.0\.0\.1(:|%3A)\d+", "here", json.dumps(v, ensure_ascii=False))


def page(key, s):
    return key.split(" ")[0], s.get("at"), plain(s.get("html"))


def main():
    first = json.load(open(sys.argv[1], encoding="utf-8"))
    rest = {}
    for p in (f for a in sys.argv[2:] for f in glob.glob(a)):
        rest.update(json.load(open(p, encoding="utf-8")))
    mine = {page(k, s): k for k, s in first.items()}
    theirs = {page(k, s) for k, s in rest.items()}
    lost = [k for p, k in mine.items() if p not in theirs]
    both = [k for k in first if k in rest]
    off = [(k, [f for f in FIELDS if plain(first[k].get(f)) != plain(rest[k].get(f))]) for k in both]
    off = [(k, f) for k, f in off if f]
    errors = lambda w: {e for s in w.values() for e in s["panics"]}  # noqa: E731
    a, b = errors(first), errors(rest)
    print(f"{len(first)} steps and {len(mine)} pages against {len(rest)} steps and {len(theirs)} pages")
    print(f"pages the others never saw: {len(lost)}", *lost[:20], sep="\n  ")
    print(f"buttons only the first pressed: {len(first) - len(both)}")
    print(f"same button, something else: {len(off)}", *off[:20], sep="\n  ")
    print(f"errors only in the first: {sorted(a - b)}\nerrors only in the others: {sorted(b - a)}\nin both: {sorted(a & b)}")
    sys.exit(1 if lost or off or a - b else 0)


main()
