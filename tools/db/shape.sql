-- What the migrations make, one line for each thing: its group, its name, a mark of what it is.
-- Two databases with the same lines are the same. Used by tools/db-tests.py --live and
-- tools/db-update.py. A function's comments and spacing don't count: some went in without them.
-- The order inside a list of allowed words doesn't: updates went in out of file order once.
-- service_role's rights don't: Supabase's test image gives it more than the real one.
-- No semicolon at the end: it is read inside other queries.
select grp, name, left(md5(coalesce(what, '')), 10) as body from (
  select 'function ' || n.nspname || '.' || left(p.proname, 1) as grp,
    'function ' || n.nspname || '.' || p.proname || '(' || pg_get_function_identity_arguments(p.oid) || ')' as name,
    concat_ws('~', regexp_replace(regexp_replace(p.prosrc, '--[^\n\r]*', '', 'g'), '\s+', '', 'g'),
      p.prosecdef, p.provolatile, p.proconfig::text, pg_get_function_result(p.oid),
      has_function_privilege('anon', p.oid, 'execute'), has_function_privilege('authenticated', p.oid, 'execute')) as what
  from pg_proc p join pg_namespace n on n.oid = p.pronamespace
  where n.nspname in ('public', 'app')
    and not exists (select 1 from pg_depend d where d.objid = p.oid and d.deptype = 'e')
  union all
  select 'tables', 'table ' || c.oid::regclass,
    concat_ws('~', c.relkind, c.relrowsecurity, c.relforcerowsecurity,
      case when c.relkind in ('v', 'm') then pg_get_viewdef(c.oid) end,
      (select string_agg(r || ' ' || p || ' ' || has_table_privilege(r, c.oid, p), ',' order by r, p)
       from unnest(array['anon', 'authenticated']) r, unnest(array['select', 'insert', 'update', 'delete']) p))
  from pg_class c join pg_namespace n on n.oid = c.relnamespace
  where n.nspname in ('public', 'app') and c.relkind in ('r', 'p', 'v', 'm')
  union all
  select 'columns', 'column ' || c.oid::regclass || '.' || a.attname,
    concat_ws('~', format_type(a.atttypid, a.atttypmod), a.attnotnull, a.attidentity, a.attgenerated,
      pg_get_expr(d.adbin, d.adrelid),
      (select string_agg(r || ' ' || p || ' ' || has_column_privilege(r, c.oid, a.attnum, p), ',' order by r, p)
       from unnest(array['anon', 'authenticated']) r, unnest(array['select', 'insert', 'update']) p))
  from pg_class c join pg_namespace n on n.oid = c.relnamespace
  join pg_attribute a on a.attrelid = c.oid and a.attnum > 0 and not a.attisdropped
  left join pg_attrdef d on d.adrelid = c.oid and d.adnum = a.attnum
  where n.nspname in ('public', 'app') and c.relkind in ('r', 'p', 'v', 'm')
  union all
  select 'constraints', 'constraint ' || k.conrelid::regclass || '.' || k.conname,
    k.convalidated || case when pg_get_constraintdef(k.oid) like '%ANY (ARRAY[%'
      then (select string_agg(x, ',' order by x) from regexp_split_to_table(pg_get_constraintdef(k.oid), ',\s*|[][()]') x)
      else pg_get_constraintdef(k.oid) end
  from pg_constraint k join pg_class c on c.oid = k.conrelid join pg_namespace n on n.oid = c.relnamespace
  where n.nspname in ('public', 'app')
  union all
  select 'indexes', 'index ' || i.indexrelid::regclass, pg_get_indexdef(i.indexrelid) || i.indisvalid
  from pg_index i join pg_class c on c.oid = i.indrelid join pg_namespace n on n.oid = c.relnamespace
  where n.nspname in ('public', 'app')
  union all
  select 'policies', 'policy ' || schemaname || '.' || tablename || '.' || policyname,
    concat_ws('~', permissive, roles::text, cmd, qual, with_check)
  from pg_policies where schemaname in ('public', 'app')
  union all
  select 'triggers', 'trigger ' || t.tgrelid::regclass || '.' || t.tgname, pg_get_triggerdef(t.oid) || t.tgenabled::text
  from pg_trigger t join pg_class c on c.oid = t.tgrelid join pg_namespace n on n.oid = c.relnamespace
  join pg_proc p on p.oid = t.tgfoid join pg_namespace f on f.oid = p.pronamespace
  where not t.tgisinternal and (n.nspname in ('public', 'app') or f.nspname in ('public', 'app'))
  union all
  select 'types', 'type ' || t.oid::regtype,
    concat_ws('~', t.typtype, (select string_agg(e.enumlabel, ',' order by e.enumsortorder) from pg_enum e where e.enumtypid = t.oid))
  from pg_type t join pg_namespace n on n.oid = t.typnamespace
  where n.nspname in ('public', 'app') and t.typtype in ('e', 'd')
    and not exists (select 1 from pg_depend d where d.objid = t.oid and d.deptype = 'e')
  union all
  select 'scheduled jobs', 'scheduled job ' || jobname, schedule || '~' || regexp_replace(command, '\s+', '', 'g') from cron.job
) x
