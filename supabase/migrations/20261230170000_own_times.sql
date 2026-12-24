-- P7.10 My schedule (vision 6.4, R105, R107): someone's week is their group's timetable (P7.09)
-- plus what they changed for themselves: not available, in class or free, for one week or every
-- week. And the one function that says who is busy at a time (app.busy_at), which planning a
-- session and reading applications use too.
--
-- Whose is whose: a person reads all of their own. Who holds "schedules" reads when others are
-- busy, never what they called it nor why; with edit they change it. Nobody else reads anything.

create table public.own_times (
  id uuid primary key default app.uuid_v7(),
  -- Theirs alone: when an account is really deleted, it goes with it.
  person uuid not null references public.profiles (id) on delete cascade,
  -- As in timetable_sessions: 0 is Saturday, 6 is Friday.
  day smallint not null check (day between 0 and 6),
  -- The Saturday of the only week it is for; none: every week.
  on_week date check (extract(isodow from on_week) = 6),
  starts time not null,
  ends time not null,
  kind text not null check (kind in ('away', 'class', 'free')),
  -- What it is, for the person only.
  label text check (length(btrim(label)) between 1 and 120),
  -- Where two of someone's own times meet, the last one written counts.
  changed_at timestamptz not null default clock_timestamp(),
  check (ends > starts)
);
create index own_times_person on public.own_times (person, day);
comment on table public.own_times is 'P7.10: what someone changed in their own week; the label is read by nobody else.';
alter table public.own_times enable row level security;
revoke all on public.own_times from public, anon, authenticated, service_role;

-- People's weeks as they really are, in pieces. What someone wrote for one week covers what they
-- wrote for every week, which covers their group's timetable; days without classes and exam days
-- have none of the timetable. state: class, away, or free (a class they took out).
-- The label comes out here: whoever calls this keeps it from everyone but the person.
create function app.week_pieces(people uuid[], from_day date, to_day date)
returns table (person uuid, day date, starts time, ends time, state text, subject text, kind text,
               room text, label text, own uuid, weekly boolean)
