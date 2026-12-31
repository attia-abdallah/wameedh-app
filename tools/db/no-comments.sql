-- The real database's older functions went in without their comments. tools/db-tests.py runs this
-- before each newer update, so one that looks for a comment to change a function fails here first
-- (31 Dec 2026: suspended_withdraws stopped on the real database for that).
do $strip$
declare
  f record;
begin
  for f in select p.oid from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where n.nspname in ('public', 'app') and p.prokind = 'f' and p.prosrc ~ '(?n)^\s*--'
              and not exists (select 1 from pg_depend d where d.objid = p.oid and d.deptype = 'e') loop
    execute regexp_replace(pg_get_functiondef(f.oid), '(?n)^[ \t]*--.*\n', '', 'g');
  end loop;
end;
$strip$;
