-- P2.09 Message (vision 7.7): to the accepted, to those who are in, to the accepted who
-- aren't in yet, or to one person of the workshop; into their Inbox at once.
--
-- * The power "Message participants" (messages), club-wide or for one workshop, and the
--   workshop's creator. The vision (7.9) lists it apart from reviewing and checking in.
-- * "In" and "not in yet" are of one session: the one running or coming next, or the one
--   the sender's page shows.
-- * An accepted person who wasn't told yet (P2.19 holds the results) is left out: a message
--   would give the result away. The page says how many.
-- * What was sent stays listed, with how many it reached. Telegram comes with the bot.
-- Errors: P0002 (no such workshop or session, nobody to send to), 42501, 22023.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('messages', 18, true, 'workshops',
    '{"en": "Message participants", "fr": "Écrire aux participants", "ar": "مراسلة المشاركين"}',
    '{"en": "Messages and reminders to the people of a workshop.", "fr": "Messages et rappels aux personnes d’un atelier.", "ar": "رسائل وتذكيرات لأشخاص الورشة."}');
-- The titles that run workshops write to their people.
insert into public.title_powers (title, power, can_view, can_edit)
select tp.title, 'messages', true, tp.can_edit from public.title_powers tp
 where tp.power = 'workshops' and tp.can_edit
on conflict do nothing;

create function app.must_message(w uuid, edit boolean)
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
  if me is null or not (app.holds(me, 'messages', must_message.edit, w)
      or exists (select 1 from public.workshops x where x.id = w and x.created_by = me)) then
    raise exception 'This needs the messages power' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.must_message(uuid, boolean) from public, anon, authenticated;

create table public.workshop_messages (
  id uuid primary key default gen_random_uuid(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  session uuid references public.workshop_sessions (id) on delete set null,
  audience text not null check (audience in ('accepted', 'present', 'not_yet', 'person')),
  person uuid references public.profiles (id) on delete set null,
  body text not null check (length(btrim(body)) between 1 and 2000),
  reached int not null,
  sender uuid references public.profiles (id) on delete set null,
  sent_at timestamptz not null default now()
);
create index workshop_messages_workshop on public.workshop_messages (workshop, sent_at desc);
create index workshop_messages_session on public.workshop_messages (session);
create index workshop_messages_person on public.workshop_messages (person);
create index workshop_messages_sender on public.workshop_messages (sender);
comment on table public.workshop_messages is 'P2.09: what was written to the people of a workshop; read and written by the functions only.';
alter table public.workshop_messages enable row level security;
revoke all on public.workshop_messages from anon, authenticated;

-- The session running, else the next one, else the last one.
create function app.session_now(w uuid)
returns uuid
language sql
stable
set search_path = ''
as $$
  select s.id
    from public.workshop_sessions s,
         lateral (select now() at time zone 'Africa/Algiers' as t) n,
         lateral (select coalesce(s.ends_day, s.day) + coalesce(s.ends, time '23:59') as over) o
   where s.workshop = w and s.day is not null
   order by o.over <= n.t,
            case when o.over > n.t then s.day + coalesce(s.starts, time '00:00') end,
            o.over desc, s.position
   limit 1
$$;
revoke all on function app.session_now(uuid) from public, anon, authenticated;

-- Who each choice of "To" is.
create function app.message_people(w uuid, s uuid, audience text, one uuid)
returns table (person uuid)
language sql
stable
set search_path = ''
as $$
  with accepted as (
    select a.person from public.workshop_applications a
     where a.workshop = w and a.status = 'accepted' and a.answered_at is not null
  ), came as (
    select t.person from public.workshop_attendance t where t.session = s and t.status = 'present'
  )
  select p.id from public.profiles p
   where p.closed_at is null and case audience
     when 'accepted' then p.id in (select a.person from accepted a)
     when 'present' then p.id in (select c.person from came c)
     when 'not_yet' then p.id in (select a.person from accepted a)
       and not exists (select 1 from public.workshop_attendance t where t.session = s and t.person = p.id
                        and t.status in ('present', 'justified'))
     when 'person' then p.id = one and (
       exists (select 1 from public.workshop_applications a where a.workshop = w and a.person = one and a.status <> 'withdrawn')
       or p.id in (select c.person from came c))
     else false end
$$;
revoke all on function app.message_people(uuid, uuid, text, uuid) from public, anon, authenticated;

create function public.workshop_messages(workshop uuid)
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
  perform app.must_message(workshop_messages.workshop, false);
  select * into w from public.workshops x where x.id = workshop_messages.workshop;
  s := app.session_now(w.id);
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name,
    'may_send', app.holds((select auth.uid()), 'messages', true, w.id) or coalesce(w.created_by = (select auth.uid()), false),
    'session', (
      select jsonb_build_object('id', x.id, 'n', x.n, 'day', x.day, 'starts', to_char(x.starts, 'HH24:MI'))
        from (select y.*, row_number() over (order by y.position) as n
                from public.workshop_sessions y where y.workshop = w.id) x where x.id = s),
    'counts', jsonb_build_object(
      'accepted', (select count(*) from app.message_people(w.id, s, 'accepted', null)),
      'untold', (select count(*) from public.workshop_applications a join public.profiles p on p.id = a.person and p.closed_at is null
                  where a.workshop = w.id and a.status = 'accepted' and a.answered_at is null),
      'present', (select count(*) from app.message_people(w.id, s, 'present', null)),
      'not_yet', (select count(*) from app.message_people(w.id, s, 'not_yet', null))))) || jsonb_build_object(
    'people', coalesce((
      select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name, 'status', a.status) order by p.full_name, p.id)
        from public.workshop_applications a join public.profiles p on p.id = a.person and p.closed_at is null
       where a.workshop = w.id and a.status <> 'withdrawn'), '[]'::jsonb),
    'sent', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', m.id, 'audience', m.audience, 'body', m.body,
          'reached', m.reached, 'at', to_char(m.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
          'to', (select p.full_name from public.profiles p where p.id = m.person),
          'by', (select p.full_name from public.profiles p where p.id = m.sender),
          'session', (select x.n from (select y.id, row_number() over (order by y.position) as n
                                          from public.workshop_sessions y where y.workshop = w.id) x where x.id = m.session)))
        order by m.sent_at desc, m.id)
        from public.workshop_messages m where m.workshop = w.id), '[]'::jsonb));
