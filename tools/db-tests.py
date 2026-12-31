"""Run the migrations and the database tests on this PC, in a throwaway database.

    python tools/db-tests.py              every test
    python tools/db-tests.py media 72     only the test files whose name has "media" or "72"
    python tools/db-tests.py --live       no test: a short query for the real database, that names
                                          the groups (functions, columns, policies...) that aren't
                                          what these migrations make (no row: all are equal). The
                                          backup of tools/db-update.py, which compares by itself.
    python tools/db-tests.py --live columns "function app.a"    the same, naming what differs in them

It needs one folder, made once (abdallah said yes, 23 Dec 2026): C:/Users/<you>/wameedh-database,
or the folder in WAMEEDH_DATABASE, with postgres/ (PostgreSQL 17, the portable zip of
github.com/theseus-rs/postgresql-binaries) and pgtap/ (github.com/theory/pgtap 1.3.4), both
unzipped. Nothing is installed; deleting the folder removes it all.

Each run has a server of its own, on a free port of this PC only, and deletes it at the end,
so several sessions can run it at once. The online tests stay the last word: they run on
Supabase's own image, this on a copy of what we use of it (tools/db/supabase.sql).
"""

import hashlib
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
ROOT = Path(__file__).resolve().parent.parent
HOME = Path(os.environ.get("WAMEEDH_DATABASE", Path.home() / "wameedh-database"))
STUB = ROOT / "tools" / "db" / "supabase.sql"
BARE = ROOT / "tools" / "db" / "no-comments.sql"
CRON = {
    "pg_cron.control": "comment = 'Stand-in: keeps the jobs, runs none'\n"
    "default_version = '1.0'\nrelocatable = false\nsuperuser = false\n",
    "pg_cron--1.0.sql": "create schema cron;\n"
    "create table cron.job (jobid bigserial primary key, schedule text, command text, jobname text unique);\n"
    "create function cron.schedule(job_name text, schedule text, command text) returns bigint language sql as\n"
    "$$ insert into cron.job (jobname, schedule, command) values ($1, $2, $3)\n"
    "   on conflict (jobname) do update set schedule = excluded.schedule, command = excluded.command returning jobid $$;\n",
}


def only(folder, what):
    found = [p for p in sorted(folder.glob("*")) if p.is_dir()] if folder.is_dir() else []
    if not found:
        sys.exit(f"{what} isn't in {folder}. The top of tools/db-tests.py says what goes there.")
    return found[-1]


PG = only(HOME / "postgres", "PostgreSQL")
ENV = {**os.environ, "PGCLIENTENCODING": "UTF8", "PGCONNECT_TIMEOUT": "10"}


def run(tool, *args, **more):
    return subprocess.run(
        [str(PG / "bin" / tool), *map(str, args)],
        env=ENV, capture_output=True, encoding="utf-8", errors="replace", **more,
    )


def must(result, doing):
    if result.returncode:
        sys.exit(f"{doing} failed:\n{result.stdout[-1500:]}{result.stderr[-3000:]}")


