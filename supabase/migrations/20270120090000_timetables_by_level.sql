-- Timetables by level (P7.09, P7.10; abdallah, 25 Dec): each level has its groups, which whoever
-- edits all the timetables adds, renames, orders and removes there. They are the choices of the
-- profile question "group", one list for both. Some people may change one group's timetable, or
-- a whole level's, and nothing else. And anyone takes a subject out of their own week for good,
-- or adds one from another group or level (someone who repeats a year, or part of it).

-- Who may change some timetables --------------------------------------------------------

create table public.timetable_editors (
  id uuid primary key default app.uuid_v7(),
  person uuid not null references public.profiles (id) on delete cascade,
  level text not null check (length(btrim(level)) between 1 and 80),
  -- None: every group of the level, those added later too.
  grp text check (length(btrim(grp)) between 1 and 80),
  given_by uuid references public.profiles (id) on delete set null,
  given_at timestamptz not null default now(),
  unique nulls not distinct (person, level, grp)
);
comment on table public.timetable_editors is 'P7.09: who sees and changes one group''s timetable, or a level''s, without the schedules power.';
alter table public.timetable_editors enable row level security;
revoke all on public.timetable_editors from public, anon, authenticated, service_role;
create trigger timetable_editors_audit after insert or update or delete on public.timetable_editors
  for each row execute function app.audit();

-- What someone changed in the subjects of their week: one taken out of their group's
-- timetable, or one added from another group's. By name, so a time that moves moves with it.
create table public.own_subjects (
  id uuid primary key default app.uuid_v7(),
  -- Theirs alone, like own_times.
  person uuid not null references public.profiles (id) on delete cascade,
  level text not null check (length(btrim(level)) between 1 and 80),
  grp text check (length(btrim(grp)) between 1 and 80),
  subject text not null check (length(btrim(subject)) between 1 and 120),
  -- Added: its lecture, tutorial or lab, or what the timetable says no kind of.
  kind text check (kind in ('lecture', 'tutorial', 'lab')),
  added boolean not null,
  check (added or kind is null),
  unique nulls not distinct (person, level, grp, subject, kind, added)
);
comment on table public.own_subjects is 'P7.10: subjects someone took out of their own week, and those they added from another group.';
alter table public.own_subjects enable row level security;
revoke all on public.own_subjects from public, anon, authenticated, service_role;

-- Whether the one signed in changes this timetable; with no level, whether they change any.
create function app.edits_timetable(level text, grp text)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null
     and (coalesce(app.holds((select auth.uid()), 'schedules', true, null), false)
       or exists (select 1 from public.timetable_editors e
                   where e.person = (select auth.uid())
                     and (edits_timetable.level is null
                       or (e.level = edits_timetable.level and (e.grp is null or e.grp = edits_timetable.grp)))));
$$;
revoke all on function app.edits_timetable(text, text) from public, anon, authenticated;

create function app.needs_timetable(level text, grp text)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if needs_timetable.level is null or not app.edits_timetable(needs_timetable.level, needs_timetable.grp) then
    raise exception 'This timetable isn''t yours to change' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.needs_timetable(text, text) from public, anon, authenticated;

-- Timetables shows in Manage for them too.
create or replace function public.my_powers()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'app_admin', app.is_app_admin((select auth.uid())),
    'asked', app.ticket_gives((select auth.uid()), null, null)
             or exists (select 1 from public.workshop_team m where m.person = (select auth.uid())),
    'contacts', app.opens_contacts((select auth.uid())),
    'timetables', app.edits_timetable(null, null),
    'some', coalesce((
      select jsonb_agg(p.key order by p.sort) from public.powers p
       where p.per_event and (
         exists (select 1 from public.person_powers pp
                  where pp.person = (select auth.uid()) and pp.event is not null and pp.power = p.key)
         or exists (select 1 from app.title_powers_of((select auth.uid())) x
                     where x.event is not null and x.power = p.key and (x.can_view or x.can_edit))
         or exists (select 1 from public.workshop_team m where m.person = (select auth.uid()) and m.lead))), '[]'::jsonb),
    'powers', coalesce(jsonb_object_agg(p.key, jsonb_build_object(
      'view', app.holds((select auth.uid()), p.key, false, null),
      'edit', app.holds((select auth.uid()), p.key, true, null))), '{}'::jsonb))
  from public.powers p;