language sql
stable
security definer
set search_path = ''
as $$
  with days as (
    select d::date as day, app.saturday(d::date) as week, d::date - app.saturday(d::date) as n, app.odd_week(d::date) as odd
      from generate_series(week_pieces.from_day::timestamp, week_pieces.to_day::timestamp, interval '1 day') d),
  who as (
    select p.id,
           max(a.value #>> '{}') filter (where q.key = 'level') as level,
           max(a.value #>> '{}') filter (where q.key = 'group') as grp
      from (select distinct unnest(week_pieces.people) as id) p
      left join public.profile_answers a on a.person = p.id
      left join public.profile_questions q on q.id = a.question and q.key in ('level', 'group')
     group by p.id),
  entries as (
    select w.id as person, d.day, 0 as layer, null::timestamptz as at, s.starts, s.ends, 'class' as state,
           s.subject, s.kind, s.room, null::text as label, null::uuid as own, s.weeks = 'every' as weekly
      from who w
      join public.timetables t on t.level = w.level and t.grp is not distinct from w.grp
      join public.timetable_sessions s on s.timetable = t.id
      join days d on d.n = s.day and (s.weeks = 'every' or (s.weeks = 'odd') = d.odd)
     where not exists (
       select 1 from public.year_periods p
        where p.kind in ('none', 'exams') and d.day between p.from_day and p.to_day
          and (p.level is null or p.level = w.level) and (p.grp is null or p.grp = w.grp))
    union all
    select o.person, d.day, case when o.on_week is null then 1 else 2 end, o.changed_at, o.starts, o.ends, o.kind,
           null, null, null, o.label, o.id, o.on_week is null
      from who w
      join public.own_times o on o.person = w.id
      join days d on d.n = o.day and (o.on_week is null or o.on_week = d.week)),
  -- Minutes of the day, so that a range can be cut by others.
  spans as (
    select e.*, row_number() over () as n,
           int4range((extract(epoch from e.starts) / 60)::int, (extract(epoch from e.ends) / 60)::int) as span
      from entries e),
  -- What is written over each: few people write anything, so the whole club is read at once.
  covers as (
    select s.n, range_agg(o.span) as over
      from spans s
      join spans o on o.person = s.person and o.day = s.day and o.layer > 0
       and (o.layer > s.layer or (o.layer = s.layer and (o.at, o.own) > (s.at, s.own)))
     group by s.n)
  select s.person, s.day, make_time(lower(r) / 60, lower(r) % 60, 0), make_time(upper(r) / 60, upper(r) % 60, 0),
         s.state, s.subject, s.kind, s.room, s.label, s.own, s.weekly
    from spans s
    left join covers c on c.n = s.n
    cross join lateral unnest(int4multirange(s.span) - coalesce(c.over, '{}'::int4multirange)) as r;
$$;
comment on function app.week_pieces(uuid[], date, date) is 'P7.10: people''s days with their own changes over their group''s timetable; inside the database only.';
revoke all on function app.week_pieces(uuid[], date, date) from public, anon, authenticated, service_role;

-- Who is busy at a time: one row for each person asked about, whatever they are.
--   state    'class', 'away', 'free', or 'unknown' when they have no timetable and wrote nothing
--   subject, kind, room   the class, when it is their group's; what they wrote themselves stays theirs
--   until    when the first thing in the way ends
--   exams    the exams' name on that day, whose times nobody typed: 'free' then says little
-- For the database's own functions, each checking its power first; the app has who_is_busy below.
create function app.busy_at(people uuid[], day date, from_time time, to_time time)
returns table (person uuid, state text, subject text, kind text, room text, until time, exams text)
language sql
stable
security definer
set search_path = ''
as $$
  with who as (
    select p.id,
           max(a.value #>> '{}') filter (where q.key = 'level') as level,
           max(a.value #>> '{}') filter (where q.key = 'group') as grp
      from (select distinct unnest(busy_at.people) as id) p
      left join public.profile_answers a on a.person = p.id
      left join public.profile_questions q on q.id = a.question and q.key in ('level', 'group')
     group by p.id)
  select w.id,
         coalesce(b.state, case
           when exists (select 1 from public.own_times o where o.person = w.id)
             or exists (select 1 from public.timetables t join public.timetable_sessions s on s.timetable = t.id
                         where t.level = w.level and t.grp is not distinct from w.grp) then 'free'
           else 'unknown' end),
         b.subject, b.kind, b.room, b.ends,
         (select p.name from public.year_periods p
           where p.kind = 'exams' and busy_at.day between p.from_day and p.to_day
             and (p.level is null or p.level = w.level) and (p.grp is null or p.grp = w.grp)
           order by p.from_day desc, p.id limit 1)
    from who w
    left join (
      select distinct on (x.person) x.*
        from app.week_pieces(busy_at.people, busy_at.day, busy_at.day) x
       where x.state <> 'free' and x.starts < busy_at.to_time and x.ends > busy_at.from_time
       order by x.person, x.starts, x.ends, x.subject) b on b.person = w.id;
$$;
comment on function app.busy_at(uuid[], date, time, time) is 'P7.10: who is busy at a time and until when, never why; for the other functions of the database.';
revoke all on function app.busy_at(uuid[], date, time, time) from public, anon, authenticated, service_role;

-- The same for the app, for who sees availability.
-- Errors: 42501 (without the power), 22023 (no time, more than 500 people).
create function public.who_is_busy(people uuid[], day date, from_time time, to_time time)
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
  if who_is_busy.day is null or who_is_busy.from_time is null or who_is_busy.to_time is null
     or who_is_busy.to_time <= who_is_busy.from_time or coalesce(cardinality(who_is_busy.people), 0) > 500 then
    raise exception 'The time isn''t complete' using errcode = '22023';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'person', b.person, 'state', b.state, 'subject', b.subject, 'kind', b.kind, 'room', b.room,
             'until', to_char(b.until, 'HH24:MI'), 'exams', b.exams)) order by b.person)
      from app.busy_at(who_is_busy.people, who_is_busy.day, who_is_busy.from_time, who_is_busy.to_time) b
      join public.profiles p on p.id = b.person and p.closed_at is null), '[]'::jsonb);
