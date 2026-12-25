-- P2.10 Reminders and P2.11 the answer to one (vision 7.7).
--
-- * Each session reminds the accepted a day before and an hour before, on by default; the
--   organisers turn either off, and can send one at any time.
-- * A person whose group has its own day, time or room is reminded of those.
-- * pg_cron looks every 5 minutes. A reminder is sent once per person and session, and
--   never late: past half an hour (the database was asleep, the time changed, they were
--   accepted since) it is left out.
-- * Only people who know they are accepted (P2.19), and not those excused from the session.
-- * A reminder asks "Will you be there?": yes or no, with a note. Nobody has to answer,
--   and an answer changes nobody's seat by itself.
-- Errors: P0002, 42501, 22023.

alter table public.workshops
  add column remind_day boolean not null default true,
  add column remind_hour boolean not null default true;

create table public.session_reminders (
  session uuid not null references public.workshop_sessions (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  kind text not null check (kind in ('day', 'hour')),
  sent_at timestamptz not null default now(),
  primary key (session, person, kind)
);
create index session_reminders_person on public.session_reminders (person);
comment on table public.session_reminders is 'P2.10: the automatic reminders already sent, so that none goes twice.';
alter table public.session_reminders enable row level security;
revoke all on public.session_reminders from anon, authenticated;

create table public.session_answers (
  session uuid not null references public.workshop_sessions (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  coming boolean not null,
  note text check (note is null or length(btrim(note)) between 1 and 300),
  answered_at timestamptz not null default now(),
  primary key (session, person)
);
create index session_answers_person on public.session_answers (person);
comment on table public.session_answers is 'P2.11: whether someone will come to a session; read and written by the functions only.';
alter table public.session_answers enable row level security;
revoke all on public.session_answers from anon, authenticated;

-- Who has a place in each session, with the day, time and room that are theirs.
create function app.expected_people(w uuid)
returns table (session uuid, n bigint, person uuid, day date, starts time, room text)
language sql
stable
set search_path = ''
as $$
  select s.id, s.n, a.person, coalesce(t.day, s.day), coalesce(t.starts, s.starts),
         coalesce(t.room, g.room, s.room, x.default_room)
    from public.workshops x
    join (select y.*, row_number() over (partition by y.workshop order by y.position) as n
            from public.workshop_sessions y) s on s.workshop = x.id
    join public.workshop_applications a on a.workshop = x.id and a.status = 'accepted' and a.answered_at is not null
    join public.profiles p on p.id = a.person and p.closed_at is null
    left join public.workshop_places l on l.application = a.id
    left join public.workshop_groups g on g.id = l.grp
    left join public.workshop_group_times t on t.grp = g.id and t.session = s.id
   where x.id = w and x.published_at is not null
     and not exists (select 1 from public.workshop_attendance e
                      where e.session = s.id and e.person = a.person and e.status = 'justified')
$$;
revoke all on function app.expected_people(uuid) from public, anon, authenticated;

create function app.starts_at(day date, starts time)
returns timestamptz
language sql
immutable
set search_path = ''
as $$ select (day + coalesce(starts, time '09:00')) at time zone 'Africa/Algiers' $$;
revoke all on function app.starts_at(date, time) from public, anon, authenticated;

create function app.run_reminders()
returns int
language plpgsql
security definer
set search_path = ''
as $$
declare
  n int;
begin
  with due as (
    select w.id as workshop, w.name, e.*, k.kind
      from public.workshops w
      cross join lateral app.expected_people(w.id) e
      cross join lateral (values ('day', w.remind_day, interval '1 day'), ('hour', w.remind_hour and e.starts is not null, interval '1 hour')) k(kind, wanted, before)
     where w.published_at is not null and k.wanted
       -- Few workshops are near; the rest cost nothing.
       and exists (select 1 from public.workshop_sessions s left join public.workshop_group_times t on t.session = s.id
                    cross join lateral (select (now() at time zone 'Africa/Algiers')::date as today) d
                    where s.workshop = w.id and (s.day between d.today and d.today + 1 or t.day between d.today and d.today + 1))
       and e.day is not null
       and now() >= app.starts_at(e.day, e.starts) - k.before
       and now() < app.starts_at(e.day, e.starts) - k.before + interval '30 minutes'
  ), first as (
    insert into public.session_reminders (session, person, kind)
    select d.session, d.person, d.kind from due d
    on conflict do nothing
    returning session, person, kind
  ), noted as (
    insert into public.inbox_notes (person, kind, data)
    select d.person, 'reminder', jsonb_strip_nulls(jsonb_build_object('workshop', d.workshop, 'title', d.name,
             'session', d.session, 'n', d.n, 'day', d.day, 'starts', to_char(d.starts, 'HH24:MI'), 'room', d.room, 'when', d.kind))
      from first f join due d on d.session = f.session and d.person = f.person and d.kind = f.kind
    returning 1
  )
  select count(*) into n from noted;
  return n;
end;
$$;
comment on function app.run_reminders() is 'P2.10: the reminders due now; pg_cron calls it every 5 minutes.';
revoke all on function app.run_reminders() from public, anon, authenticated;
select cron.schedule('reminders', '*/5 * * * *', 'select app.run_reminders()');

-- The session a reminder is about: the next to start.
create function app.next_session(w uuid)
returns uuid
language sql
stable
set search_path = ''
as $$
  select s.id from public.workshop_sessions s
   where s.workshop = w and s.day is not null and app.starts_at(s.day, coalesce(s.starts, time '23:59')) > now()
   order by app.starts_at(s.day, s.starts), s.position limit 1
$$;
revoke all on function app.next_session(uuid) from public, anon, authenticated;

create function public.workshop_reminders(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshops;
  s uuid;
begin
  perform app.must_message(workshop_reminders.workshop, false);
  select * into w from public.workshops x where x.id = workshop_reminders.workshop;
  s := app.next_session(w.id);
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'day', w.remind_day, 'hour', w.remind_hour,
    'may_edit', app.holds((select auth.uid()), 'messages', true, w.id) or coalesce(w.created_by = (select auth.uid()), false),
    'reaches', (select count(*) from app.expected_people(w.id) e where e.session = s),
    'next', (
      select jsonb_build_object('session', x.id, 'n', x.n, 'day', x.day, 'starts', to_char(x.starts, 'HH24:MI'),
               'day_at', case when app.starts_at(x.day, x.starts) - interval '1 day' > now()
                 then to_char(x.day - 1 + coalesce(x.starts, time '09:00'), 'YYYY-MM-DD"T"HH24:MI') end,
               'hour_at', case when x.starts is not null
                 then to_char(x.day + x.starts - interval '1 hour', 'YYYY-MM-DD"T"HH24:MI') end)
        from (select y.*, row_number() over (order by y.position) as n
                from public.workshop_sessions y where y.workshop = w.id) x where x.id = s)));
end;
$$;
comment on function public.workshop_reminders(uuid) is 'P2.10: which reminders go out, and when the next ones do.';
revoke all on function public.workshop_reminders(uuid) from public, anon;
grant execute on function public.workshop_reminders(uuid) to authenticated;

create function public.set_reminders(workshop uuid, day_before boolean, hour_before boolean)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_message(set_reminders.workshop, true);
  if set_reminders.day_before is null or set_reminders.hour_before is null then
    raise exception 'On or off' using errcode = '22023';
  end if;
  update public.workshops x set remind_day = set_reminders.day_before, remind_hour = set_reminders.hour_before
   where x.id = set_reminders.workshop;
end;
$$;
comment on function public.set_reminders(uuid, boolean, boolean) is 'P2.10: a day before, an hour before, on or off.';
revoke all on function public.set_reminders(uuid, boolean, boolean) from public, anon;
grant execute on function public.set_reminders(uuid, boolean, boolean) to authenticated;

create function public.remind_now(workshop uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  s uuid;
  n int;
begin
  perform app.must_message(remind_now.workshop, true);
  s := app.next_session(remind_now.workshop);
  insert into public.inbox_notes (person, kind, data)
  select e.person, 'reminder', jsonb_strip_nulls(jsonb_build_object('workshop', w.id, 'title', w.name,
           'session', e.session, 'n', e.n, 'day', e.day, 'starts', to_char(e.starts, 'HH24:MI'), 'room', e.room, 'when', 'now'))
    from public.workshops w cross join lateral app.expected_people(w.id) e
   where w.id = remind_now.workshop and e.session = s;
  get diagnostics n = row_count;
  if n = 0 then
    raise exception 'Nobody to remind' using errcode = 'P0002';
  end if;
  insert into app.audit_log (actor, action, subject, row_id, new)
  values (me, 'insert', 'session_reminders', s::text, jsonb_build_object('workshop', remind_now.workshop, 'reached', n));
  return jsonb_build_object('sent', n);
end;
$$;
comment on function public.remind_now(uuid) is 'P2.10: a reminder of the next session, now.';
revoke all on function public.remind_now(uuid) from public, anon;
grant execute on function public.remind_now(uuid) to authenticated;

-- P2.11: what the sheet shows the person reminded.
create function public.my_reminder(session uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  found jsonb;
begin
  select jsonb_strip_nulls(jsonb_build_object('session', e.session, 'n', e.n, 'name', w.name, 'slug', w.slug,
           'today', (now() at time zone 'Africa/Algiers')::date,
           'day', e.day, 'starts', to_char(e.starts, 'HH24:MI'), 'room', e.room,
           'over', e.day is not null and app.starts_at(e.day, coalesce(e.starts, time '23:59')) <= now(),
           'coming', a.coming, 'note', a.note))
    into found
    from public.workshop_sessions s
    join public.workshops w on w.id = s.workshop
    cross join lateral app.expected_people(w.id) e
    left join public.session_answers a on a.session = s.id and a.person = me
   where s.id = my_reminder.session and e.session = s.id and e.person = me;
  if found is null then
    raise exception 'No place in this session' using errcode = 'P0002';
  end if;
  return found;
end;
$$;
comment on function public.my_reminder(uuid) is 'P2.11: the session a reminder is about, and what I answered.';
revoke all on function public.my_reminder(uuid) from public, anon;
grant execute on function public.my_reminder(uuid) to authenticated;

create function public.answer_reminder(session uuid, coming boolean, note text default null)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  words text := nullif(btrim(coalesce(answer_reminder.note, '')), '');
  mine jsonb := public.my_reminder(answer_reminder.session);
begin
  if answer_reminder.coming is null or length(words) > 300 or (mine ->> 'over')::boolean then
    raise exception 'Not an answer' using errcode = '22023';
  end if;
  insert into public.session_answers as x (session, person, coming, note)
  values (answer_reminder.session, me, answer_reminder.coming, words)
  on conflict on constraint session_answers_pkey do update
    set coming = excluded.coming, note = excluded.note, answered_at = now();
end;
$$;
comment on function public.answer_reminder(uuid, boolean, text) is 'P2.11: I''ll be there, or I can''t come.';
revoke all on function public.answer_reminder(uuid, boolean, text) from public, anon;
grant execute on function public.answer_reminder(uuid, boolean, text) to authenticated;

-- Manage also says whether the person writes to its people, and what reminds them.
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
  if not app.works_on(me, w.id) and not app.holds(me, 'attendance', false, w.id)
     and not app.holds(me, 'messages', false, w.id) then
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
       order by s.n desc limit 1), '{}'::jsonb) end,
    -- Its messages (P2.09) and its reminders (P2.10).
    'messages', app.holds(me, 'messages', false, w.id) or coalesce(w.created_by = me, false),
    'reminders', case when app.holds(me, 'messages', false, w.id) or w.created_by = me then
      jsonb_build_object('day', w.remind_day, 'hour', w.remind_hour) end));
end;
$$;
