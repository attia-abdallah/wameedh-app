"""Bring the real database to the files of supabase/migrations (.github/workflows/database.yml).

    python tools/db-update.py check              no database: the files' names and what's in them
    python tools/db-update.py look  [--tested F] reads the database only: what waits
    python tools/db-update.py apply [--tested F]
    python tools/db-update.py shape              what the database is made of (tools/db/shape.sql), for F

The real one's password is in WAMEEDH_DATABASE_PASSWORD, never on the command line and never printed;
WAMEEDH_TRY_DATABASE names a throwaway one on this machine instead. The logs of this repo are public: no row of a table is ever printed either, only names of files, tables and
functions, and counts.

An update is recognised by its name, the file's without its number: the real history numbers them
by the moment they went in. That history is never repaired; `supabase db push` is never used.
Each update and its line in the history go in together or not at all, and the first error stops.

No update waits for a click (abdallah, 30 Dec 2026). One that leaves fewer loans, items, members
or files than before is undone, as a mistake, unless its file says it is meant, on a line of its
own: "-- Deletes on purpose: why".
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = Path(os.environ.get("WAMEEDH_MIGRATIONS", ROOT / "supabase" / "migrations"))
# Supabase's session pooler: GitHub's machines can't reach the free plan's direct address. Not
# secrets: the project's name is in the app's address, and the password is what opens it.
REAL = {"PGHOST": "aws-1-eu-west-1.pooler.supabase.com", "PGPORT": "5432",
        "PGUSER": "postgres.vnpvsfdzkzgkonntennu", "PGDATABASE": "postgres"}
COUNTED = ["loans", "loan_items", "items", "profiles", "files"]
MOST = 15
ON_PURPOSE = re.compile(r"^-- Deletes on purpose: \S", re.M)
LOCK = 20261229


class Stop(Exception):
    pass


# ---- The files

def name_of(file):
    return re.fullmatch(r"\d{14}_([a-z0-9_]+)\.sql", file.name)


def files():
    all_ = sorted(FILES.glob("*"))
    by_name = {}
    for f in all_:
        m = name_of(f)
        if not m:
            raise Stop(f"{f.name}: a file here is 14 digits, _, then a name in small letters, .sql")
        if m[1] in by_name:
            raise Stop(f"Two files have the same name, {m[1]}: {by_name[m[1]].name} and {f.name}. Rename the newer one.")
        by_name[m[1]] = f
    return by_name


def statements(sql):
    """The statements of a file, without comments, and with the texts inside quotes emptied."""
    piece = re.compile(
        r"--[^\n]*|(?P<deep>/\*)|(?P<dollar>\$(?:[A-Za-z_]\w*)?\$)|(?P<esc>\b[eE]'(?:[^'\\]|\\.|'')*')"
        r"|(?P<text>'(?:[^']|'')*')|(?P<name>\"(?:[^\"]|\"\")*\")|(?P<end>;)|(?P<word>\w+)|(?P<other>.)", re.S)
    out, now, at = [], [], 0
    while at < len(sql):
        m = piece.match(sql, at)
        at = m.end()
        if m["deep"]:
            depth = 1
            while depth:
                n = re.compile(r"/\*|\*/").search(sql, at)
                if not n:
                    raise Stop("A comment never ends")
                depth, at = depth + (1 if n[0] == "/*" else -1), n.end()
            now.append(" ")
        elif m["dollar"]:
            close = sql.find(m["dollar"], at)
            if close < 0:
                raise Stop(f"{m['dollar']} never ends")
            at = close + len(m["dollar"])
            now.append("$$")
        elif m["esc"] or m["text"]:
            now.append("''")
        elif m["end"]:
            out.append("".join(now))
            now = []
        elif m[0].startswith("--"):
            now.append(" ")
        else:
            now.append(m[0])
    out.append("".join(now))
    return [s for s in (re.sub(r"\s+", " ", s).strip().lower() for s in out) if s]


# What only adds. Whatever isn't here is said in the job's lines, to be read.
SAFE = [re.compile(p) for p in (
    r"create (or replace )?(function|procedure|view|trigger|constraint trigger)\b",
    r"create (unique )?index\b", r"create (temp |temporary )?(table|type|policy|schema|sequence|domain|extension)\b",
    r"drop (function|procedure|policy|trigger|view|index)\b(?!.*\bcascade\b)",
    r"alter (function|policy|view|index|default privileges|type \S+ add value)\b",
    r"(grant|revoke|comment on|notify)\b", r"(set|reset) (?!role|session)",
    r"select cron\.schedule ?\('', '', (''|\$\$)\)$",
)]
SAFE_IN_TABLE = re.compile(
    r"(add( column)?( if not exists)? |add constraint |drop constraint |rename |validate constraint |owner to "
    r"|(enable|force|disable|no force) row level security|(enable|disable) trigger "
    r"|alter( column)? \S+ (set|drop) (default|not null)|replica identity )")


def split_commas(s):
    depth, part, parts = 0, "", []
    for c in s:
        depth += (c == "(") - (c == ")")
        if c == "," and not depth:
            parts.append(part)
            part = ""
        else:
            part += c
    return [p.strip() for p in [*parts, part]]


def doubt(s):
    """What in a statement could change what is there already; none when it can't."""
    if any(p.match(s) for p in SAFE):
        return None
    if m := re.match(r"alter table (if exists )?(only )?\S+ (.*)", s):
        if all(SAFE_IN_TABLE.match(p) and not (p.startswith("drop") and "cascade" in p) for p in split_commas(m[3])):
            return None
    # New rows, unless they replace others or a function of ours makes them.
    if s.startswith("insert into ") and "do update" not in s and not re.search(r"\b(app|public)\.\w+ ?\(", s.split(" ", 3)[-1]):
        return None
    return s[:90]


