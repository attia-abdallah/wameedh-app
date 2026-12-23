"""Writes addresses.html: every debug address of the app, what it shows, and links.

Runs by itself after every debug build (a Trunk post_build hook in crates/ui/Trunk.toml),
so http://localhost:1420/addresses.html is always current. Nothing to maintain by hand:

- Addresses come from `// address:` lines in crates/ui/src, written next to the code
  that opens them:
      // address: #shell-{full,loading} | P0.04 Phone shell | What it shows | lang day phone
  The braces list the states; the last part says which endings work
  (-ar or -fr, -day for Frostlight, -phone for the 393 wide frame).
- Built status and Figma frames come from docs/build-ledger.md.

Run by hand: python tools/addresses.py  (writes crates/ui/dist/addresses.html).
"""

import html
import json
import os
import pathlib
import re
import sys
from datetime import datetime

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "crates" / "ui" / "src"
LEDGER = ROOT / "docs" / "build-ledger.md"
FIGMA = "https://www.figma.com/design/3uarixcxdouE5SGY4vUOf7/?node-id="
APP = "http://localhost:1420/"

MARK = re.compile(r"//\s*address:\s*(.+)$")


def addresses():
    found = []
    for path in sorted(SRC.rglob("*.rs")):
        for line in path.read_text(encoding="utf-8").splitlines():
            m = MARK.search(line)
            if not m:
                continue
            # "#me-{a,b}[-qr][-ar|-fr][-day][-phone]": the endings are said again at the end.
            said = re.sub(r"^(\S*?)(\[-.*?\])+(?=\s)", r"\1", m.group(1))
            parts = [p.strip() for p in said.split("|")]
            parts += [""] * (4 - len(parts))
            addr, screen, what, mods = parts[:4]
            b = re.match(r"(#[\w-]*?)\{([^}]*)\}$", addr)
            if b:
                base, states = b.group(1), [s.strip() for s in b.group(2).split(",")]
            else:
                base, states = addr, [""]
            found.append({
                "base": base, "states": states, "screen": screen, "what": what,
                "mods": mods.split(), "file": path.relative_to(ROOT).as_posix(),
            })
    return found


def ledger():
    rows = []
    if not LEDGER.exists():
        return rows
    for line in LEDGER.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 6 and re.match(r"P\d+\.\d+ ", cells[0]):
            rows.append({"screen": cells[0], "state": cells[1], "figma": cells[3],
                         "built": cells[4], "note": cells[5]})
    return rows


def rows_for(screen, state, rows):
    code = screen.split(" ")[0]
    mine = [r for r in rows if r["screen"].split(" ")[0] == code]
    if not state:
        return mine
    return [r for r in mine if r["state"] == state or r["state"].startswith(state + ",")
            or r["state"].startswith(state + " ")]


def figma_links(cell):
    ids = re.findall(r"\d+:\d+", cell)
    labels = ["phone", "PC"] if len(ids) == 2 else [""] * len(ids)
    return " ".join(
        f'<a class="fig" href="{FIGMA}{i.replace(":", "-")}" target="_blank">Figma {l}</a>'.replace(" </a>", "</a>")
        for i, l in zip(ids, labels))


def link(href, text):
    return f'<a class="go" data-href="{html.escape(href)}" href="{APP}{html.escape(href)}" target="_blank">{text}</a>'


