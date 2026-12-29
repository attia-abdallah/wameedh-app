"""tools/db-update.py tried in a throwaway database, before it is trusted with the real one.

    python tools/db-update-tests.py            on this PC, on a server of its own (tools/db-tests.py)
    python tools/db-update-tests.py --here     on the one in WAMEEDH_TRY_DATABASE (GitHub, after the
                                               tests); it leaves its own updates in it
"""

import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
ROOT = Path(__file__).resolve().parent.parent
REAL = sorted((ROOT / "supabase" / "migrations").glob("*.sql"))
bad = []


def check(what, ok, said=""):
    print(("ok      " if ok else "NOT OK  ") + what, flush=True)
    if not ok:
        bad.append(what)
        print("   " + str(said).replace("\n", "\n   "))


def trials(url, tool):
    env = {**os.environ, "WAMEEDH_TRY_DATABASE": url, "WAMEEDH_PSQL": tool}
    env.pop("GITHUB_OUTPUT", None)
    env.pop("GITHUB_STEP_SUMMARY", None)
    folder = Path(tempfile.mkdtemp(prefix="updates-"))
    for f in REAL:
        shutil.copy(f, folder)
    env["WAMEEDH_MIGRATIONS"] = str(folder)

    def update(*words):
        r = subprocess.run([sys.executable, ROOT / "tools" / "db-update.py", *words], env=env,
                           capture_output=True, encoding="utf-8", errors="replace")
        return r.returncode, r.stdout + r.stderr

    def sql(text):
        r = subprocess.run([tool, "-XqAt", url, "-v", "ON_ERROR_STOP=1", "-c", text], capture_output=True, encoding="utf-8")
        if r.returncode:
            sys.exit(r.stderr)
        return r.stdout.strip()

    def put(name, text):
        (folder / name).write_text(text, encoding="utf-8", newline="\n")

    def history():
        return sql("select string_agg(name, ' ' order by version) from (select * from supabase_migrations.schema_migrations "
                   "order by version desc limit 3) x")

    def exists(table):
        return sql(f"select to_regclass('public.{table}') is not null") == "t"

    try:
        tested = folder.parent / (folder.name + ".txt")

        def same():
            tested.write_text(update("shape")[1], encoding="utf-8")

        same()
        n = sql("select count(*) from supabase_migrations.schema_migrations")
        code, said = update("look", "--tested", str(tested))
        check("nothing missing: look says so, and compares", code == 0 and "nothing waits" in said and "is the tested one" in said, said)
        code, said = update("apply", "--tested", str(tested))
        check("nothing missing: apply changes nothing", code == 0 and "nothing waits" in said
              and n == sql("select count(*) from supabase_migrations.schema_migrations"), said)

        put("20990101000000_try_one.sql", "-- it's one; 'quoted'\ncreate table public.try_one (id int primary key, t text default 'a;b');\n"
            "alter table public.try_one enable row level security;\n")
        put("20990102000000_try_two.sql", "insert into public.try_one (id) values (1), (2);\n"
            "create function public.try_two() returns int language sql set search_path = '' as $f$ select 2; $f$;\n")
        code, said = update("look")
        check("two missing: look lists both, by themselves, and writes nothing",
              code == 0 and "RESULT: 2 wait" in said and said.count("only adds") == 2 and not exists("try_one"), said)
        code, said = update("apply")
        check("two missing: both go in, in order", code == 0 and history().endswith("try_one try_two")
              and sql("select count(*) from public.try_one") == "2", said)
        check("the history keeps the file whole", sql("select statements[1] from supabase_migrations.schema_migrations where name = 'try_one'")
              == (folder / "20990101000000_try_one.sql").read_text(encoding="utf-8").strip())
        code, said = update("apply")
        check("running it twice changes nothing", code == 0 and "nothing waits" in said and history().endswith("try_one try_two"), said)

        code, said = update("look", "--tested", str(tested))
        check("a difference with the tested database fails", code == 1 and "public.try_two" in said.replace("function ", "") and "only on the real one" in said, said)
        same()

        put("20990103000000_try_good.sql", "create table public.try_good (id int);\n")
        put("20990104000000_try_half.sql", "create table public.try_half (id int);\ninsert into public.try_one (id) values (1);\n")
        put("20990105000000_try_later.sql", "create table public.try_later (id int);\n")
        code, said = update("apply")
        check("one fails halfway: nothing of it stays, the ones after it don't go", code == 1 and "try_half.sql failed" in said
              and exists("try_good") and not exists("try_half") and not exists("try_later") and history().endswith("try_two try_good"), said)
        (folder / "20990104000000_try_half.sql").unlink()
        code, said = update("apply")
        check("once mended, the rest goes in", code == 0 and exists("try_later"), said)

        put("20990106000000_try_data.sql", "do $$ begin perform 1; end $$;\ncreate table public.try_data (mail text not null check (mail = 'x'));\n"
            "insert into public.try_data values ('someone@example.org');\n")
        code, said = update("apply")
        check("an error shows nobody's data", code == 1 and "someone@" not in said and not exists("try_data"), said)

        # A file loses rows without looking as if it did: through a trigger.
        sql("insert into public.items (code, name, total) values ('99001', 'Try', 1)")
        before = sql("select count(*) from public.items")
        put("20990106000000_try_data.sql",
            "create function public.try_eats() returns trigger language plpgsql as $f$ begin delete from public.items where code = '99001'; return new; end $f$;\n"
            "create trigger try_eats after insert on public.try_one for each row execute function public.try_eats();\n"
            "insert into public.try_one (id) values (3);\n")
        code, said = update("apply")
        check("rows lost by mistake: undone, and it fails", code == 1 and "items would go from" in said
              and before == sql("select count(*) from public.items") and not history().endswith("try_data"), said)
        put("20990106000000_try_data.sql", "delete from public.items where code = '99001';\n")
        code, said = update("look")
        check("a deletion is said", code == 0 and "try_data.sql: could change what is there already: delete from public.items" in said, said)
        code, said = update("apply")
        check("one that doesn't say it is meant is undone", code == 1 and "items would go from" in said and before == sql("select count(*) from public.items"), said)
        put("20990106000000_try_data.sql", "-- Deletes on purpose: a try\ndelete from public.items where code = '99001';\n")
        code, said = update("apply")
        check("one that says it goes in by itself, and what is fewer is said", code == 0 and "fewer, on purpose" in said
              and int(before) - 1 == int(sql("select count(*) from public.items")), said)

        for text in ("commit;", "begin;\ncreate table public.x (id int);\nend;", "/* a /* b */ */ ROLLBACK ;"):
            put("20990107000000_try_ends.sql", text)
            code, said = update("check")
            check(f"a file with \"{text.split()[0]}\" is refused", code == 1 and "try_ends" in said, said)
        put("20990107000000_try_ends.sql", "select 1;")
        put("20990108000000_try_one.sql", "select 1;")
        code, said = update("check")
        check("two files with one name are refused", code == 1 and "same name, try_one" in said, said)
        code, said = update("apply")
        check("and nothing is applied then", code == 1 and history().endswith("try_later try_data"), said)
        for f in folder.glob("2099010[78]*"):
            f.unlink()

        for i in range(16):
            put(f"20990110{i:06}_try_many_{i}.sql", f"create table public.try_many_{i} (id int);\n")
        code, said = update("apply")
        check("more than 15 missing: nothing goes", code == 1 and "16 are missing" in said and not exists("try_many_0"), said)
        for f in folder.glob("*try_many*"):
            f.unlink()
        gone = folder / "20990105000000_try_later.sql"
        gone.unlink()
        put("20990109000000_try_new.sql", "create table public.try_new (id int);\n")
        code, said = update("apply")
        check("a name with no file: nothing goes", code == 1 and "no file here: try_later" in said and not exists("try_new"), said)

        del env["WAMEEDH_TRY_DATABASE"]
        code, said = update("look")
        check("without the password it says where it goes", code == 1 and "says where abdallah pastes it" in said, said)
        env["WAMEEDH_TRY_DATABASE"] = "postgresql://postgres:pw@db.example.org:5432/postgres"
        code, said = update("look")
        check("another machine isn't a throwaway database", code == 1 and "only for a throwaway" in said and "pw@" not in said, said)
    finally:
        shutil.rmtree(folder, ignore_errors=True)
        Path(str(folder) + ".txt").unlink(missing_ok=True)


