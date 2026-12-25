-- P7.11 Who's free reads the whole club at once: the same two functions as in own_times,
-- answering the same, with each person's changes gathered once instead of once per class.
-- (500 people: one time 49 ms, a week 344 ms.)

create or replace function app.week_pieces(people uuid[], from_day date, to_day date)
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

create or replace function app.busy_at(people uuid[], day date, from_time time, to_time time)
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
