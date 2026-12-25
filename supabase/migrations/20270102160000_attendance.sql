-- P2.06 Scanner, P2.07 Check in by hand, P2.08 Attendance (vision 7.7, 7.3, 17.3; R51).
-- * The QR on a card and on every ticket holds "W-0142.<secret>": the number alone can be
--   guessed, the secret can't. The scanner keeps the accepted list with a hash of each
--   secret, so it checks a QR with no connection, and nobody can make a QR from the list.
-- * Check-ins made offline are sent later, with the time they were made. Sending twice
--   changes nothing: the first check-in of someone in a session stays.
-- * Someone who isn't accepted is only let in when the person at the door says so.
-- * Scanning for a group puts in it whoever has no group. Someone of another group is asked
--   about: checked in here for today, their group stays, or moved (abdallah, 16 Dec).
-- Errors: P0002 (no such workshop, session or person), 42501, 22023.

create table public.member_codes (
  person uuid primary key references public.profiles (id) on delete cascade,
  secret text not null default replace(gen_random_uuid()::text, '-', '')
);
comment on table public.member_codes is 'P2.06: what proves a member QR; only its owner reads it.';
alter table public.member_codes enable row level security;
revoke all on public.member_codes from anon, authenticated;

create function app.gives_code()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  insert into public.member_codes (person) values (new.id) on conflict do nothing;
  return null;
end;
$$;
revoke all on function app.gives_code() from public, anon, authenticated;
create trigger profiles_gives_code after insert on public.profiles for each row execute function app.gives_code();
insert into public.member_codes (person) select id from public.profiles on conflict do nothing;

create function app.card_number(person uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select a.value #>> '{}' from public.admin_answers a join public.admin_fields f on f.id = a.field
   where a.person = card_number.person and f.key = 'member_card';
$$;
revoke all on function app.card_number(uuid) from public, anon, authenticated;

-- What my QR holds.
create function public.my_code()
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select app.card_number(c.person) || '.' || c.secret from public.member_codes c where c.person = (select auth.uid());
$$;
comment on function public.my_code() is 'P0.18: what the QR of my card and my tickets holds.';
revoke all on function public.my_code() from public, anon;
grant execute on function public.my_code() to authenticated;

create table public.workshop_attendance (
  session uuid not null references public.workshop_sessions (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  status text not null check (status in ('present', 'absent', 'justified')),
  -- When they came in; the phone's time for a check-in made offline.
  at timestamptz,
  how text check (how in ('scan', 'hand')),
  reason text check (reason is null or length(btrim(reason)) between 1 and 300),
  -- Not accepted, and let in at the door.
  let_in boolean not null default false,
  by uuid references public.profiles (id) on delete set null,
  updated_at timestamptz not null default now(),
  primary key (session, person)
);
create index workshop_attendance_person on public.workshop_attendance (person);
create index workshop_attendance_by on public.workshop_attendance (by);
comment on table public.workshop_attendance is 'P2.08: who came to each session; read and written by the functions only.';
alter table public.workshop_attendance enable row level security;
revoke all on public.workshop_attendance from anon, authenticated;

create function app.must_attend(w uuid, edit boolean)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not exists (select 1 from public.workshops x where x.id = w and x.published_at is not null) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if me is null or not (app.holds(me, 'attendance', must_attend.edit, w)
      or exists (select 1 from public.workshops x where x.id = w and x.created_by = me)) then
    raise exception 'This needs the attendance power' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.must_attend(uuid, boolean) from public, anon, authenticated;

-- Everything the door and the attendance page show; the phone keeps it to work offline.
create function public.workshop_door(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  edits boolean;
begin
  perform app.must_attend(workshop_door.workshop, false);
  select * into w from public.workshops x where x.id = workshop_door.workshop;
  edits := app.holds(me, 'attendance', true, w.id) or coalesce(w.created_by = me, false);
  return jsonb_build_object(
    'id', w.id, 'name', w.name, 'may_edit', edits,
    'today', (now() at time zone 'Africa/Algiers')::date,
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', s.id, 'title', s.title, 'day', s.day,
               'starts', to_char(s.starts, 'HH24:MI'), 'ends', to_char(s.ends, 'HH24:MI'), 'room', s.room))
             order by s.position)
        from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'groups', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', g.id, 'name', g.name, 'room', g.room, 'seats', g.seats)) order by g.position)
        from public.workshop_groups g where g.workshop = w.id), '[]'::jsonb),
    -- Everyone accepted, and whoever was let in.
    'people', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.full_name, 'username', p.username, 'number', app.card_number(p.id),
               'accepted', a.id is not null, 'grp', l.grp,
               'key', case when edits then encode(sha256(convert_to(c.secret, 'UTF8')), 'hex') end))
             order by lower(p.full_name), p.id)
        from public.profiles p
        left join public.workshop_applications a on a.person = p.id and a.workshop = w.id and a.status = 'accepted'
        left join public.workshop_places l on l.application = a.id
        left join public.member_codes c on c.person = p.id
       where a.id is not null or exists (
         select 1 from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
          where s.workshop = w.id and t.person = p.id)), '[]'::jsonb),
    'attendance', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('session', t.session, 'person', t.person, 'status', t.status,
               'at', t.at, 'how', t.how, 'reason', t.reason, 'let_in', nullif(t.let_in, false))) order by t.at, t.person)
        from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
       where s.workshop = w.id), '[]'::jsonb));
