-- Phase 1, creating workshops: the draft and its parts (P1.11 New workshop, P1.12 Workshop
-- editor, P1.13 Basics, P1.14 Audience, P1.15 Sessions and rooms, P1.17 Groups, P1.18 Seats
-- and closing; vision 7.1 to 7.5).
--
-- * Only the name is needed to create a workshop (7.2). It starts as a draft, seen only by
--   whoever holds the workshops power (club-wide or for this workshop) and its creator.
--   Every other part can wait; a part left empty is a preparation ticket (P1.22, later).
-- * A workshop's id is the "event" of per-event titles and powers (app.holds).
-- * Times are Algeria's: a session has a day, a start and an end (local); closing on a
--   date is a timestamptz.
-- * Closing (P1.18, as drawn): on a date, when seats fill, a set time before session 1,
--   when an organiser closes them, never (drop-in).
-- * The audience is a P0.43 rule (see, apply) stored on the workshop.
-- * Everything is written through the functions below, which check the power.

create table public.workshops (
  id uuid primary key default app.uuid_v7(),
  name text not null check (length(btrim(name)) between 1 and 80),
  summary text check (summary is null or length(btrim(summary)) between 1 and 90),
  description text check (description is null or length(btrim(description)) between 1 and 4000),
  cover uuid references public.files (id) on delete set null,
  artwork uuid references public.files (id) on delete set null,
  audience jsonb,
  default_room text check (default_room is null or length(btrim(default_room)) between 1 and 40),
  seats int check (seats is null or seats between 1 and 5000),
  seats_public boolean not null default false,
  closes text check (closes in ('date', 'seats', 'before_first', 'by_hand', 'never')),
  closes_at timestamptz,
  closes_hours int check (closes_hours is null or closes_hours between 1 and 720),
  closed_by_hand_at timestamptz,
  published_at timestamptz,
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check (closes is distinct from 'date' or closes_at is not null),
  check (closes is distinct from 'before_first' or closes_hours is not null)
);
create unique index workshops_name_key on public.workshops (lower(btrim(name)));
comment on table public.workshops is 'Phase 1: a workshop or event; a draft until published_at.';
alter table public.workshops enable row level security;
revoke all on public.workshops from anon, authenticated;

