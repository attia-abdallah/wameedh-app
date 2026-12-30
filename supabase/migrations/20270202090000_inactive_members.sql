-- P8.02 Inactive members, P8.03 Active again, P8.04 Reliability record (vision 6.3, 7.7; R138).
-- * Inactive: no check-in and no task done for the window (one semester to start with), and
--   no title given since. Nothing happens on its own: whoever gives titles takes them off.
-- * Only the titles of taking part come off here (Member, Media team, Mentor for the club...).
--   Whoever holds a board title, Teacher or one with every power is never listed: those are
--   the handover's, and nobody expects a teacher to check in.
-- * What was taken off is kept, so it can be undone, and given back once they are active again.
-- * The record is read from the attendance; correcting it is mark_attendance, already logged.
-- Errors: 42501, 22023, P0002.

create table app.inactivity (
  one boolean primary key default true check (one),
  months int not null default 6 check (months in (3, 6, 12))
);
comment on table app.inactivity is 'P8.02: after how long without a check-in or a task someone is inactive; 6 is one semester.';
insert into app.inactivity default values;
alter table app.inactivity enable row level security;
revoke all on app.inactivity from public, anon, authenticated;

create table public.titles_taken (
  id uuid primary key default app.uuid_v7(),
  -- What was taken off in one go, for Undo.
  batch uuid not null,
  person uuid not null references public.profiles (id) on delete cascade,
  title uuid not null references public.titles (id) on delete cascade,
  since timestamptz not null,
  lasts text not null,
  granted_by uuid references public.profiles (id) on delete set null,
  at timestamptz not null default now(),
  by uuid references public.profiles (id) on delete set null,
  constraint titles_taken_once unique (person, title)
);
create index titles_taken_batch on public.titles_taken (batch);
create index titles_taken_title on public.titles_taken (title);
create index titles_taken_granted_by on public.titles_taken (granted_by);
create index titles_taken_by on public.titles_taken (by);
comment on table public.titles_taken is 'P8.03: the titles taken off inactive members, to give back; read and written by the functions only.';
alter table public.titles_taken enable row level security;
revoke all on public.titles_taken from anon, authenticated;

create function app.title_lapses(t public.titles)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select not (t).all_powers and not (t).on_board
     and coalesce((t).builtin, '') not in ('app_admin', 'president', 'chairman', 'board_member', 'teacher');
$$;

-- What someone did: a check-in, a workshop's task handed in, a club task done. `place` is the
-- workshop; a club task's title is only for its people, so it isn't said.
create function app.signs_of(person uuid)
returns table (kind text, at timestamptz, place text)
language sql
stable
security definer
set search_path = ''
as $$
  select 'check_in', t.at, w.name
    from public.workshop_attendance t
    join public.workshop_sessions s on s.id = t.session
    join public.workshops w on w.id = s.workshop
   where t.person = signs_of.person and t.status = 'present' and t.at is not null
  union all
  select 'handed_in', k.handed_at, w.name
    from public.task_work k
    join public.workshop_tasks j on j.id = k.task
    join public.workshops w on w.id = j.workshop
   where (k.person = signs_of.person or k.people @> array[signs_of.person]) and k.handed_at is not null
  union all
  select 'task_done', c.done_at, null
    from public.tasks c
   where c.done_at is not null
     and (exists (select 1 from public.task_people p where p.task = c.id and p.person = signs_of.person and p.took)
       or exists (select 1 from public.task_to o where o.task = c.id and o.person = signs_of.person));
$$;

create function app.reads_inactive()
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.holds(me, 'people', false, null)
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'Inactive members needs the people power' using errcode = '42501';
  end if;
end;
$$;

create function public.inactive_members()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  span int := (select i.months from app.inactivity i);
  before timestamptz := now() - make_interval(months => span);
begin
  perform app.reads_inactive();
  return jsonb_build_object(
    'months', span,
    'may', app.holds(me, 'titles', true, null),
    'inactive', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.full_name, 'photo', nullif(p.photo is not null, false),
               'titles', h.titles,
               'checked', left(app.clock(a.checked), 10), 'task', left(app.clock(a.task), 10),
               'may', app.may_grant_to(p.id)))
             order by greatest(a.checked, a.task) desc nulls last, lower(p.full_name), p.id)
        from public.profiles p
        join lateral (
          select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin)) order by t.sort desc, t.name) as titles,
                 max(x.since) as given, bool_and(app.title_lapses(t)) as lapse
            from public.title_holders x join public.titles t on t.id = x.title
           where x.person = p.id and x.event is null) h on h.lapse and h.given < before
        cross join lateral (
          select max(g.at) filter (where g.kind = 'check_in') as checked,
                 max(g.at) filter (where g.kind <> 'check_in') as task
            from app.signs_of(p.id) g) a
       where p.closed_at is null and coalesce(greatest(a.checked, a.task), '-infinity') < before), '[]'::jsonb),
    'again', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.full_name, 'photo', nullif(p.photo is not null, false),
               'titles', k.titles, 'taken', left(app.clock(k.at), 10),
               'did', s.kind, 'day', left(app.clock(s.at), 10), 'place', s.place,
               'may', app.may_grant_to(p.id)))
             order by s.at desc, lower(p.full_name), p.id)
        from public.profiles p
        join lateral (
          select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin)) order by t.sort desc, t.name) as titles,
                 max(x.at) as at
            from public.titles_taken x join public.titles t on t.id = x.title
           where x.person = p.id and not exists (
             select 1 from public.title_holders o where o.person = p.id and o.title = x.title and o.event is null)) k on k.titles is not null
        join lateral (select g.kind, g.at, g.place from app.signs_of(p.id) g where g.at > k.at order by g.at desc limit 1) s on true
       where p.closed_at is null), '[]'::jsonb));