def build():
    rows = ledger()
    out = []
    def order(a):
        m = re.match(r"P(\d+)\.(\d+)", a["screen"])
        return (int(m.group(1)), int(m.group(2))) if m else (-1, 0)
    for a in sorted(addresses(), key=order):
        langs = [("", "English"), ("-fr", "Français"), ("-ar", "العربية")] if "lang" in a["mods"] else [("", "Open")]
        themes = [("", "Night"), ("-day", "Frostlight")] if "day" in a["mods"] else [("", "")]
        body = []
        for st in a["states"]:
            addr = a["base"] + st
            cells = []
            for lt, ln in langs:
                links = " ".join(link(addr + lt + tt, tn or ln) for tt, tn in themes)
                cells.append(f"<td>{links}</td>")
            led = rows_for(a["screen"], st, rows)
            built = "yes" if led and all(r["built"] == "yes" for r in led) else ("not yet" if led else "")
            figs = " ".join(figma_links(r["figma"]) for r in led[:1])
            name = st or "open"
            body.append(f'<tr><th><code>{html.escape(addr)}</code><span>{html.escape(name)}</span></th>'
                        f'{"".join(cells)}<td class="small">{figs}</td><td class="small">{built}</td></tr>')
        heads = "".join(f"<th>{ln}</th>" for _, ln in langs)
        phone = "phone" in a["mods"]
        out.append(f'''
<section data-phone="{str(phone).lower()}">
  <h2>{html.escape(a["screen"])}</h2>
  <p>{html.escape(a["what"])}</p>
  <table><thead><tr><th>Address</th>{heads}<th>Design</th><th>Built</th></tr></thead>
  <tbody>{"".join(body)}</tbody></table>
  <p class="small">From <code>{html.escape(a["file"])}</code></p>
</section>''')

    stamp = datetime.now().strftime("%d %b %Y, %H:%M")
    return f'''<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Wameedh: debug addresses</title>
<style>
  :root {{ color-scheme: dark; --page: #080c12; --surface: #121a26; --ink: #e5ecf5;
          --copy: #a7b5c7; --muted: #7f8da0; --hair: #e5ecf517; --accent: #b7d4fa; }}
  body {{ margin: 0; background: var(--page); color: var(--copy);
         font: 15px/1.5 "IBM Plex Sans", system-ui, sans-serif; }}
  main {{ max-width: 980px; margin: 0 auto; padding: 32px 24px 64px; }}
  h1 {{ color: var(--ink); font-weight: 500; font-size: 28px; margin: 0 0 4px; }}
  h2 {{ color: var(--ink); font-weight: 500; font-size: 18px; margin: 0 0 4px; }}
  section {{ background: var(--surface); border: 1px solid var(--hair); border-radius: 16px;
            padding: 20px; margin-top: 20px; overflow-x: auto; }}
  p {{ margin: 0 0 12px; }}
  table {{ border-collapse: collapse; width: 100%; }}
  th, td {{ text-align: start; padding: 8px 12px 8px 0; border-top: 1px solid var(--hair);
           vertical-align: top; font-weight: 400; }}
  thead th {{ border-top: 0; color: var(--muted); font-size: 13px; }}
  tbody th span {{ display: block; color: var(--muted); font-size: 13px; }}
  code {{ font-family: "IBM Plex Mono", ui-monospace, monospace; color: var(--ink); font-size: 13px; }}
  a {{ color: var(--accent); text-decoration: none; margin-inline-end: 10px; white-space: nowrap; }}
  a:hover {{ text-decoration: underline; }}
  .small {{ font-size: 13px; color: var(--muted); }}
  label {{ display: inline-flex; gap: 8px; align-items: center; margin-top: 12px; color: var(--ink); }}
  .top a {{ margin-inline-end: 16px; }}
</style></head>
<body><main>
  <h1>Debug addresses</h1>
  <p class="small">Written by tools/addresses.py after every build, last at {stamp}. Each link opens in a new tab.</p>
  <p class="top"><a href="{APP}" target="_blank">The real app, from the launch flash</a></p>
  <label><input type="checkbox" id="phone"> Phone width (adds <code>-phone</code>, 393 wide)</label>
  {"".join(out)}
</main>
<script>
  const box = document.getElementById("phone");
  const apply = () => document.querySelectorAll("section").forEach(s => {{
    const ok = s.dataset.phone === "true";
    s.querySelectorAll("a.go").forEach(a => {{
      a.href = "{APP}" + a.dataset.href + (box.checked && ok ? "-phone" : "");
    }});
  }});
  box.checked = localStorage.getItem("phone") === "1";
  box.addEventListener("change", () => {{ localStorage.setItem("phone", box.checked ? "1" : "0"); apply(); }});
  apply();
</script>
</body></html>
'''


def main():
    if "--json" in sys.argv:  # for tools/shots.mjs
        print(json.dumps(addresses()))
        return
    if os.environ.get("TRUNK_PROFILE") == "release":
        return  # debug addresses exist only in debug builds
    staging = os.environ.get("TRUNK_STAGING_DIR")
    target = pathlib.Path(staging) if staging else ROOT / "crates" / "ui" / "dist"
    target.mkdir(parents=True, exist_ok=True)
    (target / "addresses.html").write_text(build(), encoding="utf-8")
    if not staging:
        print(target / "addresses.html")


if __name__ == "__main__":
    sys.exit(main())
