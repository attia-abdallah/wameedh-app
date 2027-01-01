-- P6.24 The club's calendar (R137): the coming weeks, a day after the other. It keeps nothing
-- of its own: it reads workshop sessions, meetings, tasks with a day and the university's
-- year, each under its own rule of who sees it. Nobody gets an item they couldn't open.

-- The workshop sessions somebody sees, at the times of their own group when it has its own.
create function app.calendar_sessions(person uuid, first date, last date)
returns table (day date, at time, item jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  with seen as (
    select w.id, w.name, w.slug, w.default_room,
           app.learns(calendar_sessions.person, w.id) as learns,
           exists (select 1 from public.workshop_team t where t.workshop = w.id and t.person = calendar_sessions.person) as gives
      from public.workshops w
     where w.published_at is not null
       and (w.audience is null or app.audience_can(calendar_sessions.person, w.audience, false)
            or app.learns(calendar_sessions.person, w.id)
            or exists (select 1 from public.workshop_team t where t.workshop = w.id and t.person = calendar_sessions.person))
  ), placed as (
    select a.workshop, l.grp, g.room
      from public.workshop_applications a
      join public.workshop_places l on l.application = a.id
      join public.workshop_groups g on g.id = l.grp
     where a.person = calendar_sessions.person and a.status = 'accepted' and a.answered_at is not null
  ), every as (
    select s.id, s.workshop, s.title, s.ends_day,
           coalesce(x.day, s.day) as day, case when x.day is not null or x.starts is not null then x.starts else s.starts end as starts,
           coalesce(p.room, s.room, w.default_room) as room,
           w.name, w.slug, w.learns, w.gives,
           count(*) over (partition by s.workshop) as many,
           row_number() over (partition by s.workshop order by s.position) as number
      from public.workshop_sessions s
      join seen w on w.id = s.workshop
      left join placed p on p.workshop = s.workshop
      left join public.workshop_group_times x on x.grp = p.grp and x.session = s.id
  )
  select e.day, e.starts, jsonb_strip_nulls(jsonb_build_object(
           'kind', 'session', 'id', e.id, 'workshop', e.workshop, 'slug', e.slug, 'name', e.name,
           'number', case when e.many > 1 then e.number end, 'title', e.title, 'place', e.room,
           'ends_day', case when e.ends_day > e.day then e.ends_day end,
           'mine', nullif(e.learns or e.gives, false), 'gives', nullif(e.gives, false)))
    from every e
   where e.day <= calendar_sessions.last and greatest(e.ends_day, e.day) >= calendar_sessions.first;
$$;
revoke all on function app.calendar_sessions(uuid, date, date) from public, anon, authenticated;

-- What has to be done by a day: tickets, a project's tasks and a workshop's.
create function app.calendar_tasks(person uuid, first date, last date)
returns table (day date, at time, item jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  select t.due_on, t.due_at, jsonb_strip_nulls(jsonb_build_object(
           'kind', 'task', 'id', t.id, 'title', t.title,
           'mine', nullif(app.task_on(calendar_tasks.person, t.id) and (t.opened_by is distinct from calendar_tasks.person
                          or app.task_is_to(calendar_tasks.person, t.id)), false),
           'to', app.task_to_list(t.id)))
    from public.tasks t
   where t.status <> 'done' and t.due_on between calendar_tasks.first and calendar_tasks.last
     and app.task_seen_by(calendar_tasks.person, t.id)
  union all
  select (t.due_at at time zone 'Africa/Algiers')::date, (t.due_at at time zone 'Africa/Algiers')::time(0),
         jsonb_strip_nulls(jsonb_build_object(
           'kind', 'project_task', 'id', t.id, 'title', t.title, 'project', p.id, 'name', p.name,
           'mine', nullif(app.does_task(calendar_tasks.person, t), false)))
    from public.project_tasks t
    join public.projects p on p.id = t.project and p.removed_at is null
   where t.done_at is null and (t.handed_at is null or t.again)
     and (t.due_at at time zone 'Africa/Algiers')::date between calendar_tasks.first and calendar_tasks.last
     and (app.on_project(calendar_tasks.person, p.id) or p.mentor = calendar_tasks.person)
  union all
  select (t.closes_at at time zone 'Africa/Algiers')::date, (t.closes_at at time zone 'Africa/Algiers')::time(0),
         jsonb_strip_nulls(jsonb_build_object(
           'kind', 'workshop_task', 'id', t.id, 'title', t.title, 'workshop', w.id, 'slug', w.slug, 'name', w.name, 'mine', true))
    from public.workshop_tasks t
    join public.workshops w on w.id = t.workshop
   where (t.closes_at at time zone 'Africa/Algiers')::date between calendar_tasks.first and calendar_tasks.last
     and app.learns(calendar_tasks.person, w.id)
     and exists (select 1 from app.task_standing(w.id, t.id, calendar_tasks.person) s where s.state in ('open', 'reopened'));
$$;
revoke all on function app.calendar_tasks(uuid, date, date) from public, anon, authenticated;

-- The coming eight weeks, from today: the days in order, what has no hour first.
create function public.club_calendar()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  today date := (now() at time zone 'Africa/Algiers')::date;
  last date := today + 55;
  p_level text;
  p_group text;
begin
  if me is null then
    raise exception 'The calendar needs an account' using errcode = '42501';
  end if;
  select max(a.value #>> '{}') filter (where q.key = 'level'), max(a.value #>> '{}') filter (where q.key = 'group')
    into p_level, p_group
    from public.profile_answers a join public.profile_questions q on q.id = a.question
   where a.person = me and q.key in ('level', 'group');
  return jsonb_build_object('today', today, 'last', last, 'items', coalesce((
    with every as (
      select * from app.calendar_sessions(me, today, last)
      union all
      select m.day, m.starts, jsonb_strip_nulls(jsonb_build_object(
               'kind', 'meeting', 'id', m.id, 'title', m.title, 'place', m.place,
               'mine', nullif(app.meeting_invited(me, m.id) or coalesce(m.called_by = me, false), false)))
        from public.meetings m
       where m.day between today and last and (app.meeting_seen_by(me, m.id) or app.meeting_run_by(me, m.id))
      union all
      select * from app.calendar_tasks(me, today, last)
      union all
      -- The university's year is everyone's, their own level's too. Exams with no session of
      -- the club in them: the club waits.
      select p.from_day, null::time, jsonb_strip_nulls(jsonb_build_object(
               'kind', 'period', 'id', p.id, 'title', p.name, 'what', p.kind, 'about', nullif(p.about, false),
               'ends_day', case when p.to_day > p.from_day then p.to_day end, 'mine', true,
               'paused', case when p.kind = 'exams' and not exists (
                   select 1 from public.workshop_sessions s join public.workshops w on w.id = s.workshop and w.published_at is not null
                    where s.day <= p.to_day and coalesce(s.ends_day, s.day) >= greatest(p.from_day, today)) then true end))
        from public.year_periods p
       where p.from_day <= last and p.to_day >= today
         and (p.level is null or p.level = p_level) and (p.grp is null or p.grp = p_group))
    -- What began before today stands on today.
    select jsonb_agg(e.item || jsonb_strip_nulls(jsonb_build_object('day', greatest(e.day, today), 'began', case when e.day < today then e.day end,
                     'time', case when e.day >= today then to_char(e.at, 'HH24:MI') end))
                     order by greatest(e.day, today), (case when e.day >= today then e.at end) nulls first, e.item ->> 'title', e.item ->> 'id')
      from every e), '[]'::jsonb));
end;
$$;
comment on function public.club_calendar() is 'P6.24: the coming eight weeks of the club, as the one asking may see them.';
revoke all on function public.club_calendar() from public, anon, service_role;
grant execute on function public.club_calendar() to authenticated;