create table public.workshop_sessions (
  id uuid primary key default app.uuid_v7(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  position int not null,
  title text check (title is null or length(btrim(title)) between 1 and 120),
  day date,
  starts time,
  ends time,
  room text check (room is null or length(btrim(room)) between 1 and 40),
  prepare text check (prepare is null or length(btrim(prepare)) between 1 and 1000),
  check (starts is null or ends is null or ends > starts)
);
create index workshop_sessions_workshop on public.workshop_sessions (workshop, position);
alter table public.workshop_sessions enable row level security;
revoke all on public.workshop_sessions from anon, authenticated;

create table public.workshop_groups (
  id uuid primary key default app.uuid_v7(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  position int not null,
  name text not null check (length(btrim(name)) between 1 and 60),
  seats int check (seats is null or seats between 1 and 5000),
  room text check (room is null or length(btrim(room)) between 1 and 40)
);
create index workshop_groups_workshop on public.workshop_groups (workshop, position);
alter table public.workshop_groups enable row level security;
revoke all on public.workshop_groups from anon, authenticated;

-- A group's own times for a session ("Thu and Sun at 16:00 instead"); rare.
create table public.workshop_group_times (
  grp uuid not null references public.workshop_groups (id) on delete cascade,
  session uuid not null references public.workshop_sessions (id) on delete cascade,
  day date,
  starts time,
  ends time,
  primary key (grp, session),
  check (starts is null or ends is null or ends > starts)
);
alter table public.workshop_group_times enable row level security;
revoke all on public.workshop_group_times from anon, authenticated;

-- Whether a person works on this workshop's draft: the workshops power (view) club-wide or
-- for it, the pictures power (the media team adds the cover and artwork), or its creator.
create function app.works_on(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select person is not null and (
    app.holds(person, 'workshops', false, w)
    or app.holds(person, 'pictures', true, w)
    or exists (select 1 from public.workshops x where x.id = w and x.created_by = person));
$$;
revoke all on function app.works_on(uuid, uuid) from public, anon, authenticated;

-- Whether a person edits the workshop's parts (all but the artwork).
create function app.edits_workshop(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select person is not null and (
    app.holds(person, 'workshops', true, w)
    or exists (select 1 from public.workshops x where x.id = w and x.created_by = person));
$$;
revoke all on function app.edits_workshop(uuid, uuid) from public, anon, authenticated;

create function app.must_edit_workshop(w uuid)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from public.workshops x where x.id = w) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.edits_workshop((select auth.uid()), w) then
    raise exception 'This needs the workshops power' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.must_edit_workshop(uuid) from public, anon, authenticated;

-- P1.11: a draft from a name. Errors: 42501 (no workshops power, edit, club-wide), 22023
-- (no name), 23505 (the name is taken).
create function public.create_workshop(name text)
returns uuid
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  id uuid;
begin
  if me is null or not app.holds(me, 'workshops', true, null) then
    raise exception 'Creating a workshop needs the workshops power' using errcode = '42501';
  end if;
  if create_workshop.name is null or length(btrim(create_workshop.name)) = 0 then
    raise exception 'A workshop needs a name' using errcode = '22023';
  end if;
  insert into public.workshops (name, created_by) values (btrim(create_workshop.name), me)
  returning workshops.id into id;
  return id;
end;
$$;
comment on function public.create_workshop(text) is 'P1.11: creates a draft workshop from its name.';
revoke all on function public.create_workshop(text) from public, anon;
grant execute on function public.create_workshop(text) to authenticated;

-- Every part of one workshop for the editor (P1.12): its fields, sessions, groups, and
-- which parts are filled.
create function public.workshop_editor(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  n_sessions int;
begin
  select * into w from public.workshops x where x.id = workshop_editor.workshop;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.works_on(me, w.id) then
    raise exception 'This draft is for the workshops power' using errcode = '42501';
  end if;
  select count(*) into n_sessions from public.workshop_sessions s where s.workshop = w.id;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id,
    'name', w.name,
    'summary', w.summary,
    'description', w.description,
    'cover', w.cover is not null,
    'artwork', w.artwork is not null,
    'audience', w.audience,
    'default_room', w.default_room,
    'seats', w.seats,
    'seats_public', w.seats_public,
    'closes', w.closes,
    'closes_at', to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'closes_hours', w.closes_hours,
    'published', w.published_at is not null,
    'can_edit', app.edits_workshop(me, w.id),
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', s.id, 'title', s.title, 'day', s.day, 'starts', to_char(s.starts, 'HH24:MI'),
        'ends', to_char(s.ends, 'HH24:MI'), 'room', s.room, 'prepare', s.prepare)) order by s.position)
      from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'groups', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', g.id, 'name', g.name, 'seats', g.seats, 'room', g.room,
        'times', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                    'session', t.session, 'day', t.day, 'starts', to_char(t.starts, 'HH24:MI'),
                    'ends', to_char(t.ends, 'HH24:MI'))))
                  from public.workshop_group_times t where t.grp = g.id))) order by g.position)
      from public.workshop_groups g where g.workshop = w.id), '[]'::jsonb),
    'filled', jsonb_build_object(
      'basics', w.summary is not null and w.description is not null,
      'artwork', w.artwork is not null,
      'audience', w.audience is not null,
      'sessions', n_sessions > 0,
      'seats', w.seats is not null and w.closes is not null)));
end;
$$;
comment on function public.workshop_editor(uuid) is 'P1.12: one workshop''s parts for the editor.';
revoke all on function public.workshop_editor(uuid) from public, anon;
grant execute on function public.workshop_editor(uuid) to authenticated;

