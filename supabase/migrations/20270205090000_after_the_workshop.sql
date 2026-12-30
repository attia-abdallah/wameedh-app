-- P1.03, P1.05, P1.06 What was drawn and waited for check-in, the results and the certificates:
-- * a past ticket says how many sessions the person came to, and if there is a certificate;
-- * a decline says how many seats there were for how many applications, when the seats show;
-- * the week and the month say "you're in" on the sessions of a workshop that accepted them;
-- * a past workshop's page says how many people came. Left out when nobody was checked in.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('app.workshop_items(uuid,date,date)'::regprocedure, 'when not x.open then ''closed''',
      'when exists (select 1 from public.workshop_applications y where y.workshop = x.workshop and y.person = me'
      || ' and y.status = ''accepted'' and y.answered_at is not null) then ''in''' || E'\n            ' || 'when not x.open then ''closed'''),
    ('public.my_tickets()'::regprocedure, '''place'', app.own_place(a.id),',
      '''place'', app.own_place(a.id),' || E'\n      '
      || '''came'', (select nullif(count(*), 0) from public.workshop_attendance x join public.workshop_sessions y on y.id = x.session'
      || ' where y.workshop = w.id and x.person = me and x.status = ''present''),' || E'\n      '
      || '''certificate'', case when exists (select 1 from public.certificates c'
      || ' where c.workshop = w.id and c.person = me and c.state = ''confirmed'') then true end,'),
    ('public.my_application(uuid)'::regprocedure, '''open'', app.workshop_open(w),',
      '''seats'', case when a.status = ''declined'' and not held and w.seats_public then w.seats end,' || E'\n    '
      || '''applications'', case when a.status = ''declined'' and not held and w.seats_public then ('
      || 'select count(*) from public.workshop_applications o where o.workshop = w.id and o.status <> ''withdrawn'') end,' || E'\n    '
      || '''open'', app.workshop_open(w),'),
    ('public.workshop_page(text)'::regprocedure, '''today'', today,',
      '''today'', today,' || E'\n    '
      || '''came'', case when last_day < today then (select nullif(count(distinct x.person), 0)'
      || ' from public.workshop_attendance x join public.workshop_sessions y on y.id = x.session'
      || ' where y.workshop = w.id and x.status = ''present'') end,')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
