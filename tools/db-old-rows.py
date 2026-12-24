"""Run a migration over rows written before it, in a throwaway database (tools/db-tests.py says
what it needs). The tests in supabase/tests start from an empty database and can't show this.

    python tools/db-old-rows.py

For each tools/db/old-rows/<migration>.before.sql: the migrations before it, those rows, the
migration and the later ones, then the checks of <migration>.after.sql.
"""

import importlib.util
import shutil
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("db_tests", HERE / "db-tests.py")
db = importlib.util.module_from_spec(spec)
spec.loader.exec_module(db)


def main():
    db.extensions()
    empty = db.empty_server()
    here = Path(tempfile.mkdtemp(prefix="old-", dir=db.HOME))
    data, port = here / "data", db.free_port()
    migrations = sorted((db.ROOT / "supabase" / "migrations").glob("*.sql"))
    bad = 0
    try:
        shutil.copytree(empty, data)
        db.start(data, port)
        for before in sorted((HERE / "db" / "old-rows").glob("*.before.sql")):
            name = before.name.removesuffix(".before.sql")
            db.must(db.run("createdb", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "-T", "wameedh", "old"), "createdb")
            at = [m.stem for m in migrations].index(name)
            files = [x for f in [*migrations[:at], before, *migrations[at:]] for x in ("-f", f)]
            db.must(db.run("psql", "-X", "-q", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1", "-p", port,
                           "-U", "postgres", "-d", "old", *files), name)
            _, passed, wrong, _ = db.one_test(before.with_name(name + ".after.sql"), port, "old")
            print(f"{name}: {passed} checks passed", *wrong, sep="\n  ")
            bad += bool(wrong)
            db.must(db.run("dropdb", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "old"), "dropdb")
    finally:
        db.stop(data)
        shutil.rmtree(here, ignore_errors=True)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
