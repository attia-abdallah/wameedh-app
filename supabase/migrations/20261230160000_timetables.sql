-- P7.09 Timetables (vision 6.4, R106, R107): the default week of each level and group, typed
-- once or copied from another group, and the year's calendar (holidays, exams, Ramadan). The
-- "schedules" power opens them: view reads, edit changes.
--
-- A group's timetable says nothing about a person: who is in the group, and what each person
-- changed for themselves, come with My schedule (P7.10) and Who's free (P7.11).

create table public.timetables (
  id uuid primary key default app.uuid_v7(),
  -- The answers to the profile questions "level" and "group". No group: the level has none,
  -- and everyone in it follows this one.
  level text not null check (length(btrim(level)) between 1 and 80),
  grp text check (length(btrim(grp)) between 1 and 80),
  updated_at timestamptz not null default now(),
  unique nulls not distinct (level, grp)
);
comment on table public.timetables is 'P7.09: a level''s or a group''s default week; its sessions are in timetable_sessions.';

create table public.timetable_sessions (
  id uuid primary key default app.uuid_v7(),
  timetable uuid not null references public.timetables (id) on delete cascade,
  -- The week starts on Saturday (R98): 0 is Saturday, 6 is Friday.
  day smallint not null check (day between 0 and 6),
  starts time not null,
  ends time not null,
  subject text not null check (length(btrim(subject)) between 1 and 120),
  kind text check (kind in ('lecture', 'tutorial', 'lab')),
  room text check (length(btrim(room)) between 1 and 80),
  weeks text not null default 'every' check (weeks in ('every', 'odd', 'even')),
  check (ends > starts)
);
create index timetable_sessions_timetable on public.timetable_sessions (timetable, day, starts);
comment on table public.timetable_sessions is 'P7.09: the sessions of a default week.';

create table public.year_periods (
  id uuid primary key default app.uuid_v7(),
  name text not null check (length(btrim(name)) between 1 and 80),
  from_day date not null,
  to_day date not null,
  -- none: no classes; exams: exams or tests take their place; mark: classes go on.
  kind text not null check (kind in ('none', 'exams', 'mark')),
  -- The dates may still move, like Ramadan's.
  about boolean not null default false,
  -- Who it is for: everyone, a level, or a group of it.
  level text check (length(btrim(level)) between 1 and 80),
  grp text check (length(btrim(grp)) between 1 and 80),
  check (to_day between from_day and from_day + 366),
  check (grp is null or level is not null)
);
create index year_periods_days on public.year_periods (from_day, to_day);
comment on table public.year_periods is 'P7.09: the university year''s calendar: holidays, exams and tests, Ramadan.';

-- Odd and even weeks are counted from one odd week, which whoever edits the timetables sets.
create table public.week_count (
  only_one boolean primary key default true check (only_one),
  odd_from date not null
);
insert into public.week_count (odd_from) values ('2026-08-29');
comment on table public.week_count is 'P7.09: the Saturday of an odd week; the others are counted from it.';

-- Nobody reads or writes the tables themselves: the functions decide.
alter table public.timetables enable row level security;
alter table public.timetable_sessions enable row level security;
alter table public.year_periods enable row level security;
alter table public.week_count enable row level security;
revoke all on public.timetables, public.timetable_sessions, public.year_periods, public.week_count
  from public, anon, authenticated, service_role;

create trigger timetable_sessions_audit after insert or update or delete on public.timetable_sessions
  for each row execute function app.audit();
create trigger year_periods_audit after insert or update or delete on public.year_periods
  for each row execute function app.audit();
create trigger week_count_audit after insert or update or delete on public.week_count
  for each row execute function app.audit();

-- The Saturday a day's week starts on.
create function app.saturday(day date)
returns date
language sql
immutable
set search_path = ''
as $$ select saturday.day - ((extract(isodow from saturday.day)::int + 1) % 7); $$;
revoke all on function app.saturday(date) from public, anon, authenticated;

create function app.odd_week(day date)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select ((app.saturday(odd_week.day) - app.saturday(w.odd_from)) / 7) % 2 = 0 from public.week_count w;
$$;
revoke all on function app.odd_week(date) from public, anon, authenticated;