def on_this_pc():
    spec = importlib.util.spec_from_file_location("db_tests", ROOT / "tools" / "db-tests.py")
    db = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(db)
    db.extensions()
    empty = db.empty_server()
    here = Path(tempfile.mkdtemp(prefix="run-", dir=db.HOME))
    data, port = here / "data", db.free_port()
    try:
        shutil.copytree(empty, data)
        db.start(data, port)
        names = ", ".join(f"('{f.name[:14]}', '{f.stem[15:]}')" for f in REAL)
        db.must(db.run("psql", "-X", "-q", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "-d", "wameedh",
                       *[x for f in REAL for x in ("-f", f)], "-c",
                       "create schema supabase_migrations; create table supabase_migrations.schema_migrations (version text primary key, "
                       "statements text[], name text, created_by text, idempotency_key text unique, rollback text[]); "
                       f"insert into supabase_migrations.schema_migrations (version, name) values {names}"), "A migration")
        trials(f"postgresql://postgres:none@127.0.0.1:{port}/wameedh", str(db.PG / "bin" / "psql"))
    finally:
        db.stop(data)
        shutil.rmtree(here, ignore_errors=True)


if "--here" in sys.argv:
    trials(os.environ["WAMEEDH_TRY_DATABASE"], shutil.which("psql"))
else:
    on_this_pc()
print(f"{len(bad)} not as expected" if bad else "All as expected")
sys.exit(1 if bad else 0)