TRANSACTION = re.compile(r"(begin|start transaction|commit|rollback|end|abort|savepoint|release|prepare transaction)\b")


def read(file):
    """The text of a file as it is committed, and what in it could change what is there already."""
    text = file.read_text(encoding="utf-8").replace("\r\n", "\n")
    found = statements(text)
    for s in found:
        if TRANSACTION.match(s):
            raise Stop(f"{file.name}: \"{s[:40]}\" would let half of it stay after an error. Take it out.")
    if re.search(r"^\s*\\", re.sub(r"(\$\w*\$).*?\1", "", text, flags=re.S), re.M):
        raise Stop(f"{file.name}: a line starts with \\, which is not SQL.")
    return text, [w for w in map(doubt, found) if w]


# ---- The database

def connection():
    """The real database with the password abdallah pasted in GitHub, or a throwaway one by its address."""
    env = {**os.environ, "PGCLIENTENCODING": "UTF8", "PGCONNECT_TIMEOUT": "20", "PGAPPNAME": "database updates"}
    url, password = env.pop("WAMEEDH_TRY_DATABASE", ""), env.pop("WAMEEDH_DATABASE_PASSWORD", "").strip()
    if url:
        m = re.fullmatch(r"postgresql://(\w+):(\w+)@127\.0\.0\.1:(\d+)/(\w+)", url)
        if not m:
            raise Stop("WAMEEDH_TRY_DATABASE is only for a throwaway database on this machine.")
        return {**env, "PGHOST": "127.0.0.1", **dict(zip(("PGUSER", "PGPASSWORD", "PGPORT", "PGDATABASE"), m.groups()))}
    if not password:
        raise Stop("The database's password isn't in GitHub: docs/handbook.md, \"Database updates\", says where abdallah pastes it.")
    if os.environ.get("GITHUB_ACTIONS"):
        print(f"::add-mask::{password}", flush=True)
    return {**env, **REAL, "PGPASSWORD": password, "PGSSLMODE": "verify-full",
            "PGSSLROOTCERT": str(ROOT / "tools" / "db" / "supabase-ca.crt")}