end;
$$;
comment on function public.workshop_door(uuid) is 'P2.06 to P2.08: a workshop''s sessions, groups, accepted people and who came.';
revoke all on function public.workshop_door(uuid) from public, anon;
grant execute on function public.workshop_door(uuid) to authenticated;

-- Checks people in, one or a whole waiting line:
-- [{"code" (a scanned QR) or "person", "at", "grp", "reason", "anyway", "here" (from another
-- group, for today), "move" (to this group)}].
-- Each has its answer, in the same order: {"state": "in" | "already" | "not_accepted" |
-- "other_group" | "unknown",
-- "person", "name", "at", "grp", "waiting" (their place on the waiting list)}.
create function public.check_in(session uuid, entries jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w uuid;
  e jsonb;
  who public.profiles;
  app_row public.workshop_applications;
  before public.workshop_attendance;
  seen timestamptz;
  to_grp uuid;
  now_grp uuid;
  answer jsonb;
  answers jsonb := '[]'::jsonb;
begin
  select s.workshop into w from public.workshop_sessions s where s.id = check_in.session;
  if w is null then raise exception 'No such session' using errcode = 'P0002'; end if;
  perform app.must_attend(w, true);
  if check_in.entries is null or jsonb_typeof(check_in.entries) <> 'array'
     or jsonb_array_length(check_in.entries) not between 1 and 500 then
    raise exception 'Not check-ins' using errcode = '22023';
  end if;
  for e in select x from jsonb_array_elements(check_in.entries) with ordinality t (x, n) order by n loop
    who := null; app_row := null; before := null; to_grp := null; now_grp := null;
    if e ->> 'code' is not null then
      select p.* into who from public.member_codes c join public.profiles p on p.id = c.person
       where c.secret = split_part(e ->> 'code', '.', 2) and app.card_number(p.id) = split_part(e ->> 'code', '.', 1)
         and p.closed_at is null;
    else
      select p.* into who from public.profiles p where p.id = (e ->> 'person')::uuid and p.closed_at is null;
    end if;
    if who.id is null then
      answers := answers || jsonb_build_object('state', 'unknown');
      continue;
    end if;
    select * into app_row from public.workshop_applications a
     where a.workshop = w and a.person = who.id and a.status <> 'withdrawn' for share;
    answer := jsonb_build_object('person', who.id, 'name', who.full_name);
    if app_row.status is distinct from 'accepted' and not coalesce((e ->> 'anyway')::boolean, false) then
      select * into before from public.workshop_attendance t where t.session = check_in.session and t.person = who.id and t.status = 'present';
      if before.person is null then
        if app_row.status = 'waiting' then
          answer := answer || jsonb_build_object('waiting', (
            select count(*) from public.workshop_applications a
             where a.workshop = w and a.status = 'waiting' and (a.sent_at, a.id) <= (app_row.sent_at, app_row.id)));
        end if;
        answers := answers || (answer || jsonb_build_object('state', 'not_accepted'));
        continue;
      end if;
    end if;
    select g.id into to_grp from public.workshop_groups g where g.id = (e ->> 'grp')::uuid and g.workshop = w;
    select l.grp into now_grp from public.workshop_places l where l.application = app_row.id and app_row.status = 'accepted';
    if to_grp is not null and now_grp is distinct from to_grp and now_grp is not null
       and not coalesce((e ->> 'here')::boolean, false) and not coalesce((e ->> 'move')::boolean, false)
       and not exists (select 1 from public.workshop_attendance t
                        where t.session = check_in.session and t.person = who.id and t.status = 'present') then
      answers := answers || (answer || jsonb_build_object('state', 'other_group', 'grp', now_grp));
      continue;
    end if;
    -- The phone's time, unless its clock is wrong.
    seen := (e ->> 'at')::timestamptz;
    if seen is null or seen > now() + interval '5 minutes' or seen < now() - interval '30 days' then seen := now(); end if;
    insert into public.workshop_attendance as t (session, person, status, at, how, reason, let_in, by)
    values (check_in.session, who.id, 'present', seen, case when e ->> 'code' is not null then 'scan' else 'hand' end,
            nullif(btrim(coalesce(e ->> 'reason', '')), ''), app_row.status is distinct from 'accepted', me)
    on conflict on constraint workshop_attendance_pkey do update
       set status = 'present', at = excluded.at, how = excluded.how, reason = excluded.reason, let_in = excluded.let_in,
           by = excluded.by, updated_at = now()
     where t.status <> 'present';
    if found then
      answer := answer || jsonb_build_object('state', 'in');
      insert into app.audit_log (actor, action, subject, row_id, person, new)
      values (me, 'insert', 'workshop_attendance', check_in.session::text, who.id,
              jsonb_strip_nulls(jsonb_build_object('workshop', w, 'status', 'present', 'how',
                case when e ->> 'code' is not null then 'scan' else 'hand' end, 'reason', nullif(btrim(coalesce(e ->> 'reason', '')), ''),
                'let_in', nullif(app_row.status is distinct from 'accepted', false))));
    else
      answer := answer || jsonb_build_object('state', 'already');
    end if;
    if app_row.status = 'accepted' and to_grp is not null and now_grp is distinct from to_grp
       and (coalesce((e ->> 'move')::boolean, false) or (now_grp is null and answer ->> 'state' = 'in')) then
      insert into public.workshop_places as l (application, grp) values (app_row.id, to_grp)
      on conflict (application) do update set grp = excluded.grp, grp_locked = false, team = null, team_locked = false;
      now_grp := to_grp;
    end if;
    select t.at into seen from public.workshop_attendance t where t.session = check_in.session and t.person = who.id;
    answers := answers || jsonb_strip_nulls(answer || jsonb_build_object('at', seen, 'grp', now_grp));
  end loop;
  return answers;
end;
$$;
comment on function public.check_in(uuid, jsonb) is 'P2.06, P2.07: checks people in to a session, by their QR or by hand.';
revoke all on function public.check_in(uuid, jsonb) from public, anon;
grant execute on function public.check_in(uuid, jsonb) to authenticated;

-- Present, absent or a justified absence, by hand; null takes back what was written.
create function public.mark_attendance(session uuid, people uuid[], status text default null, reason text default null)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w uuid;
  words text := nullif(btrim(coalesce(mark_attendance.reason, '')), '');
begin
  select s.workshop into w from public.workshop_sessions s where s.id = mark_attendance.session;
  if w is null then raise exception 'No such session' using errcode = 'P0002'; end if;
  perform app.must_attend(w, true);
  if coalesce(mark_attendance.status, 'present') not in ('present', 'absent', 'justified')
     or coalesce(cardinality(mark_attendance.people), 0) not between 1 and 5000 then
    raise exception 'Not an attendance' using errcode = '22023';
  end if;
  -- Accepted people, or who is in the list already.
  if exists (select 1 from unnest(mark_attendance.people) x where not exists (
       select 1 from public.workshop_applications a where a.workshop = w and a.person = x and a.status = 'accepted')
     and not exists (select 1 from public.workshop_attendance t where t.session = mark_attendance.session and t.person = x)) then
    raise exception 'Someone isn''t in this workshop' using errcode = 'P0002';
  end if;
  insert into app.audit_log (actor, action, subject, row_id, person, old, new)
  select me, case when mark_attendance.status is null then 'delete' else 'update' end, 'workshop_attendance', mark_attendance.session::text, x,
         (select jsonb_strip_nulls(jsonb_build_object('workshop', w, 'status', t.status, 'reason', t.reason))
            from public.workshop_attendance t where t.session = mark_attendance.session and t.person = x),
         case when mark_attendance.status is not null then
           jsonb_strip_nulls(jsonb_build_object('workshop', w, 'status', mark_attendance.status, 'reason', words)) end
    from (select distinct unnest(mark_attendance.people) as x) d
   where (select t.status from public.workshop_attendance t where t.session = mark_attendance.session and t.person = x)
           is distinct from mark_attendance.status
      or (select t.reason from public.workshop_attendance t where t.session = mark_attendance.session and t.person = x)
           is distinct from words;
  if mark_attendance.status is null then
    delete from public.workshop_attendance t where t.session = mark_attendance.session and t.person = any (mark_attendance.people);
    return;
  end if;
  insert into public.workshop_attendance as t (session, person, status, at, how, reason, by)
  select mark_attendance.session, x, mark_attendance.status,
         case when mark_attendance.status = 'present' then now() end, case when mark_attendance.status = 'present' then 'hand' end, words, me
    from (select distinct unnest(mark_attendance.people) as x) d
  on conflict on constraint workshop_attendance_pkey do update
     set status = excluded.status, reason = excluded.reason, by = excluded.by, updated_at = now(),
         -- Already present: when and how they came in stays.
         at = case when t.status = 'present' and excluded.status = 'present' then t.at else excluded.at end,
         how = case when t.status = 'present' and excluded.status = 'present' then t.how else excluded.how end;
end;
$$;
comment on function public.mark_attendance(uuid, uuid[], text, text) is 'P2.08: marks people present, absent or justified in a session, or takes it back.';
revoke all on function public.mark_attendance(uuid, uuid[], text, text) from public, anon;
grant execute on function public.mark_attendance(uuid, uuid[], text, text) to authenticated;

-- Anyone, from what they say at the door: a card number, a name, a username, a student ID,
-- a phone or an email, with what they are in this workshop.
create function public.door_search(workshop uuid, words text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w text := ltrim(btrim(coalesce(words, '')), '@');
  q text := app.plain(ltrim(btrim(coalesce(words, '')), '@'));
  digits text := regexp_replace(coalesce(words, ''), '[^0-9]', '', 'g');
begin
  perform app.must_attend(door_search.workshop, true);
  if length(w) < 2 then return '[]'::jsonb; end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', x.id, 'name', x.full_name, 'username', x.username,
             'number', x.number, 'status', x.status)) order by x.rank, lower(x.full_name), x.id)
      from (
        select p.id, p.full_name, p.username, app.card_number(p.id) as number, a.status,
               case when a.status = 'accepted' then 0 else 1 end as rank
          from public.profiles p
          left join public.workshop_applications a on a.person = p.id and a.workshop = door_search.workshop and a.status <> 'withdrawn'
         where p.closed_at is null
           and (position(q in app.plain(p.full_name)) > 0
             or position(q in lower(coalesce(p.username, ''))) > 0
             or upper(w) = app.card_number(p.id)
             or (position('@' in w) > 0 and exists (select 1 from auth.users u where u.id = p.id and lower(u.email) = lower(w)))
             or (length(digits) >= 9 and regexp_replace(digits, '^(213)?0?', '') = regexp_replace(coalesce(p.phone, ''), '^\+213', ''))
             or (length(digits) >= 4 and exists (
                   select 1 from public.profile_answers s join public.profile_questions qq on qq.id = s.question
                    where s.person = p.id and qq.key = 'student_id' and digits = regexp_replace(s.value #>> '{}', '[^0-9]', '', 'g'))))
         order by rank, lower(p.full_name), p.id
         limit 12) x), '[]'::jsonb);
end;
$$;
comment on function public.door_search(uuid, text) is 'P2.07: finds someone at the door, accepted people first.';
revoke all on function public.door_search(uuid, text) from public, anon;
grant execute on function public.door_search(uuid, text) to authenticated;

-- Check-in, in Manage: the workshops this person checks people in to, today's first, then
-- the next ones, then those that are over.
create function public.door_workshops()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  if me is null then raise exception 'Signed in only' using errcode = '42501'; end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', x.id, 'name', x.name, 'day', x.day, 'starts', to_char(x.starts, 'HH24:MI'),
             'room', x.room, 'n', x.n)) order by x.over, case when x.over then today - x.day else x.day - today end, x.starts nulls first, x.id)
      from (
        select w.id, w.name, s.day, s.starts, s.room, s.n, s.day < today as over
          from public.workshops w
          cross join lateral (
            select y.* from (select z.day, z.starts, z.room, row_number() over (order by z.position) as n
                               from public.workshop_sessions z where z.workshop = w.id) y
             where y.day is not null
             order by y.day < today, abs(y.day - today), y.starts nulls first limit 1) s
         where w.published_at is not null and not app.is_archived(w)
           and (app.holds(me, 'attendance', false, w.id) or w.created_by = me)
         order by s.day < today, abs(s.day - today), w.id limit 60) x), '[]'::jsonb);
