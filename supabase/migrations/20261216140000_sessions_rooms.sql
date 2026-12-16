-- P1.15 Sessions and rooms (Figma 453:10131, session editor 453:10378, 16 Dec).
-- * Rooms are free text; the Room box lists the rooms already used (a workshop's default
--   room or a session's own), then "Another room" to type one.
-- * A room is taken when another workshop has a session in it the same day at a time
--   that overlaps (the session's own room, or its workshop's default). The editor asks
--   before saving to name who has it ("A103 is taken on Sun 13 Dec from 14:00 to 16:00
--   by …"); saving refuses it too (23P01), whoever saves.
-- * Other kinds of events (team meetings) join this check when they exist.

create function app.room_clash(this_workshop uuid, room text, day date, starts time, ends time)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('name', w.name, 'starts', to_char(s.starts, 'HH24:MI'),
                            'ends', to_char(s.ends, 'HH24:MI'))
    from public.workshop_sessions s
    join public.workshops w on w.id = s.workshop
   where s.workshop <> this_workshop
     and s.day = room_clash.day
     and s.starts < room_clash.ends and s.ends > room_clash.starts
     and lower(btrim(coalesce(s.room, w.default_room))) = lower(btrim(room_clash.room))
   order by s.starts
   limit 1;
$$;
revoke all on function app.room_clash(uuid, text, date, time, time) from public, anon, authenticated;

-- What the session editor asks before saving: null when the room is free.
create function public.room_taken(workshop uuid, room text, day date, starts time, ends time)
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
  return app.room_clash(room_taken.workshop, room_taken.room, room_taken.day, room_taken.starts, room_taken.ends);
end;
$$;
comment on function public.room_taken(uuid, text, date, time, time) is
  'P1.15: who has the room that day at that time, if anyone.';
revoke all on function public.room_taken(uuid, text, date, time, time) from public, anon;
grant execute on function public.room_taken(uuid, text, date, time, time) to authenticated;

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
                  union all select room from public.workshop_sessions) u
           where x is not null and (select auth.uid()) is not null) d;
$$;
revoke all on function public.known_rooms() from public, anon;
grant execute on function public.known_rooms() to authenticated;

create function app.session_room_free()
returns trigger
language plpgsql
set search_path = ''
as $$
declare
  room text := coalesce(new.room, (select w.default_room from public.workshops w where w.id = new.workshop));
begin
  if room is not null and new.day is not null and new.starts is not null and new.ends is not null
     and app.room_clash(new.workshop, room, new.day, new.starts, new.ends) is not null then
    raise exception 'The room is taken then' using errcode = '23P01';
  end if;
  return new;
end;
$$;
create trigger session_room_free before insert or update on public.workshop_sessions
  for each row execute function app.session_room_free();
