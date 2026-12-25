"""Several people changing the same stock at once, in a throwaway database (tools/db-tests.py says
what it needs). The tests in supabase/tests run one session at a time and can't show this.

    python tools/db-races.py
    python tools/db-races.py --unlocked    the same without the lock on the items: must fail

What must hold: never more out than there are, whatever happens together, and no deadlock.
"""

import importlib.util
import random
import re
import shutil
import sys
import tempfile
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("db_tests", HERE / "db-tests.py")
db = importlib.util.module_from_spec(spec)
spec.loader.exec_module(db)

ME = "00000000-0000-7000-8000-000000009901"
ITEMS = [f"00000000-0000-7000-8000-0000000099a{n}" for n in range(1, 5)]
AS_ME = f"""set role authenticated; set request.jwt.claims = '{{"sub": "{ME}", "role": "authenticated"}}';"""
SEED = f"""
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('{ME}', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'races@example.com', '', now(), '{{"full_name": "Races"}}');
insert into public.person_powers (person, power, can_view, can_edit) values ('{ME}', 'inventory', true, true), ('{ME}', 'pardon_loan', true, true);
insert into public.item_categories (code, name) values ('RAA', 'Race a'), ('RAB', 'Race b');
insert into public.items (id, code, name, total, category) values
""" + ",\n".join(f"('{i}', 'RACE-{n}', 'Race {n}', 5, (select id from public.item_categories where code = 'RAA'))" for n, i in enumerate(ITEMS)) + ";"
WELL = """select jsonb_agg(jsonb_build_array(i.code, i.total, app.is_out(i.id))) from public.items i
 where i.code like 'RACE-%' and (i.total < app.is_out(i.id) or i.total < 0);"""