end;
$$;
comment on function public.door_workshops() is 'Check-in, in Manage: the workshops this person checks people in to.';
revoke all on function public.door_workshops() from public, anon;
grant execute on function public.door_workshops() to authenticated;

-- P2.01: its Check-in and Attendance rows.
create or replace function public.workshop_manage(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  select * into w from public.workshops x where x.id = workshop_manage.workshop and x.published_at is not null;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.works_on(me, w.id) and not app.holds(me, 'attendance', false, w.id) then
    raise exception 'Managing needs a power in this workshop' using errcode = '42501';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'seats', w.seats, 'today', today,
    'next', (select jsonb_build_object('n', s.n, 'day', s.day, 'starts', to_char(s.starts, 'HH24:MI'), 'room', s.room)
               from (select x.*, row_number() over (order by x.position) as n
                       from public.workshop_sessions x where x.workshop = w.id) s
              where coalesce(s.ends_day, s.day) >= today
              order by s.day, s.starts nulls first, s.n limit 1),
    'last', app.last_day(w.id),
    'applications', case when app.holds(me, 'workshops', false, w.id) or w.created_by = me then (
      select jsonb_build_object('all', count(*),
               'accepted', count(*) filter (where a.status = 'accepted'),
               'waiting', count(*) filter (where a.status = 'waiting'),
               -- Decided, and not told yet (P2.19).
               'to_send', count(*) filter (where a.decided_at is not null and a.answered_at is null))
        from public.workshop_applications a where a.workshop = w.id and a.status <> 'withdrawn') end,
    -- The last session anyone was marked in, and how many came.
    'attendance', case when app.holds(me, 'attendance', false, w.id) or w.created_by = me then coalesce((
      select jsonb_build_object('n', s.n, 'present',
               (select count(*) from public.workshop_attendance t where t.session = s.id and t.status = 'present'))
        from (select x.id, row_number() over (order by x.position) as n
                from public.workshop_sessions x where x.workshop = w.id) s
       where exists (select 1 from public.workshop_attendance t where t.session = s.id)
       order by s.n desc limit 1), '{}'::jsonb) end));
end;
$$;