$$;

-- Each group says whether it can be changed, and only those they were given come to who has no
-- schedules power. Errors: 42501 (without the power, and given none).
create or replace function public.timetables_book()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean;
  sees boolean;
begin
  edits := me is not null and coalesce(app.holds(me, 'schedules', true, null), false);
  sees := me is not null and (edits or coalesce(app.holds(me, 'schedules', false, null), false));
  if not (sees or app.edits_timetable(null, null)) then
    raise exception 'Timetables need the schedules power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'edit', edits,
    -- Only those they were given.
    'limited', not sees,
    'odd_from', (select to_char(w.odd_from, 'YYYY-MM-DD') from public.week_count w),
    'groups', coalesce((
      with had as (
        select t.id, t.level, t.grp, t.updated_at,
               (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                         'id', x.id, 'day', x.day, 'from', to_char(x.starts, 'HH24:MI'), 'to', to_char(x.ends, 'HH24:MI'),
                         'subject', x.subject, 'kind', x.kind, 'room', x.room, 'weeks', x.weeks))
                         order by x.day, x.starts, x.ends, x.id)
                  from public.timetable_sessions x where x.timetable = t.id) as sessions
          from public.timetables t),
      -- How many people are in each, for whoever may remove it.
      people as (
        select a.level, a.grp, count(*) as n
          from (select max(x.value #>> '{}') filter (where q.key = 'level') as level,
                       max(x.value #>> '{}') filter (where q.key = 'group') as grp
                  from public.profile_answers x
                  join public.profile_questions q on q.id = x.question and q.key in ('level', 'group')
                  join public.profiles p on p.id = x.person and p.closed_at is null
                 where edits group by x.person) a
         group by a.level, a.grp)
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'level', coalesce(s.level, h.level), 'group', coalesce(s.grp, h.grp),
               'gone', case when s.level is null then true end,
               'changed', case when h.sessions is not null
                               then to_char(h.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') end,
               'edit', app.edits_timetable(coalesce(s.level, h.level), coalesce(s.grp, h.grp)),
               'people', n.n,
               'sessions', h.sessions))
               order by s.sort nulls last, h.level, h.grp)
        from app.school_groups() s
        full join had h on h.level = s.level and h.grp is not distinct from s.grp
        left join people n on n.level = s.level and n.grp is not distinct from s.grp
       where (s.level is not null or h.sessions is not null)
         and (sees or app.edits_timetable(coalesce(s.level, h.level), coalesce(s.grp, h.grp)))), '[]'::jsonb),
    'periods', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.name, 'from', to_char(p.from_day, 'YYYY-MM-DD'), 'to', to_char(p.to_day, 'YYYY-MM-DD'),
               'kind', p.kind, 'about', p.about, 'level', p.level, 'group', p.grp))
               order by p.from_day, p.to_day, p.name, p.id)
        from public.year_periods p
       -- The dates of the timetables they see.
       where sees or p.level is null
          or exists (select 1 from public.timetable_editors e
                      where e.person = me and e.level = p.level
                        and (e.grp is null or p.grp is null or e.grp = p.grp))), '[]'::jsonb));
end;
$$;