def main():
    db.extensions()
    empty = db.empty_server()
    here = Path(tempfile.mkdtemp(prefix="race-", dir=db.HOME))
    data, port = here / "data", db.free_port()
    psql = ["psql", "-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1", "-p", port, "-U", "postgres", "-d", "wameedh"]

    def sql(text):
        r = db.run(*psql, "-c", text)
        return r.stdout.strip(), r.stderr.strip()

    def sure(text):
        out, err = sql(text)
        if err:
            sys.exit(err)
        return out

    def call(text, hold=0):
        """One press, whose transaction stays open a moment so that the others meet it."""
        out, err = sql(f"{AS_ME} begin; {text} select pg_sleep({hold}); commit;")
        return next((x for x in out.splitlines() if x and x != "SET"), ""), err

    def lines(some):
        return "'[" + ", ".join(f'{{"item": "{i}", "n": {n}}}' for i, n in some) + "]'::jsonb"

    def lend(some, hold=0):
        move = uuid.uuid4()
        out, err = call(f"""select public.loan_lend('{move}', '{{"name": "Racer {random.randint(1, 3)}"}}', {lines(some)}, null, null, null, null);""", hold)
        got = re.search(r'"loan": "([^"]+)"', out)
        return move, got and got[1], out, err

    def add_file(file, some, hold=0):
        """A stock sheet that adds to what is there (P9.10)."""
        return call(f"select public.stock_file_add('{file}', 'race.csv', {lines(some)}, '[]', 0);", hold)

    wrong = []

    def check(what, ok, more=""):
        print(("ok      " if ok else "NOT OK  ") + what + ("" if ok else f"  {str(more)[:300]}"), flush=True)
        if not ok:
            wrong.append(what)

    try:
        shutil.copytree(empty, data)
        db.start(data, port)
        files = [x for m in sorted((db.ROOT / "supabase" / "migrations").glob("*.sql")) for x in ("-f", m)]
        db.must(db.run(*psql, *files), "A migration")
        sure(SEED)
        if "--unlocked" in sys.argv:
            sure("create or replace function app.lock_items(ids uuid[]) returns void language sql as $$ select $$;")
        a, b = ITEMS[0], ITEMS[1]

        with ThreadPoolExecutor(8) as pool:
            # Five in the cabinet, eight people ask for three at once.
            got = list(pool.map(lambda _: lend([(a, 3)], 0.2), range(8)))
            check("eight lend three of five at once: one gets them", sum(bool(g[1]) for g in got) == 1, got)
            check("the others hear that two are left", sum('"short"' in g[2] and '"n": 2' in g[2] for g in got) == 7, got)
            loan = next(g[1] for g in got if g[1])

            # The same press sent twice at once.
            move = uuid.uuid4()
            again = f"""select public.loan_lend('{move}', '{{"name": "Twice"}}', {lines([(b, 1)])}, null, null, null, null);"""
            got = list(pool.map(lambda _: call(again, 0.2), range(2)))
            check("the same press twice at once lends once", got[0][0] == got[1][0] and sure(f"select app.is_out('{b}')") == "1", got)

            # Three taken back, written off, counted down and pardoned while they are lent.
            def back(_):
                return call(f"select public.loan_take_back('{uuid.uuid4()}', '{loan}', {lines([(a, 3)])}, null);", 0.2)
            got = list(pool.map(back, range(4)))
            check("four take the same three back at once: once", sum('"loan"' in g[0] for g in got) == 1 and sure(f"select app.is_out('{a}')") == "0", got)

            jobs = [lambda: lend([(a, 4)], 0.2), lambda: call(f"select public.item_write_off('{a}', 4, 'broken');", 0.2)]
            for order in (jobs, jobs[::-1]):
                sure(f"update public.items set total = 5 where id = '{a}'; update public.loan_items set back = lent where item = '{a}'")
                list(pool.map(lambda f: f(), order))
                check("lending four and writing off four of five: only one does", sure(WELL) == "", sure(WELL))

            # A take back of five corrected to two, by three people at once, and against a loan of four.
            sure(f"update public.items set total = 5 where id = '{a}'; update public.loan_items set back = lent where item = '{a}'")
            loan, took = lend([(a, 5)])[1], uuid.uuid4()
            call(f"select public.loan_take_back('{took}', '{loan}', {lines([(a, 5)])}, null);")

            def correct(_=0):
                return call(f"select public.loan_correct('{uuid.uuid4()}', '{took}', {lines([(a, 2)])});", 0.2)
            got = list(pool.map(correct, range(3)))
            check("three correct the same take back at once: once", sum('"loan"' in g[0] for g in got) == 1 and sure(f"select app.is_out('{a}')") == "3", got)
            jobs = [lambda: lend([(a, 4)], 0.2), correct]
            for order in (jobs, jobs[::-1]):
                sure(f"update public.loan_items set back = lent where item = '{a}'")
                loan, took = lend([(a, 5)])[1], uuid.uuid4()
                call(f"select public.loan_take_back('{took}', '{loan}', {lines([(a, 5)])}, null);")
                list(pool.map(lambda f: f(), order))
                left = sure(f"select app.is_out('{a}')")
                check("lending four and correcting three of five: only one does", left in ("3", "4"), left)

            count = f"select public.item_save('{a}', 'Race 0', null, 'RACE-0', 1, null, '[]');"
            jobs = [lambda: lend([(a, 4)], 0.2), lambda: call(count, 0.2)]
            for order in (jobs, jobs[::-1]):
                sure(f"update public.items set total = 5 where id = '{a}'; update public.loan_items set back = lent where item = '{a}'")
                list(pool.map(lambda f: f(), order))
                check("lending four and counting one of five: only one does", sure(WELL) == "", sure(WELL))
            for first in (0, 1):
                gone = sure("insert into public.items (code, name, total) values ('GONE-" + str(first) + "', 'Gone " + str(first) + "', 5) returning id")
                jobs = [lambda: lend([(gone, 1)], 0.2), lambda: call(f"select public.item_remove('{gone}');", 0.2)]
                list(pool.map(lambda f: f(), jobs[::-1] if first else jobs))
                left = sure(f"select (removed_at is not null)::int + (app.is_out(id) > 0)::int from public.items where id = '{gone}'")
                check("lending and removing an item: only one does", left == "1", left)

            # Everything at once on the same items, in every order.
            file = uuid.uuid4()
            before = sure(f"select total from public.items where id = '{ITEMS[0]}'")
            list(pool.map(lambda _: add_file(file, [(ITEMS[0], 2)], 0.1), range(6)))
            now = sure(f"select total from public.items where id = '{ITEMS[0]}'")
            check("the same sheet added six times at once adds once", int(now) == int(before) + 2, (before, now))
            list(pool.map(lambda _: call(f"select public.stock_file_undo('{file}');", 0.1), range(6)))
            now = sure(f"select total from public.items where id = '{ITEMS[0]}'")
            check("undone six times at once, it is taken back once", now == before, (before, now))
            sure(f"update public.items set total = 5 where code like 'RACE-%'; update public.loan_items set back = lent")
            since = sure("select clock_timestamp()")
            moves = []
            files = []
            errors = []

            def anything(n):
                r = random.Random(n)
                some = [(i, r.randint(1, 3)) for i in r.sample(ITEMS, r.randint(1, 4))]
                kind = r.choice(["lend", "lend", "back", "pardon", "undo", "correct", "off", "save", "merge", "read", "file", "fileback"])
                open_loans = [m for m in moves if m[1]]
                if kind == "lend" or (kind in ("back", "pardon", "undo") and not open_loans):
                    m = lend(some)
                    moves.append(m)
                    err = m[3]
                elif kind in ("back", "pardon"):
                    m = r.choice(open_loans)
                    move, name = uuid.uuid4(), "loan_take_back" if kind == "back" else "loan_pardon"
                    held = sure(f"select string_agg(item || ' ' || (lent - back), ',' order by random()) from public.loan_items where loan = '{m[1]}' and back < lent")
                    if not held:
                        return
                    err = call(f"select public.{name}('{move}', '{m[1]}', {lines([x.split() for x in held.split(',')])}, null);")[1]
                    moves.append((move, None))
                elif kind == "undo":
                    err = call(f"select public.loan_undo('{r.choice(moves)[0]}');")[1]
                elif kind == "correct":
                    took = sure("select e.move || ' ' || e.item from public.item_events e, app.back_counts(e.move) c"
                                " where e.kind = 'back' and e.move is not null and c.item = e.item and c.now > 0 order by random() limit 1")
                    if not took:
                        return
                    of, item = took.split()
                    err = call(f"select public.loan_correct('{uuid.uuid4()}', '{of}', {lines([(item, 0)])});")[1]
                elif kind == "off":
                    err = call(f"select public.item_write_off('{some[0][0]}', 1, 'broken');")[1]
                elif kind == "save":
                    n = ITEMS.index(some[0][0])
                    err = call(f"select public.item_save('{some[0][0]}', 'Race {n}', null, 'RACE-{n}', {r.randint(1, 8)}, null, '[]');")[1]
                elif kind == "merge":
                    one, two = r.sample(["RAA", "RAB"], 2)
                    err = call(f"select public.item_category_merge(a.id, b.id) from public.item_categories a, public.item_categories b where a.code = '{one}' and b.code = '{two}';")[1]
                elif kind == "file":
                    files.append(uuid.uuid4())
                    err = add_file(files[-1], some)[1]
                elif kind == "fileback":
                    if not files:
                        return
                    err = call(f"select public.stock_file_undo('{r.choice(files)}');")[1]
                else:
                    err = call("select public.logistics_loans(), public.loans_history();")[1]
                if err:
                    errors.append(err.splitlines()[0])

            # A merge removes a category: keep both there.
            sure("create function app.keep_race() returns trigger language plpgsql as $$ begin if old.code like 'RA_' then return null; end if; return old; end $$; "
                 "create trigger keep_race before delete on public.item_categories for each row execute function app.keep_race();"
                 "grant select on public.item_categories to authenticated; create policy race on public.item_categories for select to authenticated using (true);")
            list(pool.map(anything, range(400)))
        check("400 at once: never more out than there are", sure(WELL) == "", sure(WELL))
        # What an Undo or a write-off is told when it comes too late is an answer, not a problem.
        fine = ("Nothing to undo", "Some came back already", "not in the cabinet any more", "No such loan", "No such file", "Only what is in the cabinet", "Fewer than were marked", "It was corrected since", "They are not there any more")
        odd = [e for e in errors if not any(f in e for f in fine)]
        check(f"no deadlock among them ({len(errors)} refused, {len(moves)} loans and returns)", not odd, sorted(set(odd)))
        off = sure(f"""select jsonb_agg(jsonb_build_array(i.code, app.is_out(i.id), e.n)) from public.items i,
          lateral (select coalesce(sum(case when kind in ('lent', 'corrected') then n else -n end), 0) as n from public.item_events
                    where item = i.id and kind in ('lent', 'corrected', 'back', 'pardoned') and at > '{since}') e
          where i.code like 'RACE-%' and e.n <> app.is_out(i.id);""")
        check("the history says what is out", off == "", off)
    finally:
        db.stop(data)
        shutil.rmtree(here, ignore_errors=True)
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
