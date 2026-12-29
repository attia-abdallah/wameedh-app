"""Keeps every message abdallah wrote to Claude Code, word for word, on this PC only.

    python tools/said.py                 writes local/what-abdallah-said.md in the main folder
    python tools/said.py --since 2026-12-29   also prints the messages from that day on

Run it when a feature goes live or the work is left, and check that each new wish or
correction is in docs/ (docs/handbook.md, "Before leaving"). The file is in local/, which git
ignores: the repo is public and messages can hold private things. Never copy it into docs/.
"""
import glob, json, os, re, subprocess, sys

sys.stdout.reconfigure(encoding="utf-8")
SKIP = ("<task-notification", "<command", "<local-command", "[SYSTEM", "Caveat:", "<bash", "[Request interrupted",
        "This session is being continued", "<agent", "<teammate", "Another Claude")
# A word with a digit in it after "password", "secret" or "token", and the shapes keys usually have.
SECRETS = [(re.compile(r"(?i)\b(password|secret|token|key)(\s*(?:is|=|:)?\s+|\s*[=:]\s*)(?=\S*\d)\S{6,}"), r"\1\2[left out]"),
           (re.compile(r"\b(sb_secret_|sbp_|ghp_|gho_|github_pat_|GOCSPX-|1//0|eyJ)[\w\-.]+"), "[left out]")]


def main_folder():
    common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
                            capture_output=True, text=True, check=True).stdout.strip()
    return os.path.dirname(common)


def texts(entry):
    if entry.get("type") == "user":
        said = entry.get("message", {}).get("content")
    elif (entry.get("attachment") or {}).get("type") == "queued_command":
        said = entry["attachment"].get("prompt")
    else:
        return []
    if isinstance(said, str):
        return [said]
    return [part.get("text", "") for part in said or [] if isinstance(part, dict) and part.get("type", "text") == "text"]


def collect(folder):
    name = re.sub(r"[^A-Za-z0-9]", "-", os.path.normpath(folder))
    found, seen = [], set()
    for path in glob.glob(os.path.expanduser(f"~/.claude/projects/{name}*/*.jsonl")):
        with open(path, encoding="utf-8", errors="replace") as lines:
            for line in lines:
                try:
                    entry = json.loads(line)
                except ValueError:
                    continue
                if entry.get("isSidechain") or entry.get("isMeta") or entry.get("isCompactSummary"):
                    continue
                for text in texts(entry):
                    text = re.sub(r"<system-reminder>.*?</system-reminder>", "", text, flags=re.S).strip()
                    same = re.sub(r"\s+", " ", text)
                    if not text or text.startswith(SKIP) or same in seen:
                        continue
                    seen.add(same)
                    for pattern, instead in SECRETS:
                        text = pattern.sub(instead, text)
                    found.append((entry.get("timestamp", ""), text))
    return sorted(found)


def main():
    folder = main_folder()
    said = collect(folder)
    path = os.path.join(folder, "local", "what-abdallah-said.md")
    # Claude Code forgets old conversations: a run that finds fewer messages never replaces a fuller file.
    if os.path.exists(path):
        with open(path, encoding="utf-8") as old:
            before = len(re.findall(r"^### \d{4}-\d\d-\d\dT", old.read(), flags=re.M))
        if before > len(said):
            path = path.replace(".md", "-newer.md")
            print(f"The file kept has {before} messages, this run found {len(said)}: written beside it.")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as out:
        out.write("# Everything abdallah wrote to Claude Code, word for word\n\nMade by tools/said.py. Never in the repo.\n")
        for when, text in said:
            out.write(f"\n### {when[:16]}\n{text}\n")
    print(f"{len(said)} messages, {said[0][0][:10]} to {said[-1][0][:10]}: {path}")
    if "--since" in sys.argv:
        since = sys.argv[sys.argv.index("--since") + 1]
        for when, text in said:
            if when >= since:
                print(f"\n### {when[:16]}\n{text}")


if __name__ == "__main__":
    main()
