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
  * no word named twice in a language: the app stops at start (30 Dec);
  * nothing asked of the database without a sample answer in tools/walk.mjs: the click
    test on GitHub would only say so after twenty minutes (30 Dec).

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


# What the click test never asks today: a form to fill or a second press away. A new one
# gets its sample answer in tools/walk.mjs instead of a place here.
NEVER_PRESSED = set("""
    add_contact_note archive_workshop cancel_handover choose_certificate_design choose_handover
    close_account create_workshop delete_contact_group delete_folder delete_profile_item delete_title
    end_suspension give_grant_right give_star give_titles media_export publish_workshop reopen_account
    reorder_profile reset_fonts room_taken save_certificate_design save_contact save_contact_group
    save_fonts save_past_someone save_session_content save_title save_upload_limits
    save_workshop_audience save_workshop_basics save_workshop_form save_workshop_groups
    save_workshop_seats save_workshop_sessions send_application send_notification send_workshop_tickets
    set_admin_answer set_font_uses set_handover set_log_note set_no_posts settle_name share_contact
    show_in_past stock_file stock_file_add stock_file_undo suspend_person tag_name tag_person
    take_back_star take_grant_right unlock_answer untag_person withdraw_application
""".split())
ASKED = re.compile(r'(?:rpc|call)\w*(?:::<[^(]*>)?\(\s*(?:&?\w+,\s*)*"([a-z_]+)"')

PRINTED = (
    "crates/ui/src/controls/colour.rs",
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
        # The bands of a real resistor (P0.18, the back of the member card).
        if rel.endswith("screens/card_back.rs") and re.search(r"// resistor$", line.rstrip()):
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
        # The name has its own direction, so the box around it finds no letters and reads left to right.
        if path.suffix == ".rs" and re.search(r'dir="auto">\s*\{?<PersonName', code):
            out.append(f'{rel}:{n}: no dir="auto" around PersonName; in Arabic the name leaves its place')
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


def without_sample() -> list[str]:
    walk = (ROOT / "tools" / "walk.mjs").read_text(encoding="utf-8")
    samples = walk[walk.index("const ANSWERS") : walk.index("const PAGE")]
    known = set(re.findall(r"\b([a-z_]+)\b(?=\s*:)", samples)) | set(re.findall(r"'([a-z_]+)'", samples))
    asked: dict[str, str] = {}
    for path in sorted((ROOT / "crates" / "supa" / "src").rglob("*.rs")):
        for name in ASKED.findall(path.read_text(encoding="utf-8")):
            asked.setdefault(name, path.relative_to(ROOT).as_posix())
    return [
        f"{path}: {name} has no sample answer (add it to ANSWERS in tools/walk.mjs)"
        for name, path in sorted(asked.items())
        if name not in known and name not in NEVER_PRESSED
    ]


def main() -> int:
    findings: list[str] = twice() + without_sample()
    for path in sorted([*UI.rglob("*"), *WORDS.rglob("*")]):
        if path.suffix in (".css", ".rs", ".ftl") and "dist" not in path.parts and "target" not in path.parts:
            findings += check(path)
    for f in findings:
        print(f)
    print(f"design rules: {len(findings)} finding(s)")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