create function app.edits_timetables()
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if (select auth.uid()) is null
     or not coalesce(app.holds((select auth.uid()), 'schedules', true, null), false) then
    raise exception 'Changing timetables needs the schedules power' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.edits_timetables() from public, anon, authenticated;

-- The levels and groups there are now: what the profile questions offer. A level without
-- groups counts once; "Other" is nobody's class.
create function app.school_groups()
returns table (level text, grp text, sort bigint)
language sql
stable
security definer
set search_path = ''
as $$
  select l.o ->> 'value', g.o ->> 'value',
         row_number() over (order by l.n, g.n)
    from public.profile_questions lq
    cross join lateral jsonb_array_elements(coalesce(lq.options, '[]')) with ordinality as l (o, n)
    left join lateral (
      select o, n from public.profile_questions gq
        cross join lateral jsonb_array_elements(coalesce(gq.options, '[]')) with ordinality as x (o, n)
       where gq.key = 'group' and o ->> 'for' = l.o ->> 'value') g on true
   where lq.key = 'level' and l.o ->> 'value' <> 'Other';
$$;
revoke all on function app.school_groups() from public, anon, authenticated;

-- A group's timetable, made when it had none. Errors: P0002 (no such level or group).
create function app.timetable_of(level text, grp text)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  found_id uuid;
begin
  select t.id into found_id from public.timetables t
   where t.level = timetable_of.level and t.grp is not distinct from timetable_of.grp;
  if found_id is null then
    if not exists (select 1 from app.school_groups() s
                    where s.level = timetable_of.level and s.grp is not distinct from timetable_of.grp) then
      raise exception 'No such group' using errcode = 'P0002';
    end if;
    insert into public.timetables (level, grp) values (timetable_of.level, timetable_of.grp)
      on conflict (level, grp) do update set updated_at = now()
      returning id into found_id;
  end if;
  update public.timetables t set updated_at = now() where t.id = found_id;
  return found_id;
end;
$$;
revoke all on function app.timetable_of(text, text) from public, anon, authenticated;

-- Every group with its sessions, and every year's periods. A group that was taken out of the
-- profile questions stays as long as it has sessions, so they can be copied.
-- Errors: 42501 (without the power).
create function public.timetables_book()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean;
begin
  edits := me is not null and coalesce(app.holds(me, 'schedules', true, null), false);
  if me is null or not (edits or coalesce(app.holds(me, 'schedules', false, null), false)) then
    raise exception 'Timetables need the schedules power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'edit', edits,
    'odd_from', (select to_char(w.odd_from, 'YYYY-MM-DD') from public.week_count w),
    'groups', coalesce((
      with had as (
        select t.id, t.level, t.grp, t.updated_at,
               (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                         'id', x.id, 'day', x.day, 'from', to_char(x.starts, 'HH24:MI'), 'to', to_char(x.ends, 'HH24:MI'),
                         'subject', x.subject, 'kind', x.kind, 'room', x.room, 'weeks', x.weeks))
                         order by x.day, x.starts, x.ends, x.id)
                  from public.timetable_sessions x where x.timetable = t.id) as sessions
          from public.timetables t)
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'level', coalesce(s.level, h.level), 'group', coalesce(s.grp, h.grp),
               'gone', case when s.level is null then true end,
               'changed', case when h.sessions is not null
                               then to_char(h.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') end,
               'sessions', h.sessions))
               order by s.sort nulls last, h.level, h.grp)
        from app.school_groups() s
        full join had h on h.level = s.level and h.grp is not distinct from s.grp
       where s.level is not null or h.sessions is not null), '[]'::jsonb),
    'periods', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.name, 'from', to_char(p.from_day, 'YYYY-MM-DD'), 'to', to_char(p.to_day, 'YYYY-MM-DD'),
               'kind', p.kind, 'about', p.about, 'level', p.level, 'group', p.grp))
               order by p.from_day, p.to_day, p.name, p.id)
        from public.year_periods p), '[]'::jsonb));