def quiet(tool, *args):
    """For pg_ctl: the server it starts would keep our pipes open."""
    return subprocess.run([str(PG / "bin" / tool), *map(str, args)], env=ENV,
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode


def extensions():
    """pgTAP, and a stand-in for pg_cron, where PostgreSQL looks for them."""
    to = PG / "share" / "extension"
    src = only(HOME / "pgtap", "pgTAP")
    sql = (src / "sql" / "pgtap.sql.in").read_text(encoding="utf-8")
    for was, now in (("MODULE_PATHNAME", "$libdir/pgtap"), ("__OS__", "win32"), ("__VERSION__", "1.3")):
        sql = sql.replace(was, now)
    files = {"pgtap--1.3.4.sql": sql, "pgtap.control": (src / "pgtap.control").read_text(encoding="utf-8"), **CRON}
    for name, text in files.items():
        if not (to / name).is_file() or (to / name).read_text(encoding="utf-8") != text:
            (to / name).write_text(text, encoding="utf-8", newline="\n")


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def start(data, port):
    if quiet("pg_ctl", "-D", data, "-l", data / "log.txt", "-w", "-t", "60", "-o", f"-p {port}", "start"):
        sys.exit("The server didn't start:\n" + (data / "log.txt").read_text(errors="replace")[-2000:])


def stop(data):
    quiet("pg_ctl", "-D", data, "-m", "immediate", "-w", "stop")


def empty_server():
    """A server with only what Supabase puts there, made once and copied for each run."""
    mark = hashlib.sha256(STUB.read_bytes() + Path(__file__).read_bytes()).hexdigest()[:12]
    ready = HOME / f"empty-{mark}"
    if ready.is_dir():
        return ready
    making = Path(tempfile.mkdtemp(prefix="making-", dir=HOME))
    data = making / "data"
    must(run("initdb", "-D", data, "-U", "supabase_admin", "-A", "trust", "-E", "UTF8", "--no-sync",
             "--locale=C", "--locale-provider=icu", "--icu-locale=en-US"), "initdb")
    with open(data / "postgresql.conf", "a", encoding="utf-8") as conf:
        conf.write("\nlisten_addresses = '127.0.0.1'\nfsync = off\nsynchronous_commit = off\n"
                   "full_page_writes = off\nmax_connections = 40\nshared_buffers = 128MB\nautovacuum = off\n")
    port = free_port()
    start(data, port)
    made = run("psql", "-X", "-q", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1", "-p", port,
               "-U", "supabase_admin", "-d", "postgres", "-f", STUB)
    quiet("pg_ctl", "-D", data, "-m", "fast", "-w", "stop")
    must(made, "tools/db/supabase.sql")
    try:
        data.rename(ready)
    except OSError:  # another session made it first
        pass
    shutil.rmtree(making, ignore_errors=True)
    return ready


def one_test(file, port, database):
    began = time.time()
    r = run("psql", "-X", "-q", "-A", "-t", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "-d", database, "-f", file)
    plan = re.search(r"^1\.\.(\d+)", r.stdout, re.M)
    passed = len(re.findall(r"^ok ", r.stdout, re.M))
    wrong = re.findall(r"^not ok .*(?:\n#.*)*", r.stdout, re.M)
    # After an error, the rest of the file only says that the transaction is over.
    errors = [re.sub(r"^psql:.*?([^/]+\.sql):", r"\1 line ", x) for x in r.stderr.splitlines()
              if ("ERROR" in x or "FATAL" in x) and "current transaction is aborted" not in x]
    # GitHub's reader (prove) takes any line that starts with "ok" for one more test.
    bare = len(re.findall(r"^(?:not )?ok$", r.stdout, re.M))
    if bare:
        wrong.append(f'{bare} line(s) say only "ok": a query prints it; ask with "do" or "perform" instead of "select".')
    if not plan:
        wrong.append("It has no plan: it stopped before its first test.")
    elif passed + len([w for w in wrong if w.startswith("not ok")]) != int(plan[1]):
        wrong.append(f"Planned {plan[1]} tests, ran {passed + len(wrong)}.")
    return file, passed, wrong + errors, time.time() - began


# A group: "function app.a" (its schema and first letter), "columns", "policies" and so on.
SHAPE = (ROOT / "tools" / "db" / "shape.sql").read_text(encoding="utf-8")
SHAPE = re.sub(r"^--.*\n", "", SHAPE, flags=re.M)
GROUPS = f"""select grp as name, left(md5(string_agg(name || '=' || body, '|' order by name collate "C")), 10) as body
 from ({SHAPE}) x group by grp"""


def live_query(port, groups):
    """What the migrations make, as a query to run on the real database: a line for each group
    that differs, or for each thing of `groups` that does."""
    these = f"select name, body from ({SHAPE}) x where grp in ({', '.join(repr(g) for g in groups)})" if groups else GROUPS
    r = run("psql", "-X", "-q", "-A", "-t", "-F", "=", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "-d", "wameedh",
            "-c", f"select name, body from ({these}) x order by 1")
    must(r, "The comparison")
    made = "|".join(line for line in r.stdout.splitlines() if line)
    print(f"with made as (select split_part(x, '=', 1) as name, split_part(x, '=', 2) as body from unnest(string_to_array('{made}', '|')) x),\n"
          f"live as ({these})\n"
          "select name, case when l.name is null then 'missing on the real one' when m.name is null then 'only on the real one' "
          "else 'different' end as what\nfrom made m full join live l using (name) where l.body is distinct from m.body order by 1;")


def main():
    words = sys.argv[1:]
    live = "--live" in words
    groups = [w for w in words if w != "--live"] if live else []
    if live:
        words = []
    tests = sorted((ROOT / "supabase" / "tests").glob("*.sql"))
    tests = [t for t in tests if not words or any(w in t.name for w in words)]
    if not tests:
        sys.exit("No test file has that in its name.")
    migrations = sorted((ROOT / "supabase" / "migrations").glob("*.sql"))
    began = time.time()
    extensions()
    empty = empty_server()
    here = Path(tempfile.mkdtemp(prefix="run-", dir=HOME))
    data, port = here / "data", free_port()
    try:
        shutil.copytree(empty, data)
        start(data, port)
        # From this one on, each meets functions without comments, as on the real database.
        files = [x for m in migrations for x in ((("-f", BARE) if m.name >= "20270205240000" and not live else ()) + ("-f", m))]
        must(run("psql", "-X", "-q", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1", "-p", port,
                 "-U", "postgres", "-d", "wameedh", *files), "A migration")
        print(f"{'-- ' if live else ''}{len(migrations)} migrations applied, {time.time() - began:.0f} s", flush=True)
        if live:
            return live_query(port, groups)
        workers = min(len(tests), max(2, (os.cpu_count() or 4) - 2))
        for n in range(workers):
            must(run("createdb", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "-T", "wameedh", f"t{n}"), "createdb")
        # Each database runs one file at a time; a file undoes all it did.
        idle = list(range(workers))

        def next_one(file):
            n = idle.pop()
            try:
                return one_test(file, port, f"t{n}")
            finally:
                idle.append(n)

        with ThreadPoolExecutor(workers) as pool:
            results = list(pool.map(next_one, tests))
    finally:
        stop(data)
        shutil.rmtree(here, ignore_errors=True)
    bad = [r for r in results if r[2]]
    for file, _, wrong, _ in bad:
        print(f"\n{file.name}")
        for w in wrong:
            print("  " + w.replace("\n", "\n  "))
    print(f"\n{len(tests)} files, {sum(r[1] for r in results)} tests passed, {len(bad)} files with a problem, "
          f"{time.time() - began:.0f} s")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
