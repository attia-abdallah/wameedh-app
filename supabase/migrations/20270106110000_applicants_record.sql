-- P2.02 and P2.03: whether applicants came to the workshops they were accepted to before.
-- A session counts once attendance was taken in it for their group (P2.08); whoever wasn't
-- marked there didn't come. Who was never told they were in isn't counted.
-- 'before' stays for the apps already installed.
create function app.came_before(who uuid, except_workshop uuid)
returns jsonb
language sql
stable
set search_path = ''
as $$
  select jsonb_agg(jsonb_build_object('name', b.name, 'year', extract(year from app.last_day(b.id))::int,
           'held', k.held, 'came', k.came, 'justified', k.justified) order by app.last_day(b.id) desc nulls last)
    from public.workshop_applications x
    join public.workshops b on b.id = x.workshop
    left join public.workshop_places l on l.application = x.id
    cross join lateral (
      select count(*) as held,
             count(*) filter (where m.status = 'present') as came,
             count(*) filter (where m.status = 'justified') as justified
        from public.workshop_sessions s
        left join public.workshop_attendance m on m.session = s.id and m.person = x.person
       where s.workshop = b.id
         and (m.person is not null or exists (
           select 1 from public.workshop_attendance o
             left join public.workshop_applications y on y.workshop = b.id and y.person = o.person
             left join public.workshop_places z on z.application = y.id
            where o.session = s.id and (l.grp is null or z.grp = l.grp)))) k
   where x.person = who and x.workshop <> except_workshop and x.status = 'accepted' and x.answered_at is not null
     and app.is_done(b.id)
$$;
revoke all on function app.came_before(uuid, uuid) from public, anon, authenticated;

do $change$
declare
  body text := pg_get_functiondef('public.workshop_applications_list(uuid)'::regprocedure);
  changed text;
begin
  changed := replace(body, '''before'', (', '''past'', app.came_before(a.person, a.workshop),
          ''before'', (');
  if changed = body then raise exception 'workshop_applications_list has changed'; end if;
  execute changed;
end;
$change$;