end;
$$;
comment on function public.inactive_members() is 'P8.02, P8.03: who did nothing for the window, and whose titles were taken off and came back.';

create function public.set_inactive_after(months int)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  was int := (select i.months from app.inactivity i);
begin
  if me is null or not app.holds(me, 'titles', true, null) then
    raise exception 'This needs the titles power (edit)' using errcode = '42501';
  end if;
  if set_inactive_after.months is null or set_inactive_after.months not in (3, 6, 12) then
    raise exception 'Not a window' using errcode = '22023';
  end if;
  if was = set_inactive_after.months then return; end if;
  update app.inactivity set months = set_inactive_after.months where one;
  insert into app.audit_log (actor, action, subject, row_id, old, new)
  values (me, 'update', 'inactivity', 'months', jsonb_build_object('months', was), jsonb_build_object('months', set_inactive_after.months));
end;
$$;
comment on function public.set_inactive_after(int) is 'P8.02: after how many months someone is inactive.';

-- people: [{"person": uuid, "titles": [uuid]}]. Gives what Undo needs.
create function public.take_inactive_titles(people jsonb)
returns uuid
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  this uuid := app.uuid_v7();
  x jsonb;
  who uuid;
  gone uuid[];
begin
  if me is null or not app.holds(me, 'titles', true, null) then
    raise exception 'This needs the titles power (edit)' using errcode = '42501';
  end if;
  if people is null or jsonb_typeof(people) <> 'array' or jsonb_array_length(people) not between 1 and 1000 then
    raise exception 'Nobody chosen' using errcode = '22023';
  end if;
  for x in select * from jsonb_array_elements(people) loop
    who := (x ->> 'person')::uuid;
    gone := array(select distinct e::uuid from jsonb_array_elements_text(coalesce(x -> 'titles', '[]')) e);
    if who is null or cardinality(gone) = 0 then
      raise exception 'Nothing to take off' using errcode = '22023';
    end if;
    if not app.may_grant_to(who) then
      raise exception 'Not a person whose titles you change' using errcode = '42501';
    end if;
    if exists (select 1 from public.titles t where t.id = any (gone) and not app.title_lapses(t)) then
      raise exception 'This title does not come off here' using errcode = '42501';
    end if;
    if (select count(*) from public.title_holders h where h.person = who and h.title = any (gone) and h.event is null) <> cardinality(gone) then
      raise exception 'Someone no longer holds it' using errcode = 'P0002';
    end if;
    insert into public.titles_taken as k (batch, person, title, since, lasts, granted_by, by)
    select this, who, h.title, h.since, h.lasts, h.granted_by, me
      from public.title_holders h where h.person = who and h.title = any (gone) and h.event is null
    on conflict on constraint titles_taken_once do update
       set batch = excluded.batch, since = excluded.since, lasts = excluded.lasts,
           granted_by = excluded.granted_by, at = excluded.at, by = excluded.by;
    delete from public.title_holders h where h.person = who and h.title = any (gone) and h.event is null;
  end loop;
  return this;
end;
$$;
comment on function public.take_inactive_titles(jsonb) is 'P8.02: takes the ticked titles off inactive members, and keeps them to give back.';

-- As it was: the day they got each title too.
create function public.undo_inactive_titles(batch uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'titles', true, null) then
    raise exception 'This needs the titles power (edit)' using errcode = '42501';
  end if;
  if not exists (select 1 from public.titles_taken k where k.batch = undo_inactive_titles.batch and k.by = me) then
    raise exception 'Nothing to undo' using errcode = 'P0002';
  end if;
  if exists (select 1 from public.titles_taken k where k.batch = undo_inactive_titles.batch and not app.may_grant_to(k.person)) then
    raise exception 'Not a person whose titles you change' using errcode = '42501';
  end if;
  insert into public.title_holders (person, title, since, lasts, granted_by)
  select k.person, k.title, k.since, k.lasts, k.granted_by from public.titles_taken k where k.batch = undo_inactive_titles.batch
  on conflict do nothing;
  delete from public.titles_taken k where k.batch = undo_inactive_titles.batch;
