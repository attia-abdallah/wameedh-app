-- P1.02 (53:1995, 53:2039): workshops are found by who teaches them too, as the page shows them
-- (P1.03), and a past one says how many people came ("Past, 21 attended").
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('concat_ws('' '', w.name, w.summary, w.default_room, d.said)',
      'concat_ws('' '', w.name, w.summary, w.default_room, d.said, app.instructor_names(w.id)::text)'),
    ('''past'', k.past, ''status'', k.status',
      '''past'', k.past, ''status'', k.status, ''came'', case when k.past then ('
      || 'select nullif(count(distinct x.person), 0) from public.workshop_attendance x'
      || ' join public.workshop_sessions y on y.id = x.session'
      || ' where y.workshop = k.id and x.status = ''present'') end')) v (old, new)
  loop
    was := pg_get_functiondef('public.search_workshops(text, text, boolean)'::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception 'search_workshops is not the one expected'; end if;
    execute now_is;
  end loop;
end;
$do$;
