-- Vision 7.3 (abdallah, 16 Dec): once assigned, a person sees their group (room, times,
-- instructor) and, when there are teams, their team and its mentor. Only once accepted and
-- told. The ticket and the workshop's page then give the group's own day, time and room, as
-- the reminders do (app.expected_people), and the ticket says when they came in.

create function app.own_place(app_id uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select nullif(jsonb_strip_nulls(jsonb_build_object(
    'group', case when g.id is not null then jsonb_build_object(
      'name', g.name, 'room', g.room, 'instructors', app.instructor_names(g.workshop, g.id)) end,
    -- A team without a name goes by its number, counted as the organisers see it.
    'team', case when t.id is not null then jsonb_build_object(
      'name', t.name,
      'n', (select count(*) from public.workshop_teams o
             where o.workshop = t.workshop and o.grp is not distinct from t.grp and o.position <= t.position),
      'mentor', (select p.full_name from public.profiles p where p.id = t.mentor and p.closed_at is null)) end)), '{}'::jsonb)
    from public.workshop_applications a
    join public.workshop_places l on l.application = a.id
    left join public.workshop_groups g on g.id = l.grp
    left join public.workshop_teams t on t.id = l.team
   where a.id = own_place.app_id and a.status = 'accepted' and a.answered_at is not null;
$$;
comment on function app.own_place(uuid) is 'P1.05, P1.07: the group and team of an accepted application, once its answer is sent.';
revoke all on function app.own_place(uuid) from public, anon, authenticated;

create or replace function public.my_tickets()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Signed in only' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
      'workshop', w.id,
      'name', w.name,
      'place', app.own_place(a.id),
      'sessions', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'n', s.n,
          'day', coalesce(t.day, s.day),
          -- Moved to another day, it still lasts as long.
          'ends_day', coalesce(t.day + (s.ends_day - s.day), s.ends_day),
          'starts', to_char(coalesce(t.starts, s.starts), 'HH24:MI'),
          'room', coalesce(t.room, g.room, s.room, w.default_room),
          'checked_in', to_char(e.at at time zone 'Africa/Algiers', 'HH24:MI'))) order by s.n)
        from (select x.*, row_number() over (order by x.position) as n
                from public.workshop_sessions x where x.workshop = w.id) s
        left join public.workshop_group_times t on t.grp = g.id and t.session = s.id
        left join public.workshop_attendance e on e.session = s.id and e.person = me and e.status = 'present'), '[]'::jsonb)))
      order by w.name, w.id)
    from public.workshop_applications a
    join public.workshops w on w.id = a.workshop
    left join public.workshop_places l on l.application = a.id
    left join public.workshop_groups g on g.id = l.grp
    where a.person = me and a.status = 'accepted' and a.answered_at is not null
      and w.published_at is not null), '[]'::jsonb);
end;
$$;

do $change$
declare
  body text;
  changed text;
begin
  body := pg_get_functiondef('public.my_application(uuid)'::regprocedure);
  changed := replace(body, '''open'', app.workshop_open(w),', '''place_in'', app.own_place(a.id),
    ''open'', app.workshop_open(w),');
  if changed = body then raise exception 'my_application has changed'; end if;
  execute changed;

  body := pg_get_functiondef('public.workshop_page(text)'::regprocedure);
  changed := regexp_replace(body,
    '''day'', s\.day, ''ends_day'', s\.ends_day, ''starts'', to_char\(s\.starts, ''HH24:MI''\),(\s+)''title'', s\.title, ''room'', s\.room\)\) order by s\.position\)(\s+)from public\.workshop_sessions s where s\.workshop = w\.id\)',
    '''day'', coalesce(t.day, s.day), ''ends_day'', coalesce(t.day + (s.ends_day - s.day), s.ends_day),\1''starts'', to_char(coalesce(t.starts, s.starts), ''HH24:MI''),\1''title'', s.title, ''room'', coalesce(t.room, g.room, s.room))) order by s.position)\2from public.workshop_sessions s\2-- Accepted and told: their own group''s times and room.\2left join public.workshop_places l on l.application = mine.id and mine.status = ''accepted'' and mine.answered_at is not null\2left join public.workshop_groups g on g.id = l.grp\2left join public.workshop_group_times t on t.grp = g.id and t.session = s.id\2where s.workshop = w.id)');
  if changed = body then raise exception 'workshop_page has changed'; end if;
  execute changed;
end;
$change$;