-- A subject written another way, once none of its sessions keeps the old one: who took it out
-- or added it still has.
create function app.subject_renamed(level text, grp text, was text, was_kind text, now_is text, now_kind text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  t_id uuid := (select t.id from public.timetables t
                 where t.level = subject_renamed.level and t.grp is not distinct from subject_renamed.grp);
begin
  if subject_renamed.was = subject_renamed.now_is and subject_renamed.was_kind is not distinct from subject_renamed.now_kind then
    return;
  end if;
  if not exists (select 1 from public.timetable_sessions s where s.timetable = t_id and s.subject = subject_renamed.was
                    and s.kind is not distinct from subject_renamed.was_kind) then
    insert into public.own_subjects (person, level, grp, subject, kind, added)
    select o.person, o.level, o.grp, subject_renamed.now_is, subject_renamed.now_kind, true
      from public.own_subjects o
     where o.added and o.level = subject_renamed.level and o.grp is not distinct from subject_renamed.grp
       and o.subject = subject_renamed.was and o.kind is not distinct from subject_renamed.was_kind
    on conflict do nothing;
    delete from public.own_subjects o
     where o.added and o.level = subject_renamed.level and o.grp is not distinct from subject_renamed.grp
       and o.subject = subject_renamed.was and o.kind is not distinct from subject_renamed.was_kind;
  end if;
  if not exists (select 1 from public.timetable_sessions s where s.timetable = t_id and s.subject = subject_renamed.was) then
    insert into public.own_subjects (person, level, grp, subject, added)
    select o.person, o.level, o.grp, subject_renamed.now_is, false
      from public.own_subjects o
     where not o.added and o.level = subject_renamed.level and o.grp is not distinct from subject_renamed.grp
       and o.subject = subject_renamed.was
    on conflict do nothing;
    delete from public.own_subjects o
     where not o.added and o.level = subject_renamed.level and o.grp is not distinct from subject_renamed.grp
       and o.subject = subject_renamed.was;
  end if;
end;
$$;
revoke all on function app.subject_renamed(text, text, text, text, text, text) from public, anon, authenticated;

create or replace function public.save_timetable_session(level text, grp text, session jsonb)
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
  was public.timetable_sessions;
begin
  perform app.needs_timetable(save_timetable_session.level, save_timetable_session.grp);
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
    select * into was from public.timetable_sessions s where s.id = s_id and s.timetable = t_id;
    update public.timetable_sessions s
       set day = s_day, starts = s_from, ends = s_to, subject = s_subject, kind = s_kind, room = s_room, weeks = s_weeks
     where s.id = s_id and s.timetable = t_id;
    if not found then
      raise exception 'No such session' using errcode = 'P0002';
    end if;
    perform app.subject_renamed(save_timetable_session.level, save_timetable_session.grp, was.subject, was.kind, s_subject, s_kind);
  end if;
  return s_id;
end;
$$;

create or replace function public.delete_timetable_session(session uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  t_id uuid;
  its public.timetables;
begin
  select t.* into its from public.timetables t
    join public.timetable_sessions s on s.timetable = t.id where s.id = delete_timetable_session.session;
  if its.id is null then
    perform app.edits_timetables();
  else
    perform app.needs_timetable(its.level, its.grp);
  end if;
  delete from public.timetable_sessions s where s.id = delete_timetable_session.session returning s.timetable into t_id;
  if t_id is null then
    raise exception 'No such session' using errcode = 'P0002';
  end if;
  update public.timetables t set updated_at = now() where t.id = t_id;
end;
$$;

create or replace function public.copy_timetable(from_level text, from_grp text, to_level text, to_grp text)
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
  perform app.needs_timetable(copy_timetable.to_level, copy_timetable.to_grp);
  -- From one they see.
  if copy_timetable.from_level is not null and not coalesce(app.holds((select auth.uid()), 'schedules', false, null), false) then
    perform app.needs_timetable(copy_timetable.from_level, copy_timetable.from_grp);
  end if;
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

-- Who may change a group's timetable, or a whole level's (no group), beside those with the
-- power: `[{id, name, username, level}]`, `level` for those who have the whole level.
-- Only who changes all of them sees it. Errors: 42501.
create function public.timetable_editors_of(level text, grp text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.edits_timetables();
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name, 'username', p.username,
             'level', case when e.grp is null and timetable_editors_of.grp is not null then true end))
             order by e.grp nulls first, lower(p.full_name), p.id)
      from public.timetable_editors e join public.profiles p on p.id = e.person and p.closed_at is null
     where e.level = timetable_editors_of.level
       and (e.grp is not distinct from timetable_editors_of.grp or e.grp is null)), '[]'::jsonb);