end;
$$;
comment on function public.who_is_busy(uuid[], date, time, time) is 'P7.10: who is busy at a time and until when, for who sees availability.';
revoke all on function public.who_is_busy(uuid[], date, time, time) from public, anon, service_role;
grant execute on function public.who_is_busy(uuid[], date, time, time) to authenticated;

-- Whether the one signed in reads this person's week, or changes it.
create function app.schedule_open(person uuid, edits boolean)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null and (schedule_open.person = (select auth.uid())
      or coalesce(app.holds((select auth.uid()), 'schedules', schedule_open.edits, null), false)
      or (not schedule_open.edits and coalesce(app.holds((select auth.uid()), 'schedules', true, null), false)));
$$;
revoke all on function app.schedule_open(uuid, boolean) from public, anon, authenticated;

-- Someone's week, their own when nobody is named. `times` are what they wrote, whole, to change
-- them; `pieces` are the days as they are. `known` is false when their group has no timetable.
-- Labels only come to the person. Errors: 42501, P0002 (no such person).
create function public.schedule_week(day date, person uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  target uuid := coalesce(schedule_week.person, (select auth.uid()));
  mine boolean := target = me;
  week date := app.saturday(schedule_week.day);
  edits boolean;
  p_level text;
  p_group text;
begin
  if me is null or not app.schedule_open(target, false) then
    raise exception 'This week isn''t yours to see' using errcode = '42501';
  end if;
  if week is null or not exists (select 1 from public.profiles p where p.id = target and p.closed_at is null) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  edits := app.schedule_open(target, true);
  select max(a.value #>> '{}') filter (where q.key = 'level'), max(a.value #>> '{}') filter (where q.key = 'group')
    into p_level, p_group
    from public.profile_answers a join public.profile_questions q on q.id = a.question
   where a.person = target and q.key in ('level', 'group');
  return jsonb_strip_nulls(jsonb_build_object(
    'week', to_char(week, 'YYYY-MM-DD'), 'level', p_level, 'group', p_group, 'edit', edits,
    'known', exists (select 1 from public.timetables t join public.timetable_sessions s on s.timetable = t.id
                      where t.level = p_level and t.grp is not distinct from p_group),
    'periods', coalesce((
      select jsonb_agg(jsonb_build_object('name', p.name, 'kind', p.kind, 'about', p.about,
               'from', to_char(p.from_day, 'YYYY-MM-DD'), 'to', to_char(p.to_day, 'YYYY-MM-DD'))
               order by p.from_day, p.to_day, p.id)
        from public.year_periods p
       where p.from_day <= week + 6 and p.to_day >= week
         and (p.level is null or p.level = p_level) and (p.grp is null or p.grp = p_group)), '[]'::jsonb),
    'pieces', coalesce((
      select jsonb_agg(jsonb_build_object('day', x.day - week, 'from', to_char(x.starts, 'HH24:MI'), 'to', to_char(x.ends, 'HH24:MI'),
               'state', x.state, 'subject', x.subject, 'kind', x.kind, 'room', x.room,
               'label', case when mine then x.label end, 'own', case when edits then x.own end,
               'every', case when x.own is not null and edits then x.weekly end)
               order by x.day, x.starts, x.ends, x.subject)
        from app.week_pieces(array[target], week, week + 6) x
       -- What someone took out of their week is for who changes it.
       where edits or x.state <> 'free'), '[]'::jsonb),
    'times', case when edits then coalesce((
      select jsonb_agg(jsonb_build_object('id', o.id, 'day', o.day, 'from', to_char(o.starts, 'HH24:MI'), 'to', to_char(o.ends, 'HH24:MI'),
               'kind', o.kind, 'every', o.on_week is null, 'label', case when mine then o.label end)
               order by o.day, o.starts, o.changed_at)
        from public.own_times o where o.person = target and (o.on_week is null or o.on_week = week)), '[]'::jsonb) end));
end;
$$;
comment on function public.schedule_week(date, uuid) is 'P7.10, P7.11: someone''s week, their group''s timetable with their own changes over it.';
revoke all on function public.schedule_week(date, uuid) from public, anon, service_role;
grant execute on function public.schedule_week(date, uuid) to authenticated;

-- Someone else changed a person's week: the record says who and when, never what it was called.
create function app.note_own_time(action text, was public.own_times, new public.own_times)
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  insert into app.audit_log (actor, action, subject, row_id, person, old, new)
  select (select auth.uid()), note_own_time.action, 'own_times', coalesce((note_own_time.new).id, (note_own_time.was).id)::text,
         coalesce((note_own_time.new).person, (note_own_time.was).person),
         to_jsonb(note_own_time.was) - 'label', to_jsonb(note_own_time.new) - 'label'
   where coalesce((note_own_time.new).person, (note_own_time.was).person) is distinct from (select auth.uid());
$$;
revoke all on function app.note_own_time(text, public.own_times, public.own_times) from public, anon, authenticated;

-- Writes a time into someone's week, or changes one: `{id?, day, from, to, kind, label?, every}`,
-- `day` being a date. An every week time changed for one week only stays as it was in the others:
-- that week gets its own, and what the old one held is free. Someone else's label is kept, and
-- never said. Errors: 42501, P0002 (gone), 22023 (a wrong time or kind).
create function public.save_own_time(entry jsonb, person uuid default null)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  target uuid := coalesce(save_own_time.person, (select auth.uid()));
  x jsonb := save_own_time.entry;
  t_id uuid := app.typed(x ->> 'id')::uuid;
  t_day date := app.typed(x ->> 'day')::date;
  t_from time := app.typed(x ->> 'from')::time;
  t_to time := app.typed(x ->> 'to')::time;
  t_kind text := app.typed(x ->> 'kind');
  t_label text := app.typed(x ->> 'label');
  every boolean := coalesce((x ->> 'every')::boolean, false);
  week date := app.saturday(t_day);
  was public.own_times;
  now_is public.own_times;
begin
  if me is null or not app.schedule_open(target, true) then
    raise exception 'This week isn''t yours to change' using errcode = '42501';
  end if;
  if t_day is null or t_from is null or t_to is null or t_to <= t_from
     or t_kind is null or t_kind not in ('away', 'class', 'free') or length(t_label) > 120 then
    raise exception 'The time isn''t complete' using errcode = '22023';
  end if;
  if not exists (select 1 from public.profiles p where p.id = target and p.closed_at is null) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  if t_id is not null then
    select * into was from public.own_times o where o.id = t_id and o.person = target for update;
    if was.id is null then
      raise exception 'No such time' using errcode = 'P0002';
    end if;
  end if;
  if target <> me then
    t_label := was.label;
  end if;
  if was.id is not null and (every or was.on_week is not null) then
    update public.own_times o
       set day = t_day - week, on_week = case when every then null else week end, starts = t_from, ends = t_to,
           kind = t_kind, label = t_label, changed_at = clock_timestamp()
     where o.id = was.id returning * into now_is;
    perform app.note_own_time('update', was, now_is);
    return now_is.id;
  end if;
  if was.id is not null then
    insert into public.own_times (person, day, on_week, starts, ends, kind)
    values (target, was.day, week, was.starts, was.ends, 'free');
  end if;
  insert into public.own_times (person, day, on_week, starts, ends, kind, label)
  values (target, t_day - week, case when every then null else week end, t_from, t_to, t_kind, t_label)
  returning * into now_is;
  perform app.note_own_time('insert', null, now_is);
  return now_is.id;
end;
$$;
comment on function public.save_own_time(jsonb, uuid) is 'P7.10: writes or changes a time of someone''s own week.';
revoke all on function public.save_own_time(jsonb, uuid) from public, anon, service_role;
grant execute on function public.save_own_time(jsonb, uuid) to authenticated;

-- Errors: P0002 (already gone, or not one they may change).
create function public.delete_own_time(own uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  was public.own_times;
begin
  delete from public.own_times o where o.id = delete_own_time.own and app.schedule_open(o.person, true) returning * into was;
  if was.id is null then
    raise exception 'No such time' using errcode = 'P0002';
  end if;
  perform app.note_own_time('delete', was, null);
end;
$$;
comment on function public.delete_own_time(uuid) is 'P7.10: takes a time out of someone''s own week.';
revoke all on function public.delete_own_time(uuid) from public, anon, service_role;
grant execute on function public.delete_own_time(uuid) to authenticated;