end;
$$;
comment on function public.timetables_book() is 'P7.09: every group''s default week and the year''s calendar, for who sees timetables.';
revoke all on function public.timetables_book() from public, anon, service_role;
grant execute on function public.timetables_book() to authenticated;

-- Adds a session to a group's week, or changes one: `{id?, day, from, to, subject, kind, room,
-- weeks}`. Errors: 42501, P0002 (gone, or no such group), 22023 (no subject, or a wrong time).
create function public.save_timetable_session(level text, grp text, session jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  x jsonb := save_timetable_session.session;
  s_id uuid := app.typed(x ->> 'id')::uuid;
  s_day int := (x ->> 'day')::int;
  s_from time := app.typed(x ->> 'from')::time;
  s_to time := app.typed(x ->> 'to')::time;
  s_subject text := app.typed(x ->> 'subject');
  s_kind text := app.typed(x ->> 'kind');
  s_room text := app.typed(x ->> 'room');
  s_weeks text := coalesce(app.typed(x ->> 'weeks'), 'every');
  t_id uuid;
begin
  perform app.edits_timetables();
  if s_subject is null or length(s_subject) > 120 or coalesce(length(s_room), 0) > 80
     or s_day is null or s_day not between 0 and 6 or s_from is null or s_to is null or s_to <= s_from
     or s_kind not in ('lecture', 'tutorial', 'lab') or s_weeks not in ('every', 'odd', 'even') then
    raise exception 'The session isn''t complete' using errcode = '22023';
  end if;
  t_id := app.timetable_of(save_timetable_session.level, save_timetable_session.grp);
  if s_id is null then
    insert into public.timetable_sessions (timetable, day, starts, ends, subject, kind, room, weeks)
    values (t_id, s_day, s_from, s_to, s_subject, s_kind, s_room, s_weeks) returning id into s_id;
  else
    update public.timetable_sessions s
       set day = s_day, starts = s_from, ends = s_to, subject = s_subject, kind = s_kind, room = s_room, weeks = s_weeks
     where s.id = s_id and s.timetable = t_id;
    if not found then
      raise exception 'No such session' using errcode = 'P0002';
    end if;
  end if;
  return s_id;
end;
$$;
comment on function public.save_timetable_session(text, text, jsonb) is 'P7.09: adds or changes a session of a group''s default week.';
revoke all on function public.save_timetable_session(text, text, jsonb) from public, anon, service_role;
grant execute on function public.save_timetable_session(text, text, jsonb) to authenticated;

-- Errors: 42501, P0002 (already gone).
create function public.delete_timetable_session(session uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  t_id uuid;
begin
  perform app.edits_timetables();
  delete from public.timetable_sessions s where s.id = delete_timetable_session.session returning s.timetable into t_id;
  if t_id is null then
    raise exception 'No such session' using errcode = 'P0002';
  end if;
  update public.timetables t set updated_at = now() where t.id = t_id;
end;
$$;
comment on function public.delete_timetable_session(uuid) is 'P7.09: takes a session out of a group''s default week.';
revoke all on function public.delete_timetable_session(uuid) from public, anon, service_role;
grant execute on function public.delete_timetable_session(uuid) to authenticated;

-- A group's week becomes a copy of another's; what it had goes. No group to copy from
-- (`from_level` null) empties it. Errors: 42501, P0002 (no such group, or it has no sessions),
-- 22023 (into itself).
create function public.copy_timetable(from_level text, from_grp text, to_level text, to_grp text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  source uuid;
  target uuid;
begin
  perform app.edits_timetables();
  if copy_timetable.from_level is not null then
    select t.id into source from public.timetables t
     where t.level = copy_timetable.from_level and t.grp is not distinct from copy_timetable.from_grp
       and exists (select 1 from public.timetable_sessions s where s.timetable = t.id);
    if source is null then
      raise exception 'No timetable to copy' using errcode = 'P0002';
    end if;
  end if;
  target := app.timetable_of(copy_timetable.to_level, copy_timetable.to_grp);
  if target = source then
    raise exception 'A timetable can''t be copied into itself' using errcode = '22023';
  end if;
  delete from public.timetable_sessions s where s.timetable = target;
  insert into public.timetable_sessions (timetable, day, starts, ends, subject, kind, room, weeks)
  select target, s.day, s.starts, s.ends, s.subject, s.kind, s.room, s.weeks
    from public.timetable_sessions s where s.timetable = source;
end;
$$;
comment on function public.copy_timetable(text, text, text, text) is 'P7.09: a group''s default week becomes a copy of another''s, or empty.';
revoke all on function public.copy_timetable(text, text, text, text) from public, anon, service_role;
grant execute on function public.copy_timetable(text, text, text, text) to authenticated;

-- Adds a period to the year's calendar, or changes one: `{id?, name, from, to, kind, about,
-- level, group}`. Errors: 42501, P0002 (gone, or no such group), 22023 (no name, wrong days).
create function public.save_year_period(period jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  x jsonb := save_year_period.period;
  p_id uuid := app.typed(x ->> 'id')::uuid;
  p_name text := app.typed(x ->> 'name');
  p_from date := app.typed(x ->> 'from')::date;
  p_to date := app.typed(x ->> 'to')::date;
  p_kind text := coalesce(app.typed(x ->> 'kind'), 'mark');
  p_about boolean := coalesce((x ->> 'about')::boolean, false);
  p_level text := app.typed(x ->> 'level');
  p_group text := app.typed(x ->> 'group');
begin
  perform app.edits_timetables();
  if p_name is null or length(p_name) > 80 or p_from is null or p_to is null
     or p_to not between p_from and p_from + 366 or p_kind not in ('none', 'exams', 'mark')
     or (p_group is not null and p_level is null) then
    raise exception 'The period isn''t complete' using errcode = '22023';
  end if;
  if p_level is not null
     and not exists (select 1 from app.school_groups() s
                      where s.level = p_level and (p_group is null or s.grp = p_group))
     -- One that was taken out since stays as it was.
     and not exists (select 1 from public.year_periods p
                      where p.id = p_id and p.level = p_level and p.grp is not distinct from p_group) then
    raise exception 'No such group' using errcode = 'P0002';
  end if;
  if p_id is null then
    insert into public.year_periods (name, from_day, to_day, kind, about, level, grp)
    values (p_name, p_from, p_to, p_kind, p_about, p_level, p_group) returning id into p_id;
  else
    update public.year_periods p
       set name = p_name, from_day = p_from, to_day = p_to, kind = p_kind, about = p_about, level = p_level, grp = p_group
     where p.id = p_id;
    if not found then
      raise exception 'No such period' using errcode = 'P0002';
    end if;
  end if;
  return p_id;
end;
$$;
comment on function public.save_year_period(jsonb) is 'P7.09: adds or changes a period of the university year.';
revoke all on function public.save_year_period(jsonb) from public, anon, service_role;
grant execute on function public.save_year_period(jsonb) to authenticated;

-- Errors: 42501, P0002 (already gone).
create function public.delete_year_period(period uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
begin
  perform app.edits_timetables();
  delete from public.year_periods p where p.id = delete_year_period.period;
  if not found then
    raise exception 'No such period' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.delete_year_period(uuid) is 'P7.09: takes a period out of the university year.';
revoke all on function public.delete_year_period(uuid) from public, anon, service_role;
grant execute on function public.delete_year_period(uuid) to authenticated;

-- Says whether this week is an odd one; the others are counted from it.
-- Errors: 42501 (without the power).
create function public.set_week_odd(odd boolean)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  this_week date := app.saturday((now() at time zone 'Africa/Algiers')::date);
begin
  perform app.edits_timetables();
  update public.week_count
     set odd_from = case when set_week_odd.odd then this_week else this_week - 7 end
   where only_one;
end;
$$;
comment on function public.set_week_odd(boolean) is 'P7.09: this week is an odd one, or an even one.';
revoke all on function public.set_week_odd(boolean) from public, anon, service_role;
grant execute on function public.set_week_odd(boolean) to authenticated;