-- P1.13 Basics. Empty fields are cleared. Errors: 22023 (no name), 23505 (name taken).
create function public.save_workshop_basics(workshop uuid, name text, summary text, description text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(save_workshop_basics.workshop);
  if save_workshop_basics.name is null or length(btrim(save_workshop_basics.name)) = 0 then
    raise exception 'A workshop needs a name' using errcode = '22023';
  end if;
  update public.workshops w
     set name = btrim(save_workshop_basics.name),
         summary = nullif(btrim(save_workshop_basics.summary), ''),
         description = nullif(btrim(save_workshop_basics.description), ''),
         updated_at = now()
   where w.id = save_workshop_basics.workshop;
end;
$$;
revoke all on function public.save_workshop_basics(uuid, text, text, text) from public, anon;
grant execute on function public.save_workshop_basics(uuid, text, text, text) to authenticated;

-- P1.14 Audience: a P0.43 rule; null goes back to unset.
create function public.save_workshop_audience(workshop uuid, rule jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(save_workshop_audience.workshop);
  if rule is not null and (rule -> 'see' ->> 'mode') not in ('anyone', 'accounts', 'members', 'conditions') then
    raise exception 'Not an audience rule' using errcode = '22023';
  end if;
  update public.workshops w set audience = rule, updated_at = now()
   where w.id = save_workshop_audience.workshop;
end;
$$;
revoke all on function public.save_workshop_audience(uuid, jsonb) from public, anon;
grant execute on function public.save_workshop_audience(uuid, jsonb) to authenticated;

-- P1.15 Sessions and rooms: the default room and the sessions in order. Each is
-- {"id"?, "title", "day", "starts", "ends", "room", "prepare"}; a session left out is
-- deleted. Errors: 22007 (end before start).
create function public.save_workshop_sessions(workshop uuid, default_room text, sessions jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  s jsonb;
  i int := 0;
  keep uuid[] := '{}';
  sid uuid;
begin
  perform app.must_edit_workshop(save_workshop_sessions.workshop);
  update public.workshops w set default_room = nullif(btrim(save_workshop_sessions.default_room), ''), updated_at = now()
   where w.id = save_workshop_sessions.workshop;
  for s in select value from jsonb_array_elements(coalesce(sessions, '[]'::jsonb)) loop
    i := i + 1;
    if nullif(s ->> 'starts', '') is not null and nullif(s ->> 'ends', '') is not null
       and (s ->> 'ends')::time <= (s ->> 'starts')::time then
      raise exception 'A session ends after it starts' using errcode = '22007';
    end if;
    sid := nullif(s ->> 'id', '')::uuid;
    if sid is not null and exists (select 1 from public.workshop_sessions x
                                   where x.id = sid and x.workshop = save_workshop_sessions.workshop) then
      update public.workshop_sessions x set
        position = i,
        title = nullif(btrim(s ->> 'title'), ''),
        day = nullif(s ->> 'day', '')::date,
        starts = nullif(s ->> 'starts', '')::time,
        ends = nullif(s ->> 'ends', '')::time,
        room = nullif(btrim(s ->> 'room'), ''),
        prepare = nullif(btrim(s ->> 'prepare'), '')
      where x.id = sid;
    else
      insert into public.workshop_sessions (workshop, position, title, day, starts, ends, room, prepare)
      values (save_workshop_sessions.workshop, i, nullif(btrim(s ->> 'title'), ''), nullif(s ->> 'day', '')::date,
              nullif(s ->> 'starts', '')::time, nullif(s ->> 'ends', '')::time,
              nullif(btrim(s ->> 'room'), ''), nullif(btrim(s ->> 'prepare'), ''))
      returning id into sid;
    end if;
    keep := keep || sid;
  end loop;
  delete from public.workshop_sessions x
   where x.workshop = save_workshop_sessions.workshop and not (x.id = any (keep));
end;
$$;
revoke all on function public.save_workshop_sessions(uuid, text, jsonb) from public, anon;
grant execute on function public.save_workshop_sessions(uuid, text, jsonb) to authenticated;

-- P1.17 Groups, in order: {"id"?, "name", "seats", "room", "times": [{"session", "day",
-- "starts", "ends"}]}; a group left out is deleted. Errors: 22023 (a group without a
-- name), 22007 (end before start).
create function public.save_workshop_groups(workshop uuid, groups jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  g jsonb;
  t jsonb;
  i int := 0;
  keep uuid[] := '{}';
  gid uuid;
begin
  perform app.must_edit_workshop(save_workshop_groups.workshop);
  for g in select value from jsonb_array_elements(coalesce(groups, '[]'::jsonb)) loop
    i := i + 1;
    if length(btrim(coalesce(g ->> 'name', ''))) = 0 then
      raise exception 'A group needs a name' using errcode = '22023';
    end if;
    gid := nullif(g ->> 'id', '')::uuid;
    if gid is not null and exists (select 1 from public.workshop_groups x
                                   where x.id = gid and x.workshop = save_workshop_groups.workshop) then
      update public.workshop_groups x set position = i, name = btrim(g ->> 'name'),
        seats = nullif(g ->> 'seats', '')::int, room = nullif(btrim(g ->> 'room'), '')
      where x.id = gid;
    else
      insert into public.workshop_groups (workshop, position, name, seats, room)
      values (save_workshop_groups.workshop, i, btrim(g ->> 'name'), nullif(g ->> 'seats', '')::int,
              nullif(btrim(g ->> 'room'), ''))
      returning id into gid;
    end if;
    keep := keep || gid;
    delete from public.workshop_group_times x where x.grp = gid;
    for t in select value from jsonb_array_elements(coalesce(g -> 'times', '[]'::jsonb)) loop
      if nullif(t ->> 'starts', '') is not null and nullif(t ->> 'ends', '') is not null
         and (t ->> 'ends')::time <= (t ->> 'starts')::time then
        raise exception 'A session ends after it starts' using errcode = '22007';
      end if;
      insert into public.workshop_group_times (grp, session, day, starts, ends)
      select gid, s.id, nullif(t ->> 'day', '')::date, nullif(t ->> 'starts', '')::time, nullif(t ->> 'ends', '')::time
        from public.workshop_sessions s
       where s.id = (t ->> 'session')::uuid and s.workshop = save_workshop_groups.workshop;
    end loop;
  end loop;
  delete from public.workshop_groups x
   where x.workshop = save_workshop_groups.workshop and not (x.id = any (keep));
end;
$$;
revoke all on function public.save_workshop_groups(uuid, jsonb) from public, anon;
grant execute on function public.save_workshop_groups(uuid, jsonb) to authenticated;

-- P1.18 Seats and closing. Errors: 22023 (no seats, or a closing without its date or
-- hours).
create function public.save_workshop_seats(workshop uuid, seats int, seats_public boolean, closes text,
                                           closes_at timestamptz, closes_hours int)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(save_workshop_seats.workshop);
  if save_workshop_seats.seats is null or save_workshop_seats.seats < 1 then
    raise exception 'A workshop needs at least one seat' using errcode = '22023';
  end if;
  if save_workshop_seats.closes not in ('date', 'seats', 'before_first', 'by_hand', 'never')
     or (save_workshop_seats.closes = 'date' and save_workshop_seats.closes_at is null)
     or (save_workshop_seats.closes = 'before_first' and save_workshop_seats.closes_hours is null) then
    raise exception 'Say when applications close' using errcode = '22023';
  end if;
  update public.workshops w set
    seats = save_workshop_seats.seats,
    seats_public = coalesce(save_workshop_seats.seats_public, false),
    closes = save_workshop_seats.closes,
    closes_at = case when save_workshop_seats.closes = 'date' then save_workshop_seats.closes_at end,
    closes_hours = case when save_workshop_seats.closes = 'before_first' then save_workshop_seats.closes_hours end,
    updated_at = now()
  where w.id = save_workshop_seats.workshop;
end;
$$;
revoke all on function public.save_workshop_seats(uuid, int, boolean, text, timestamptz, int) from public, anon;
grant execute on function public.save_workshop_seats(uuid, int, boolean, text, timestamptz, int) to authenticated;
