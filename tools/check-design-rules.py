"""Fails the build when interface code breaks the written rules (design-rules 23).

Checks every .css, .rs and .ftl file under crates/ui:
  * no raw colours (hex, rgb, hsl, oklch) outside the generated token file: colours
    come from the tokens only (design-rules 4);
  * no ease-in curves (CLAUDE.md, decided 7 Dec): ease-out or the token curves only;
  * no uppercase text transform or tracked capitals (design-rules 5.3);
  * no font weights above 600 (design-rules 5.3);
  * copper only through the trace: the copper tokens may only appear in files whose
    name contains "trace" (decided 7 Dec: copper is for the PCB trace and its vias);
  * no Arabic-Indic digits in the Arabic text (design-rules 13: Western digits);
  * no word named twice in a language: the app stops at start (30 Dec).

Run: python tools/check-design-rules.py   (exit code 1 lists every finding)
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
UI = ROOT / "crates" / "ui"
# What a note says, shared with the server.
WORDS = ROOT / "server" / "words"

RAW_COLOUR = re.compile(r"#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|oklch|oklab|lab|lch)\(")
EASE_IN = re.compile(r"\bease-in\b(?!-out)|\bease-in-out\b")
UPPERCASE = re.compile(r"text-transform\s*:\s*uppercase|font-variant(?:-caps)?\s*:\s*(?:all-)?small-caps")
HEAVY = re.compile(r"font-weight\s*:\s*(?:[7-9]00|bold|bolder)")
COPPER = re.compile(r"--copper")
ARABIC_DIGITS = re.compile(r"[٠-٩۰-۹]")


PRINTED = (
    "crates/ui/src/screens/certificate_design.rs",
    "crates/ui/src/screens/certificate_sheet.rs",
)


def check(path: pathlib.Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    if path.suffix == ".css":
        # Drop comments, keeping line numbers.
        text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    rel = path.relative_to(ROOT).as_posix()
    out: list[str] = []
    for n, line in enumerate(text.splitlines(), 1):
        code = line.split("//")[0] if path.suffix == ".rs" else line
        # What is printed on a certificate (P4.01) has the ink and the weight its designer
        # chose, not the app's: only on lines marked so, in the two files that draw it.
        if rel in PRINTED and line.rstrip().endswith("// printed"):
            continue
        if path.suffix in (".css", ".rs") and RAW_COLOUR.search(code):
            out.append(f"{rel}:{n}: raw colour; use a token (var(--...))")
        if EASE_IN.search(code):
            out.append(f"{rel}:{n}: ease-in curve; the app never eases in")
        if UPPERCASE.search(code):
            out.append(f"{rel}:{n}: uppercase or small caps; sentence case only")
        if HEAVY.search(code):
            out.append(f"{rel}:{n}: font weight above 600")
        if COPPER.search(code) and "trace" not in path.name:
            out.append(f"{rel}:{n}: copper outside the trace")
        if path.suffix == ".ftl" and ARABIC_DIGITS.search(code):
            out.append(f"{rel}:{n}: Arabic-Indic digit; Western digits only")
    return out


WORD = re.compile(r"^([a-z][a-z0-9-]*) =", re.M)


def twice() -> list[str]:
    """The app's words and the ones it shares with the server are one list."""
    out: list[str] = []
    for lang in ("en", "fr", "ar"):
        seen: set[str] = set()
        for root in (UI, WORDS):
            path = root / "i18n" / f"{lang}.ftl"
            for word in WORD.findall(path.read_text(encoding="utf-8")):
                if word in seen:
                    out.append(f"{path.relative_to(ROOT).as_posix()}: {word} is named twice")
                seen.add(word)
    return out


def main() -> int:
    findings: list[str] = twice()
    for path in sorted([*UI.rglob("*"), *WORDS.rglob("*")]):
        if path.suffix in (".css", ".rs", ".ftl") and "dist" not in path.parts and "target" not in path.parts:
            findings += check(path)
    for f in findings:
        print(f)
    print(f"design rules: {len(findings)} finding(s)")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