end;
$$;
comment on function public.undo_inactive_titles(uuid) is 'P8.02: gives back what was just taken off, as it was.';

create function public.give_titles_back(person uuid, titles uuid[])
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  names jsonb;
begin
  if me is null or not app.may_grant_to(give_titles_back.person) then
    raise exception 'This needs the titles power (edit)' using errcode = '42501';
  end if;
  if coalesce(cardinality(give_titles_back.titles), 0) = 0 then
    raise exception 'Nothing to give back' using errcode = '22023';
  end if;
  if exists (select 1 from unnest(give_titles_back.titles) x where not exists (
       select 1 from public.titles_taken k where k.person = give_titles_back.person and k.title = x)) then
    raise exception 'Not a title that was taken off' using errcode = 'P0002';
  end if;
  insert into public.title_holders (person, title, lasts, granted_by)
  select k.person, k.title, k.lasts, me from public.titles_taken k
   where k.person = give_titles_back.person and k.title = any (give_titles_back.titles)
  on conflict do nothing;
  -- The ones left unticked were decided too.
  delete from public.titles_taken k where k.person = give_titles_back.person;
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('name', t.name, 'builtin', t.builtin)) order by t.sort)
    into names from public.titles t where t.id = any (give_titles_back.titles);
  insert into public.inbox_notes (person, kind, data)
  values (give_titles_back.person, 'title_given', jsonb_build_object('titles', names, 'by', me));
end;
$$;
comment on function public.give_titles_back(uuid, uuid[]) is 'P8.03: gives titles back to someone who is active again.';

-- P8.04. Every session they had a place in and that is over, and any they were let in to.
create function public.person_attendance(person uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  opens date := make_date(app.mandate_now(), 9, 1);
begin
  if me is null or not (app.holds(me, 'people', false, null) or app.holds(me, 'attendance', false, null)) then
    raise exception 'This needs the people power' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = person_attendance.person) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  return (
    with every as (
      select s.id, s.workshop, w.name, w.created_by, s.day, s.starts, s.title,
             row_number() over (partition by s.workshop order by s.position, s.id) as n
        from public.workshop_sessions s join public.workshops w on w.id = s.workshop
       where w.published_at is not null
         and (exists (select 1 from public.workshop_applications a where a.workshop = w.id and a.person = person_attendance.person and a.status = 'accepted')
           or exists (select 1 from public.workshop_attendance t join public.workshop_sessions z on z.id = t.session
                       where z.workshop = w.id and t.person = person_attendance.person))
    ),
    mine as (
      select e.*, t.status, t.reason, coalesce(t.let_in, false) as let_in,
             -- Marked by hand another day says nothing of when they came.
             case when t.status = 'present' and (t.at at time zone 'Africa/Algiers')::date = e.day
                  then (t.at at time zone 'Africa/Algiers')::time end as came_at
        from every e left join public.workshop_attendance t on t.session = e.id and t.person = person_attendance.person
       where t.status is not null
          or (e.day < (now() at time zone 'Africa/Algiers')::date
              and exists (select 1 from public.workshop_applications a where a.workshop = e.workshop and a.person = person_attendance.person and a.status = 'accepted'))
    ),
    said as (
      select m.*, m.came_at is not null and m.starts is not null and m.came_at - m.starts > interval '15 minutes' as late from mine m
    )
    select jsonb_build_object(
      'accepted', count(*) filter (where y.day >= opens and not y.let_in),
      'came', count(*) filter (where y.day >= opens and y.status = 'present'),
      'justified', count(*) filter (where y.day >= opens and y.status = 'justified'),
      'absent', count(*) filter (where y.day >= opens and y.status = 'absent'),
      'late', count(*) filter (where y.day >= opens and y.late),
      'events', coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'session', y.id, 'name', y.name, 'n', y.n, 'day', y.day, 'status', y.status, 'reason', y.reason,
          'at', to_char(y.came_at, 'HH24:MI'), 'late', nullif(y.late, false),
          'may', nullif(app.holds(me, 'attendance', true, y.workshop) or coalesce(y.created_by = me, false), false)))
        order by y.day desc, y.starts desc nulls last, y.id), '[]'::jsonb))
      from said y);
end;
$$;
comment on function public.person_attendance(uuid) is 'P8.04: how often someone came where they were accepted, this year, and each session.';

revoke all on function app.title_lapses(public.titles), app.signs_of(uuid), app.reads_inactive(),
  public.inactive_members(), public.set_inactive_after(int), public.take_inactive_titles(jsonb),
  public.undo_inactive_titles(uuid), public.give_titles_back(uuid, uuid[]), public.person_attendance(uuid)
  from public, anon, authenticated;
grant execute on function public.inactive_members(), public.set_inactive_after(int), public.take_inactive_titles(jsonb),
  public.undo_inactive_titles(uuid), public.give_titles_back(uuid, uuid[]), public.person_attendance(uuid) to authenticated;
