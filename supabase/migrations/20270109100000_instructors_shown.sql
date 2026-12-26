-- Instructors where people look for them (P1.03 55:1796, P2.05 769:792203): on the workshop's
-- page, whoever teaches it; under each group, its own instructors. They come from the workshop
-- team (P2.13), so there is one place to say it. A workshop's management counts both (78:203).

-- Their names, the lead first. With a group: that group's instructors, and those who take
-- every group (none chosen is all of them). Without: teachers of sessions too.
create function app.instructor_names(w uuid, grp uuid default null)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(p.full_name order by m.lead desc, m.added_at, lower(p.full_name))
    from public.workshop_team m
    join public.profiles p on p.id = m.person and p.closed_at is null
   where m.workshop = instructor_names.w
     and (m.role = 'instructor' or (instructor_names.grp is null and m.role = 'teacher'))
     and (instructor_names.grp is null
          or not exists (select 1 from public.workshop_team_groups g where g.workshop = m.workshop and g.person = m.person)
          or exists (select 1 from public.workshop_team_groups g
                      where g.workshop = m.workshop and g.person = m.person and g.grp = instructor_names.grp));
$$;
comment on function app.instructor_names(uuid, uuid) is 'P1.03, P2.05: who teaches a workshop, or one of its groups; null when nobody does.';
revoke all on function app.instructor_names(uuid, uuid) from public, anon, authenticated;

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.workshop_page(text)'::regprocedure, '''room'', w.default_room,',
      '''room'', w.default_room,' || E'\n    ''instructors'', app.instructor_names(w.id),'),
    ('public.workshop_people(uuid)'::regprocedure, '''room'', g.room, ''seats'', g.seats)',
      '''room'', g.room, ''seats'', g.seats, ''instructors'', app.instructor_names(w.id, g.id))'),
    ('public.workshop_manage(uuid)'::regprocedure, '''team'', (select count(distinct x.person)',
      '''groups'', (select count(*) from public.workshop_groups g where g.workshop = w.id),' || E'\n    '
      || '''instructors'', coalesce(jsonb_array_length(app.instructor_names(w.id)), 0),' || E'\n    ''team'', (select count(distinct x.person)')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