def clean(error):
    """An error without anybody's data: the logs are public."""
    lines = [re.sub(r"^psql:.*?([^/\\:]+\.sql):", r"\1 line ", x) for x in error.splitlines() if x.strip()]
    text = "\n".join(x for x in lines if not re.search(r"NOTICE|^\s*(DETAIL|CONTEXT)", x))
    text = re.sub(r"[^\s@\"'(]+@[^\s@\"')]+", "[left out]", text)
    return re.sub(r"(?<!\w)\+?\d[\d ]{6,}\d(?!\w)", "[left out]", re.sub(r"(invalid input .*?: ).*", r"\1[left out]", text))[-1500:]


def psql(env, *args, read_only=True):
    more = {"PGOPTIONS": "-c default_transaction_read_only=on"} if read_only else {}
    tool = os.environ.get("WAMEEDH_PSQL") or shutil.which("psql") or "psql"
    return subprocess.run([tool, "-X", "-q", "-A", "-t", "-w", "-F", "\t", "-v", "ON_ERROR_STOP=1", "-v", "VERBOSITY=terse", *map(str, args)],
                          env={**env, **more}, capture_output=True, encoding="utf-8", errors="replace")


def ask(env, sql):
    # Said again inside: the pooler may not pass PGOPTIONS on.
    r = psql(env, "-c", "set default_transaction_read_only = on", "-c", "set search_path = public, extensions", "-c", sql)
    if r.returncode:
        if "password authentication failed" in r.stderr:
            raise Stop("Supabase refused the password pasted in GitHub: reset it there and paste the new one.")
        raise Stop("The database didn't answer:\n" + clean(r.stderr))
    return [line.split("\t") for line in r.stdout.splitlines() if line]


COUNTS = "concat_ws(',', " + ", ".join(f"(select count(*) from public.{t})" for t in COUNTED) + ")"


def counts(env):
    return dict(zip(COUNTED, map(int, ask(env, f"select {COUNTS}")[0][0].split(","))))


def waiting(env, all_):
    there = [r[0] for r in ask(env, "select coalesce(name, '(no name)') from supabase_migrations.schema_migrations order by version")]
    unknown = [n for n in there if n not in all_]
    if unknown:
        raise Stop(f"The database has {len(unknown)} with no file here: {', '.join(unknown[:10])}. Nothing was applied.")
    missing = [f for n, f in all_.items() if n not in there]
    if len(missing) > MOST:
        raise Stop(f"{len(missing)} are missing, more than {MOST}: that looks wrong. Nothing was applied.")
    return missing


def compare(env, tested):
    want = dict(line.split("\t") for line in Path(tested).read_text(encoding="utf-8").splitlines() if line)
    if len(want) < 100 and "WAMEEDH_MIGRATIONS" not in os.environ:
        raise Stop("The tested database's list is nearly empty: nothing to compare with.")
    real = dict(shape(env))
    wrong = [f"{n}: " + ("missing on the real one" if n not in real else "only on the real one" if n not in want else "different")
             for n in sorted({*want, *real}) if want.get(n) != real.get(n)]
    if wrong:
        raise Stop(f"The real database is not the tested one, {len(wrong)} differ:\n  " + "\n  ".join(wrong[:40]))
    return f"the real database is the tested one ({len(want)} things compared)"


def shape(env):
    return ask(env, f"select name, body from ({(ROOT / 'tools' / 'db' / 'shape.sql').read_text(encoding='utf-8')}) s order by name collate \"C\"")


def quoted(text):
    return "'" + text.replace("'", "''") + "'"


