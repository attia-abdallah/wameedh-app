"""French puts a space before : ; ? ! and inside « ». It has to be a no-break space, or the sign
can fall alone at the start of a line.

python tools/fr-spaces.py            changes crates/ui/i18n/fr.ftl and server/words/i18n/fr.ftl
python tools/fr-spaces.py --check    changes nothing; exits 1 when a plain space is left
Comments and what Fluent reads as code stay as they are, and so does each line's own ending.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).parent.parent
FTL = ["crates/ui/i18n/fr.ftl", "server/words/i18n/fr.ftl"]
PLAIN = re.compile(r"(?<=\S) (?=[:;?!»])|(?<=«) (?=\S)")
# A message or an attribute starts with its name; the words come after the "=".
NAME = re.compile(r"\s*-?\.?[A-Za-z][\w-]*\s*=\s?")

check = "--check" in sys.argv[1:]
total = 0
for rel in FTL:
    file = ROOT / rel
    lines = file.read_bytes().decode("utf-8").splitlines(keepends=True)
    found = []
    for i, line in enumerate(lines):
        if line.startswith("#"):
            continue
        name = NAME.match(line)
        at = name.end() if name else 0
        new = line[:at] + PLAIN.sub("\u00a0", line[at:])
        if new != line:
            found.append(i + 1)
            lines[i] = new
    total += len(found)
    if check:
        for n in found:
            print(f"{rel}:{n}: a plain space before : ; ? ! or inside « »")
    elif found:
        file.write_bytes("".join(lines).encode("utf-8"))
if check:
    sys.exit(1 if total else 0)
print(f"{total} lines changed")