end;
$$;
comment on function public.timetable_editors_of(text, text) is 'P7.09: who may change this timetable without the schedules power.';
revoke all on function public.timetable_editors_of(text, text) from public, anon, service_role;
grant execute on function public.timetable_editors_of(text, text) to authenticated;

-- These people, and nobody else, may change it; the new ones get a note. Only who changes all
-- the timetables gives this. Errors: 42501, P0002 (no such group, or someone who left).
create function public.set_timetable_editors(level text, grp text, people uuid[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  given uuid[] := coalesce(set_timetable_editors.people, '{}');
begin
  perform app.edits_timetables();
  if not exists (select 1 from app.school_groups() s
                  where s.level = set_timetable_editors.level
                    and (set_timetable_editors.grp is null or s.grp = set_timetable_editors.grp)) then
    raise exception 'No such group' using errcode = 'P0002';
  end if;
  if exists (select 1 from unnest(given) as g (id)
              where not exists (select 1 from public.profiles p where p.id = g.id and p.closed_at is null)) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  delete from public.timetable_editors e
   where e.level = set_timetable_editors.level and e.grp is not distinct from set_timetable_editors.grp
     and e.person <> all (given);
  with new as (
    insert into public.timetable_editors (person, level, grp, given_by)
    select distinct g.id, set_timetable_editors.level, set_timetable_editors.grp, me from unnest(given) as g (id)
    on conflict do nothing returning person)
  insert into public.inbox_notes (person, kind, data)
  select n.person, 'powers_given', jsonb_build_object('by', me) from new n where n.person <> me;
end;
$$;
comment on function public.set_timetable_editors(text, text, uuid[]) is 'P7.09: who may change this timetable without the schedules power.';
revoke all on function public.set_timetable_editors(text, text, uuid[]) from public, anon, service_role;
grant execute on function public.set_timetable_editors(text, text, uuid[]) to authenticated;

-- The groups of a level ------------------------------------------------------------------

-- A locked answer changes as before, or follows its group's new name without counting as a change.
create or replace function app.keep_locked_answers()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  if coalesce(current_setting('app.group_renamed', true), '') = 'yes' then
    return new;
  end if;
  if new.value is distinct from old.value then
    if (select locks from public.profile_questions where id = old.question) and not old.unlocked then
      raise exception 'This answer is locked.' using errcode = 'P0423', hint = 'locked';
    end if;
    new.unlocked := false;
    new.answered_at := now();
  end if;
  return new;
end;
$$;

-- The groups of a level, whole and in order: `[{was?, name}]`, `was` being what a group is
-- called now. A renamed group keeps its timetable, its dates, who may change it and the people
-- in it. One left out goes with them, and its people are asked for their group again: when it
-- has people or sessions it must be among `sure`. The first groups of a level that had one
-- timetable for everyone each start with it.
-- Errors: 42501, P0002 (no such level, or a group that isn't there any more), 23505 (the same
-- name twice), 22023 (no name, too long, or one that isn't among `sure`).
create function public.save_level_groups(level text, groups jsonb, sure text[] default '{}')
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  lv text := save_level_groups.level;
  level_q uuid;
  group_q uuid;
  had text[];
  kept text[];
  names text[];
  gone text[];
  whole uuid;
  moves jsonb;
begin
  perform app.edits_timetables();
  select q.id into group_q from public.profile_questions q where q.key = 'group' for update;
  select q.id into level_q from public.profile_questions q where q.key = 'level';
  select coalesce(array_agg(s.grp order by s.sort) filter (where s.grp is not null), '{}') into had
    from app.school_groups() s where s.level = lv;
  if group_q is null or not exists (select 1 from app.school_groups() s where s.level = lv) then
    raise exception 'No such level' using errcode = 'P0002';
  end if;
  select coalesce(array_agg(app.typed(x.o ->> 'name') order by x.n), '{}'),
         coalesce(array_agg(app.typed(x.o ->> 'was') order by x.n) filter (where app.typed(x.o ->> 'was') is not null), '{}'),
         coalesce(jsonb_agg(jsonb_build_object('was', app.typed(x.o ->> 'was'), 'name', app.typed(x.o ->> 'name')))
                  filter (where app.typed(x.o ->> 'was') <> app.typed(x.o ->> 'name')), '[]'::jsonb)
    into names, kept, moves
    from jsonb_array_elements(coalesce(save_level_groups.groups, '[]')) with ordinality as x (o, n);
  if exists (select 1 from unnest(names) as n (v) where n.v is null or length(n.v) > 40 or strpos(n.v, '\') > 0) then
    raise exception 'A group needs a name of 40 letters at most' using errcode = '22023', hint = 'name';
  end if;
  if (select count(distinct lower(n.v)) from unnest(names) as n (v)) < cardinality(names)
     or (select count(distinct k.v) from unnest(kept) as k (v)) < cardinality(kept) then
    raise exception 'Two groups have the same name' using errcode = '23505';
  end if;
  if not kept <@ had then
    raise exception 'A group isn''t there any more' using errcode = 'P0002';
  end if;
  gone := array(select h.v from unnest(had) as h (v) where h.v <> all (kept));
  if exists (
    select 1 from unnest(gone) as g (v)
     where g.v <> all (coalesce(save_level_groups.sure, '{}'))
       and (exists (select 1 from public.timetables t join public.timetable_sessions s on s.timetable = t.id
                     where t.level = lv and t.grp = g.v)
         or exists (select 1 from public.profile_answers a join public.profile_answers l on l.person = a.person and l.question = level_q
                     join public.profiles p on p.id = a.person and p.closed_at is null
                     where a.question = group_q and a.value #>> '{}' = g.v and l.value #>> '{}' = lv))) then
    raise exception 'A group with people or sessions goes only when asked for' using errcode = '22023', hint = 'sure';
  end if;

  -- Before the others are renamed: one of them may take a name that goes.
  delete from public.profile_answers a using public.profile_answers l
   where a.question = group_q and a.value #>> '{}' = any (gone)
     and l.person = a.person and l.question = level_q and l.value #>> '{}' = lv;
  delete from public.timetables t where t.level = lv and t.grp = any (gone);
  delete from public.year_periods p where p.level = lv and p.grp = any (gone);
  delete from public.timetable_editors e where e.level = lv and e.grp = any (gone);
  delete from public.own_subjects o where o.level = lv and o.grp = any (gone);
  -- A timetable left from a group that went before now, when its name comes back.
  delete from public.timetables t where t.level = lv and t.grp is not null and t.grp <> all (had) and t.grp = any (names)
     and not exists (select 1 from public.timetable_sessions s where s.timetable = t.id);

  -- By a name nobody can type first, so two groups can swap theirs.
  if moves <> '[]'::jsonb then
    update public.timetables t set grp = '\' || (m.o ->> 'name') from jsonb_array_elements(moves) as m (o) where t.level = lv and t.grp = m.o ->> 'was';
    update public.timetables t set grp = substr(t.grp, 2) where t.level = lv and t.grp like '\\%';
    update public.timetable_editors t set grp = '\' || (m.o ->> 'name') from jsonb_array_elements(moves) as m (o) where t.level = lv and t.grp = m.o ->> 'was';
    update public.timetable_editors t set grp = substr(t.grp, 2) where t.level = lv and t.grp like '\\%';
    update public.own_subjects t set grp = '\' || (m.o ->> 'name') from jsonb_array_elements(moves) as m (o) where t.level = lv and t.grp = m.o ->> 'was';
    update public.own_subjects t set grp = substr(t.grp, 2) where t.level = lv and t.grp like '\\%';
    update public.year_periods t set grp = m.o ->> 'name' from jsonb_array_elements(moves) as m (o) where t.level = lv and t.grp = m.o ->> 'was';
  end if;

  -- The list first: an answer that isn't in it is taken away when it is saved.
  update public.profile_questions q
     set options = coalesce((select jsonb_agg(x.o order by x.n) from jsonb_array_elements(coalesce(q.options, '[]')) with ordinality as x (o, n)
                              where x.o ->> 'for' is distinct from lv), '[]'::jsonb)
                || coalesce((select jsonb_agg(jsonb_build_object('value', n.v, 'for', lv, 'en', n.v) order by n.i)
                               from unnest(names) with ordinality as n (v, i)), '[]'::jsonb)
   where q.id = group_q;
  -- The same group under another name: a locked answer follows it, and stays locked.
  perform set_config('app.group_renamed', 'yes', true);
  update public.profile_answers a set value = m.o -> 'name'
    from jsonb_array_elements(moves) as m (o), public.profile_answers l
   where a.question = group_q and a.value #>> '{}' = m.o ->> 'was'
     and l.person = a.person and l.question = level_q and l.value #>> '{}' = lv;
  perform set_config('app.group_renamed', '', true);

  -- The level's own timetable goes to its first groups.
  select t.id into whole from public.timetables t where t.level = lv and t.grp is null;
  if whole is not null and cardinality(names) > 0 then
    insert into public.timetables (level, grp)
      select lv, n.v from unnest(names) as n (v) on conflict (level, grp) do nothing;
    insert into public.timetable_sessions (timetable, day, starts, ends, subject, kind, room, weeks)
    select t.id, s.day, s.starts, s.ends, s.subject, s.kind, s.room, s.weeks
      from public.timetables t cross join public.timetable_sessions s
     where t.level = lv and t.grp = any (names) and s.timetable = whole
       and not exists (select 1 from public.timetable_sessions x where x.timetable = t.id);
    delete from public.timetables t where t.id = whole;
  end if;
end;
$$;
comment on function public.save_level_groups(text, jsonb, text[]) is 'P7.09: a level''s groups, the same list as the profile question "group"; a renamed one keeps everything.';
revoke all on function public.save_level_groups(text, jsonb, text[]) from public, anon, service_role;
grant execute on function public.save_level_groups(text, jsonb, text[]) to authenticated;

-- One's own subjects ---------------------------------------------------------------------

-- People's weeks as before, without the subjects they took out, with those they added from
-- another group, whose own holidays and exams then count.
drop function app.week_pieces(uuid[], date, date);
create function app.week_pieces(people uuid[], from_day date, to_day date)
returns table (person uuid, day date, starts time, ends time, state text, subject text, kind text,
               room text, label text, own uuid, weekly boolean, from_level text, from_grp text)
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
           s.subject, s.kind, s.room, null::text as label, null::uuid as own, s.weeks = 'every' as weekly,
           t.added_level as from_level, t.added_grp as from_grp
      from (
        select w.id, t.id as timetable, t.level, t.grp, null::text as only_subject, null::text as only_kind,
               null::text as added_level, null::text as added_grp
          from who w join public.timetables t on t.level = w.level and t.grp is not distinct from w.grp
        union all
        -- What they added from another group; once it is theirs, it is there already.
        select w.id, t.id, t.level, t.grp, a.subject, coalesce(a.kind, ''), t.level, t.grp
          from who w join public.own_subjects a on a.person = w.id and a.added
          join public.timetables t on t.level = a.level and t.grp is not distinct from a.grp
         where (a.level, a.grp) is distinct from (w.level, w.grp)) t
      join who w on w.id = t.id
      join public.timetable_sessions s on s.timetable = t.timetable
       and (t.only_subject is null or (s.subject = t.only_subject and coalesce(s.kind, '') = t.only_kind))
      join days d on d.n = s.day and (s.weeks = 'every' or (s.weeks = 'odd') = d.odd)
     where not exists (
       select 1 from public.year_periods p
        where p.kind in ('none', 'exams') and d.day between p.from_day and p.to_day
          and (p.level is null or p.level = t.level) and (p.grp is null or p.grp = t.grp))
       -- Taken out of their week.
       and (t.added_level is not null or not exists (
         select 1 from public.own_subjects x
          where x.person = w.id and not x.added and x.subject = s.subject
            and x.level = t.level and x.grp is not distinct from t.grp))
    union all
    select o.person, d.day, case when o.on_week is null then 1 else 2 end, o.changed_at, o.starts, o.ends, o.kind,
           null, null, null, o.label, o.id, o.on_week is null, null, null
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
         s.state, s.subject, s.kind, s.room, s.label, s.own, s.weekly, s.from_level, s.from_grp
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
             or exists (select 1 from public.own_subjects o where o.person = w.id)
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

create or replace function public.schedule_week(day date, person uuid default null)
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
    -- What they took out of their week, and what they added to it.
    'out', case when edits then (
      select jsonb_agg(jsonb_build_object('id', o.id, 'subject', o.subject) order by lower(o.subject), o.id)
        from public.own_subjects o where o.person = target and not o.added
         and o.level = p_level and o.grp is not distinct from p_group) end,
    'added', case when edits then (
      select jsonb_agg(jsonb_build_object('id', o.id, 'level', o.level, 'group', o.grp, 'subject', o.subject, 'kind', o.kind)
               order by lower(o.subject), o.kind, o.id)
        from public.own_subjects o where o.person = target and o.added) end,
    'periods', coalesce((
      select jsonb_agg(jsonb_build_object('name', p.name, 'kind', p.kind, 'about', p.about,
               'from', to_char(p.from_day, 'YYYY-MM-DD'), 'to', to_char(p.to_day, 'YYYY-MM-DD'))
               order by p.from_day, p.to_day, p.id)
        from public.year_periods p
       where p.from_day <= week + 6 and p.to_day >= week
         and (p.level is null or p.level = p_level) and (p.grp is null or p.grp = p_group)), '[]'::jsonb),
    'pieces', coalesce((
      select jsonb_agg(jsonb_build_object('day', x.day - week, 'from', to_char(x.starts, 'HH24:MI'), 'to', to_char(x.ends, 'HH24:MI'),
               'state', x.state, 'level', x.from_level, 'group', x.from_grp, 'subject', x.subject, 'kind', x.kind, 'room', x.room,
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

-- Every group's subjects, to add one: the timetables themselves, which say nothing of anyone.
-- For anyone with an account. Errors: 42501.
create function public.group_subjects()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from public.profiles p where p.id = (select auth.uid()) and p.closed_at is null) then
    raise exception 'Subjects need an account' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('level', s.level, 'group', s.grp, 'sessions', (
             select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                      'id', x.id, 'day', x.day, 'from', to_char(x.starts, 'HH24:MI'), 'to', to_char(x.ends, 'HH24:MI'),
                      'subject', x.subject, 'kind', x.kind, 'room', x.room, 'weeks', x.weeks))
                      order by x.day, x.starts, x.ends, x.id)
               from public.timetables t join public.timetable_sessions x on x.timetable = t.id
              where t.level = s.level and t.grp is not distinct from s.grp))) order by s.sort)
      from app.school_groups() s), '[]'::jsonb);
end;
$$;
comment on function public.group_subjects() is 'P7.10: every group''s default week, to add a subject of it to one''s own.';
revoke all on function public.group_subjects() from public, anon, service_role;
grant execute on function public.group_subjects() to authenticated;

-- A subject of their group's timetable leaves their own week for good; answers its id, to put
-- it back. Errors: 42501, P0002 (their group has no such subject).
create function public.take_out_subject(subject text)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  p_level text;
  p_group text;
  made uuid;
begin
  if not exists (select 1 from public.profiles p where p.id = me and p.closed_at is null) then
    raise exception 'A week needs an account' using errcode = '42501';
  end if;
  select max(a.value #>> '{}') filter (where q.key = 'level'), max(a.value #>> '{}') filter (where q.key = 'group')
    into p_level, p_group
    from public.profile_answers a join public.profile_questions q on q.id = a.question
   where a.person = me and q.key in ('level', 'group');
  if not exists (select 1 from public.timetables t join public.timetable_sessions s on s.timetable = t.id
                  where t.level = p_level and t.grp is not distinct from p_group and s.subject = take_out_subject.subject) then
    raise exception 'No such subject' using errcode = 'P0002';
  end if;
  insert into public.own_subjects (person, level, grp, subject, added)
  values (me, p_level, p_group, take_out_subject.subject, false)
  on conflict (person, level, grp, subject, kind, added) do update set subject = excluded.subject
  returning id into made;
  return made;
end;
$$;
comment on function public.take_out_subject(text) is 'P7.10: a subject one doesn''t take leaves one''s own week.';
revoke all on function public.take_out_subject(text) from public, anon, service_role;
grant execute on function public.take_out_subject(text) to authenticated;

-- Subjects of another group come into their own week: `[{subject, kind?}]`.
-- Errors: 42501, P0002 (no such group or subject), 22023 (none, or their own group).
create function public.add_subjects(level text, grp text, subjects jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
begin
  if not exists (select 1 from public.profiles p where p.id = me and p.closed_at is null) then
    raise exception 'A week needs an account' using errcode = '42501';
  end if;
  if coalesce(jsonb_typeof(add_subjects.subjects), '') <> 'array' or jsonb_array_length(add_subjects.subjects) not between 1 and 60 then
    raise exception 'No subject to add' using errcode = '22023';
  end if;
  if exists (
    select 1 from (
      select max(a.value #>> '{}') filter (where q.key = 'level') as level, max(a.value #>> '{}') filter (where q.key = 'group') as grp
        from public.profile_answers a join public.profile_questions q on q.id = a.question
       where a.person = me and q.key in ('level', 'group')) w
     where w.level = add_subjects.level and w.grp is not distinct from add_subjects.grp) then
    raise exception 'These are in their week already' using errcode = '22023';
  end if;
  if exists (
    select 1 from jsonb_array_elements(add_subjects.subjects) as x (o)
     where not exists (
       select 1 from public.timetables t join public.timetable_sessions s on s.timetable = t.id
        where t.level = add_subjects.level and t.grp is not distinct from add_subjects.grp
          and s.subject = x.o ->> 'subject' and s.kind is not distinct from x.o ->> 'kind')) then
    raise exception 'No such subject' using errcode = 'P0002';
  end if;
  insert into public.own_subjects (person, level, grp, subject, kind, added)
  select distinct me, add_subjects.level, add_subjects.grp, x.o ->> 'subject', x.o ->> 'kind', true
    from jsonb_array_elements(add_subjects.subjects) as x (o)
  on conflict do nothing;
end;
$$;
comment on function public.add_subjects(text, text, jsonb) is 'P7.10: subjects of another group''s timetable come into one''s own week.';
revoke all on function public.add_subjects(text, text, jsonb) from public, anon, service_role;
grant execute on function public.add_subjects(text, text, jsonb) to authenticated;

-- Puts back what they took out, or takes away what they added. Errors: P0002 (already done).
create function public.undo_own_subject(own uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  delete from public.own_subjects o where o.id = undo_own_subject.own and o.person = (select auth.uid());
  if not found then
    raise exception 'No such change' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.undo_own_subject(uuid) is 'P7.10: a subject taken out comes back, or an added one goes.';
revoke all on function public.undo_own_subject(uuid) from public, anon, service_role;
grant execute on function public.undo_own_subject(uuid) to authenticated;
