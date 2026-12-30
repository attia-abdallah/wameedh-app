-- P1.15, P1.17 A session or a group that is deleted tells its people (Figma 140:12209, 140:12663).
-- * A session still to come: everyone accepted and told so gets a note in Inbox.
-- * A group: its people move to another one, the one with the most room left, and get a note
--   with its room. Without another group they keep their seats at the workshop's own times.
-- * A draft, a past session and people whose result isn't sent yet: nobody is told anything.
do $do$
begin
  if app.note_type('seat') is distinct from 'applied' then raise exception 'note_type is not the one expected'; end if;
end;
$do$;
create or replace function app.note_type(kind text)
returns text
language sql
immutable
set search_path = ''
as $$
  select case when kind in ('result', 'reminder', 'seat', 'session_gone', 'group_gone', 'workshop_message', 'task') then 'applied' end
$$;

-- Who took a seat and knows it, in a posted workshop.
create function app.told_people(w uuid)
returns setof uuid
language sql
stable
set search_path = ''
as $$
  select a.person from public.workshop_applications a join public.workshops x on x.id = a.workshop
   where a.workshop = w and x.published_at is not null and a.status = 'accepted' and a.answered_at is not null
$$;
comment on function app.told_people(uuid) is 'P1.15, P1.17: the accepted people who know it.';
revoke all on function app.told_people(uuid) from public, anon, authenticated;

-- Where the people of a group go when it is deleted: the one with the most seats left, the
-- first of those; one without a number of seats has room for everyone.
create function app.next_group(leaving uuid, among uuid[] default null)
returns uuid
language sql
stable
set search_path = ''
as $$
  select g.id from public.workshop_groups g join public.workshop_groups l on l.id = next_group.leaving and l.workshop = g.workshop
   where g.id <> l.id and (among is null or g.id = any (among))
   order by g.seats - (select count(*) from public.workshop_places p where p.grp = g.id) desc nulls first, g.position
   limit 1
$$;
comment on function app.next_group(uuid, uuid[]) is 'P1.17: the group that takes the people of a deleted one.';
revoke all on function app.next_group(uuid, uuid[]) from public, anon, authenticated;

create function app.session_gone()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  -- The workshop itself is being deleted: there is nothing left to open.
  if not exists (select 1 from public.workshops w where w.id = old.workshop)
     or coalesce(old.ends_day, old.day) < (now() at time zone 'Africa/Algiers')::date then
    return old;
  end if;
  insert into public.inbox_notes (person, kind, data)
  select a.person, 'session_gone', jsonb_strip_nulls(jsonb_build_object('workshop', w.id, 'title', w.name,
           'n', old.position, 'session_title', old.title, 'day', coalesce(t.day, old.day),
           'starts', to_char(coalesce(t.starts, old.starts), 'HH24:MI')))
    from app.told_people(old.workshop) as a (person)
    join public.workshops w on w.id = old.workshop
    left join public.workshop_applications x on x.workshop = w.id and x.person = a.person
    left join public.workshop_places p on p.application = x.id
    left join public.workshop_group_times t on t.grp = p.grp and t.session = old.id;
  return old;
end;
$$;
revoke all on function app.session_gone() from public, anon, authenticated;
create trigger session_gone before delete on public.workshop_sessions for each row execute function app.session_gone();

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.save_workshop_groups(uuid,jsonb)'::regprocedure, 'delete from public.workshop_groups x',
     $b$for gid in select x.id from public.workshop_groups x
              where x.workshop = save_workshop_groups.workshop and not (x.id = any (keep)) loop
    perform app.group_gone(gid, keep);
  end loop;
  delete from public.workshop_groups x$b$),
    ('public.workshop_editor(uuid)'::regprocedure, '''can_edit'', app.edits_workshop(me, w.id),',
     $b$'can_edit', app.edits_workshop(me, w.id),
    'told', (select count(*) from app.told_people(w.id)),$b$),
    ('public.workshop_editor(uuid)'::regprocedure, '''id'', g.id, ''name'', g.name, ''seats'', g.seats, ''room'', g.room,',
     $b$'id', g.id, 'name', g.name, 'seats', g.seats, 'room', g.room,
        'people', (select nullif(count(*), 0) from public.workshop_places p where p.grp = g.id),
        'goes_to', (select n.name from public.workshop_groups n where n.id = app.next_group(g.id)),$b$)) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;

create function app.group_gone(leaving uuid, among uuid[])
returns void
language plpgsql
set search_path = ''
as $$
declare
  target uuid := app.next_group(leaving, among);
  w uuid := (select g.workshop from public.workshop_groups g where g.id = leaving);
begin
  insert into public.inbox_notes (person, kind, data)
  select a.person, 'group_gone', jsonb_strip_nulls(jsonb_build_object('workshop', x.id, 'title', x.name,
           'group', t.name, 'room', coalesce(t.room, x.default_room)))
    from public.workshop_places p
    join public.workshop_applications a on a.id = p.application
    join public.workshops x on x.id = w
    left join public.workshop_groups t on t.id = target
   where p.grp = leaving and a.person in (select app.told_people(w));
  update public.workshop_places p set grp = target, grp_locked = false, team = null, team_locked = false where p.grp = leaving;
end;
$$;
comment on function app.group_gone(uuid, uuid[]) is 'P1.17: before a group is deleted, its people move and are told.';
revoke all on function app.group_gone(uuid, uuid[]) from public, anon, authenticated;
