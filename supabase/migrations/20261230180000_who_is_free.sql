-- P7.11 Who's free (vision 6.4, R105, R107): the people to ask about, and their busy times over
-- some days, from which the app finds a time for all of them and draws the week. One time's
-- answer is who_is_busy, and a person's week schedule_week (both P7.10).

-- Everyone with a title in the whole club, and the titles with who holds them.
-- For who sees availability. Errors: 42501.
create function public.schedule_people()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not coalesce(app.holds(me, 'schedules', false, null), false) then
    raise exception 'Seeing when people are free needs the schedules power' using errcode = '42501';
  end if;
  return (
    with held as (
      select h.title, p.id, p.full_name, p.username
        from public.title_holders h join public.profiles p on p.id = h.person
       where h.event is null and p.closed_at is null)
    select jsonb_build_object(
      'titles', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin,
                 'people', (select jsonb_agg(h.id order by h.id) from held h where h.title = t.id))) order by t.sort, t.name)
          from public.titles t where exists (select 1 from held h where h.title = t.id)), '[]'::jsonb),
      'people', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', x.id, 'name', x.full_name, 'username', x.username))
                 order by lower(x.full_name), x.id)
          from (select distinct h.id, h.full_name, h.username from held h) x), '[]'::jsonb)));
end;
$$;
comment on function public.schedule_people() is 'P7.11: the club''s titles and who holds them, for who sees availability.';
revoke all on function public.schedule_people() from public, anon, service_role;
grant execute on function public.schedule_people() to authenticated;

-- When these people are busy, day by day: classes by name, their own times only as away or class.
--   busy      {person, day, from, to, state, subject?, kind?, room?}
--   unknown   those with no timetable who wrote nothing
--   exams     the exams of some of them on those days: their times aren't in any timetable
-- For who sees availability. Errors: 42501, 22023 (over 500 people, over 5 weeks, no days).
create function public.busy_times(people uuid[], from_day date, to_day date)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  open_ones uuid[];
begin
  if me is null or not coalesce(app.holds(me, 'schedules', false, null), false) then
    raise exception 'Seeing when people are free needs the schedules power' using errcode = '42501';
  end if;
  if busy_times.from_day is null or busy_times.to_day is null or busy_times.to_day < busy_times.from_day
     or busy_times.to_day - busy_times.from_day > 34 or coalesce(cardinality(busy_times.people), 0) > 500 then
    raise exception 'The days aren''t complete' using errcode = '22023';
  end if;
  select coalesce(array_agg(p.id), '{}') into open_ones
    from public.profiles p where p.id = any (busy_times.people) and p.closed_at is null;
  return jsonb_build_object(
    'busy', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('person', x.person, 'day', to_char(x.day, 'YYYY-MM-DD'),
               'from', to_char(x.starts, 'HH24:MI'), 'to', to_char(x.ends, 'HH24:MI'), 'state', x.state,
               'subject', x.subject, 'kind', x.kind, 'room', x.room)) order by x.day, x.starts, x.person)
        from app.week_pieces(open_ones, busy_times.from_day, busy_times.to_day) x
       where x.state <> 'free'), '[]'::jsonb),
    'unknown', coalesce((
      select jsonb_agg(b.person order by b.person)
        from app.busy_at(open_ones, busy_times.from_day, '00:00', '00:00') b where b.state = 'unknown'), '[]'::jsonb),
    'exams', coalesce((
      select jsonb_agg(jsonb_build_object('name', p.name, 'from', to_char(p.from_day, 'YYYY-MM-DD'), 'to', to_char(p.to_day, 'YYYY-MM-DD'))
               order by p.from_day, p.to_day, p.id)
        from public.year_periods p
       where p.kind = 'exams' and p.from_day <= busy_times.to_day and p.to_day >= busy_times.from_day
         and (p.level is null and p.grp is null or exists (
           select 1 from (
             select max(a.value #>> '{}') filter (where q.key = 'level') as level,
                    max(a.value #>> '{}') filter (where q.key = 'group') as grp
               from public.profile_answers a join public.profile_questions q on q.id = a.question
              where a.person = any (open_ones) and q.key in ('level', 'group')
              group by a.person) w
            where (p.level is null or p.level = w.level) and (p.grp is null or p.grp = w.grp)))), '[]'::jsonb));
end;
$$;
comment on function public.busy_times(uuid[], date, date) is 'P7.11: when people are busy over some days, never why, to find a time and to draw the week.';
revoke all on function public.busy_times(uuid[], date, date) from public, anon, service_role;
grant execute on function public.busy_times(uuid[], date, date) to authenticated;