end;
$$;
comment on function public.workshop_messages(uuid) is 'P2.09: who a message can go to, and what was sent.';
revoke all on function public.workshop_messages(uuid) from public, anon;
grant execute on function public.workshop_messages(uuid) to authenticated;

create function public.send_workshop_message(
  workshop uuid, audience text, body text, session uuid default null, person uuid default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  s uuid := send_workshop_message.session;
  words text := btrim(coalesce(send_workshop_message.body, ''));
  message uuid := gen_random_uuid();
  n int;
begin
  perform app.must_message(send_workshop_message.workshop, true);
  if send_workshop_message.audience is null or send_workshop_message.audience not in ('accepted', 'present', 'not_yet', 'person')
     or length(words) not between 1 and 2000
     or (send_workshop_message.audience = 'person') <> (send_workshop_message.person is not null) then
    raise exception 'Not a message' using errcode = '22023';
  end if;
  select * into w from public.workshops x where x.id = send_workshop_message.workshop;
  if s is null then
    s := app.session_now(w.id);
  elsif not exists (select 1 from public.workshop_sessions x where x.id = s and x.workshop = w.id) then
    raise exception 'No such session' using errcode = 'P0002';
  end if;
  insert into public.inbox_notes (person, kind, data)
  select p.person, 'workshop_message', jsonb_build_object('workshop', w.id, 'message', message,
      'title', w.name, 'body', jsonb_build_array(jsonb_build_object('t', words)),
      'from', me, 'from_name', (select x.full_name from public.profiles x where x.id = me))
    from app.message_people(w.id, s, send_workshop_message.audience, send_workshop_message.person) p;
  get diagnostics n = row_count;
  if n = 0 then
    raise exception 'Nobody to send it to' using errcode = 'P0002';
  end if;
  insert into public.workshop_messages (id, workshop, session, audience, person, body, reached, sender)
  values (message, w.id, s, send_workshop_message.audience, send_workshop_message.person, words, n, me);
  insert into app.audit_log (actor, action, subject, row_id, person, new)
  values (me, 'insert', 'workshop_messages', message::text, send_workshop_message.person,
          jsonb_build_object('workshop', w.id, 'audience', send_workshop_message.audience, 'reached', n));
  return jsonb_build_object('sent', n);
end;
$$;
comment on function public.send_workshop_message(uuid, text, text, uuid, uuid) is 'P2.09: a message into the Inbox of the people of a workshop.';
revoke all on function public.send_workshop_message(uuid, text, text, uuid, uuid) from public, anon;
grant execute on function public.send_workshop_message(uuid, text, text, uuid, uuid) to authenticated;
