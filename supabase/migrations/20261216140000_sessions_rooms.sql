-- P1.15 Sessions and rooms, P1.17 Groups (Figma 453:10131, session editor 453:10378, group
-- editor 758:868, a group's session 792:461; decisions 2026-12-16-workshops-sessions-groups.md).
-- * Rooms are free text; the Room box offers the rooms already used.
-- * Groups keep the sessions' times by default; each has its own room, and rarely a session
--   of its own (another day, time or room: workshop_group_times, which gains a room here).
-- * Where and when something happens, a "slot": a session of a workshop without groups, or
--   each group's version of each session (its own time and room, else the group's room,
--   else the session's, else the workshop's default room).
-- * A room is taken when another slot has it the same day at an overlapping time: another
--   workshop's, or another group's of the same workshop. The editor asks before saving to
--   name who has it; saving refuses it too (23P01), whoever saves.
-- * Other kinds of events (team meetings) join this check when they exist.

alter table public.workshop_group_times
  add column room text check (room is null or length(btrim(room)) between 1 and 40);

create function app.room_slots()
returns table (workshop uuid, grp uuid, room text, day date, starts time, ends time)
language sql
stable
security definer
set search_path = ''
as $$
  select s.workshop, null::uuid, coalesce(s.room, w.default_room), s.day, s.starts, s.ends
    from public.workshop_sessions s
    join public.workshops w on w.id = s.workshop
   where not exists (select 1 from public.workshop_groups g where g.workshop = s.workshop)
  union all
  select g.workshop, g.id, coalesce(t.room, g.room, s.room, w.default_room), coalesce(t.day, s.day),
         coalesce(t.starts, s.starts), coalesce(t.ends, s.ends)
    from public.workshop_groups g
    join public.workshops w on w.id = g.workshop
    join public.workshop_sessions s on s.workshop = g.workshop
    left join public.workshop_group_times t on t.grp = g.id and t.session = s.id;
$$;
revoke all on function app.room_slots() from public, anon, authenticated;

-- Who has the room then: {"name", "group"?, "starts", "ends"}, or null.
create function app.room_clash(this_workshop uuid, this_grp uuid, room text, day date, starts time, ends time)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('name', w.name, 'group', g.name,
           'starts', to_char(o.starts, 'HH24:MI'), 'ends', to_char(o.ends, 'HH24:MI')))
    from app.room_slots() o
    join public.workshops w on w.id = o.workshop
    left join public.workshop_groups g on g.id = o.grp
   where (o.workshop <> this_workshop
          or (o.grp is not null and this_grp is not null and o.grp <> this_grp))
     and o.day = room_clash.day
     and o.starts < room_clash.ends and o.ends > room_clash.starts
     and lower(btrim(o.room)) = lower(btrim(room_clash.room))
   order by o.starts
   limit 1;
$$;
revoke all on function app.room_clash(uuid, uuid, text, date, time, time) from public, anon, authenticated;

-- The first clash of any slot of a workshop, or null.
create function app.workshop_room_clash(w uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select c from (
    select app.room_clash(o.workshop, o.grp, o.room, o.day, o.starts, o.ends) as c
      from app.room_slots() o
     where o.workshop = w and o.room is not null and o.day is not null
       and o.starts is not null and o.ends is not null) x
   where c is not null
   limit 1;
$$;
revoke all on function app.workshop_room_clash(uuid) from public, anon, authenticated;

-- What the session and group editors ask before saving: null when the room is free. grp is
-- the group whose session it is, or null for the session itself.
create function public.room_taken(workshop uuid, grp uuid, room text, day date, starts time, ends time)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(room_taken.workshop);
  if room is null or day is null or starts is null or ends is null then
    return null;
  end if;
  return app.room_clash(room_taken.workshop, room_taken.grp, room_taken.room, room_taken.day,
                        room_taken.starts, room_taken.ends);
end;
$$;
comment on function public.room_taken(uuid, uuid, text, date, time, time) is
  'P1.15, P1.17: who has the room that day at that time, if anyone.';
revoke all on function public.room_taken(uuid, uuid, text, date, time, time) from public, anon;
grant execute on function public.room_taken(uuid, uuid, text, date, time, time) to authenticated;

-- The rooms already used, for the Room box.
create function public.known_rooms()
returns text[]
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(array_agg(r order by lower(r)), '{}')
    from (select distinct on (lower(btrim(x))) btrim(x) as r
            from (select default_room as x from public.workshops
                  union all select room from public.workshop_sessions
                  union all select room from public.workshop_groups
                  union all select room from public.workshop_group_times) u
           where x is not null and (select auth.uid()) is not null) d;
$$;
revoke all on function public.known_rooms() from public, anon;
grant execute on function public.known_rooms() to authenticated;

-- After any change to where or when, every workshop touched must be free of clashes.
create function app.rooms_free()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  w uuid;
begin
  -- save_workshop_groups saves a group, then its own times: it checks once, at its end.
  if current_setting('app.rooms_later', true) = 'on' then
    return null;
  end if;
  for w in
    select distinct x from (
      select case tg_table_name
               when 'workshops' then (to_jsonb(n) ->> 'id')::uuid
               when 'workshop_group_times' then
                 (select g.workshop from public.workshop_groups g where g.id = (to_jsonb(n) ->> 'grp')::uuid)
               else (to_jsonb(n) ->> 'workshop')::uuid
             end as x
        from changed n) y
     where x is not null
  loop
    if app.workshop_room_clash(w) is not null then
      raise exception 'The room is taken then' using errcode = '23P01';
    end if;
  end loop;
  return null;
end;
$$;
revoke all on function app.rooms_free() from public, anon, authenticated;
create trigger workshops_rooms_free_insert after insert on public.workshops
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshops_rooms_free_update after update on public.workshops
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshop_sessions_rooms_free_insert after insert on public.workshop_sessions
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshop_sessions_rooms_free_update after update on public.workshop_sessions
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshop_groups_rooms_free_insert after insert on public.workshop_groups
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshop_groups_rooms_free_update after update on public.workshop_groups
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshop_group_times_rooms_free_insert after insert on public.workshop_group_times
  referencing new table as changed for each statement execute function app.rooms_free();
create trigger workshop_group_times_rooms_free_update after update on public.workshop_group_times
  referencing new table as changed for each statement execute function app.rooms_free();

-- A group's session may have its own room.
create or replace function public.save_workshop_groups(workshop uuid, groups jsonb)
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
  perform set_config('app.rooms_later', 'on', true);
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
      insert into public.workshop_group_times (grp, session, day, starts, ends, room)
      select gid, s.id, nullif(t ->> 'day', '')::date, nullif(t ->> 'starts', '')::time, nullif(t ->> 'ends', '')::time,
             nullif(btrim(t ->> 'room'), '')
        from public.workshop_sessions s
       where s.id = (t ->> 'session')::uuid and s.workshop = save_workshop_groups.workshop;
    end loop;
  end loop;
  delete from public.workshop_groups x
   where x.workshop = save_workshop_groups.workshop and not (x.id = any (keep));
  perform set_config('app.rooms_later', 'off', true);
  if app.workshop_room_clash(save_workshop_groups.workshop) is not null then
    raise exception 'The room is taken then' using errcode = '23P01';
  end if;
end;
$$;

-- The editor shows that room.
create or replace function public.workshop_editor(workshop uuid)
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
                    'ends', to_char(t.ends, 'HH24:MI'), 'room', t.room)))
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