def apply_one(env, name, file, text, may_drop):
    """The update and its line, in one transaction that also refuses to lose rows."""
    first = f"""set local standard_conforming_strings = on;
set local lock_timeout = '15s';
set local statement_timeout = '10min';
select pg_advisory_xact_lock({LOCK});
do $check$ begin
  if exists (select 1 from supabase_migrations.schema_migrations where name = {quoted(name)}) then
    raise exception 'it is there already: another run applied it';
  end if;
end $check$;
insert into supabase_migrations.schema_migrations (version, name, statements)
select greatest(to_char(clock_timestamp() at time zone 'utc', 'YYYYMMDDHH24MISS')::bigint, coalesce(max(version)::bigint, 0) + 1)::text,
  {quoted(name)}, array[{quoted(text)}] from supabase_migrations.schema_migrations;
select set_config('wameedh.counts', {COUNTS}, true);
"""
    last = f"""reset role;
do $check$
declare
  before int[] := string_to_array(current_setting('wameedh.counts'), ',')::int[];
  after int[] := string_to_array({COUNTS}, ',')::int[];
begin
  for i in 1 .. array_length(after, 1) loop
    if after[i] < before[i] then
      raise exception '% would go from % to %: undone', (array[{', '.join(map(quoted, COUNTED))}])[i], before[i], after[i];
    end if;
  end loop;
end $check$;
"""
    with tempfile.TemporaryDirectory() as d:
        a, b, c = Path(d, "history.sql"), Path(d, file.name), Path(d, "counts.sql")
        for p, s in ((a, first), (b, text), (c, "" if may_drop else last)):
            p.write_text(s, encoding="utf-8", newline="\n")
        r = psql(env, "--single-transaction", "-f", a, "-f", b, "-f", c, read_only=False)
    there = ask(env, f"select count(*) from supabase_migrations.schema_migrations where name = {quoted(name)}")[0][0] == "1"
    if r.returncode or not there:
        raise Stop(f"{file.name} failed, nothing of it stayed:\n{clean(r.stderr)}" if not there else clean(r.stderr))


# ---- What is said

def tell(**out):
    if path := os.environ.get("GITHUB_OUTPUT"):
        with open(path, "a", encoding="utf-8") as f:
            f.writelines(f"{k}={v}\n" for k, v in out.items())


def say(text):
    print(text, flush=True)
    if path := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(path, "a", encoding="utf-8") as f:
            f.write(text.replace("\n", "\n\n") + "\n\n")


def result(text):
    say(f"RESULT: {text}")


def after(words, flag):
    return words[words.index(flag) + 1] if flag in words else None


def numbers(c):
    return ", ".join(f"{t} {n}" for t, n in c.items())


def main(words):
    what = words[0] if words else ""
    tested = after(words, "--tested")
    if what == "check":
        all_ = files()
        touch = [f.name for f in all_.values() if read(f)[1]]
        if "-v" in words:
            for f in all_.values():
                for w in read(f)[1]:
                    print(f"{f.name}: {w}")
        print(f"{len(all_)} updates, every name once; {len(touch)} of them could change what is there already.")
        return
    if what not in ("look", "apply", "shape"):
        raise Stop(__doc__)
    env = connection()
    if what == "shape":
        print("\n".join("\t".join(r) for r in shape(env)))
        return
    all_ = files()
    missing = waiting(env, all_)
    texts = {f: read(f) for f in missing}
    before = counts(env)
    if what == "look" or not missing:
        for f in missing:
            say(f"{f.name}: " + ("deletes on purpose" if ON_PURPOSE.search(texts[f][0]) else
                                "could change what is there already: " + "; ".join(texts[f][1][:5]) if texts[f][1] else "only adds"))
        tell(waiting=len(missing))
        same = compare(env, tested) if tested and not missing else ""
        result((f"{len(missing)} wait" if missing else "nothing waits") + f". {numbers(before)}" + (f"; {same}" if same else ""))
        return
    meant = [f for f in missing if ON_PURPOSE.search(texts[f][0])]
    for n, f in all_.items():
        if f in missing:
            apply_one(env, n, f, texts[f][0], f in meant)
            say(f"applied {f.name}")
    now = counts(env)
    fewer = [f"{t} {before[t]} to {now[t]}" for t in COUNTED if now[t] < before[t]]
    if fewer and not meant:
        raise Stop("Rows were lost: " + ", ".join(fewer))
    same = compare(env, tested) if tested else "not compared"
    result(f"{len(missing)} applied; {numbers(now)}" + (f" (fewer, on purpose: {', '.join(fewer)})" if fewer else "") + f"; {same}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    try:
        main(sys.argv[1:])
    except Stop as e:
        result(f"STOPPED. {e}")
        sys.exit(1)
