-- P2.19 Results to send (R134): decisions wait until the organisers send them, together or
-- one group at a time; everyone reads the result in the Inbox, and gets it by email.
--
-- * workshops.hold_results (20270102090000): on by default. Off, the app sends each result as it is decided.
-- * A message per group (accepted, waiting, declined), and an own message for a person.
--   {first_name}, {full_name} and {place} are filled in for each. Plain text: the app and
--   the email draw it, nothing typed becomes markup.
-- * app.emails: every email a person's action sends to several people. The server takes a
--   few at a time (public.take_emails) and says how each went (public.email_done). Gmail
--   sends 500 a day; past 450 in 24 hours the rest wait for 08:00, when a daily call of
--   the server sends them. One interrupted is never sent twice by itself: it counts as not
--   sent, and a person decides.

create table public.result_messages (
  workshop uuid not null references public.workshops (id) on delete cascade,
  outcome text not null check (outcome in ('accepted', 'waiting', 'declined')),
  subject text not null check (length(btrim(subject)) between 1 and 160),
  body text not null check (length(btrim(body)) between 1 and 4000),
  updated_by uuid references public.profiles (id) on delete set null,
  updated_at timestamptz not null default now(),
  primary key (workshop, outcome)
);
comment on table public.result_messages is 'P2.19: what each group of applicants reads with its result; read and written by the functions only.';
alter table public.result_messages enable row level security;
revoke all on public.result_messages from anon, authenticated;

create table public.own_results (
  application uuid primary key references public.workshop_applications (id) on delete cascade,
  subject text not null check (length(btrim(subject)) between 1 and 160),
  body text not null check (length(btrim(body)) between 1 and 4000),
  updated_by uuid references public.profiles (id) on delete set null,
  updated_at timestamptz not null default now()
);
comment on table public.own_results is 'P2.19: one person''s own message instead of the group''s; read and written by the functions only.';
alter table public.own_results enable row level security;
revoke all on public.own_results from anon, authenticated;

create table app.emails (
  id uuid primary key default gen_random_uuid(),
  sender uuid references public.profiles (id) on delete set null,
  person uuid not null references public.profiles (id) on delete cascade,
  -- What it belongs to: a workshop's results.
  workshop uuid references public.workshops (id) on delete cascade,
  kind text not null check (kind ~ '^[a-z_]+$'),
  subject text not null,
  body text not null,
  lang text not null default 'en' check (lang in ('en', 'fr', 'ar')),
  state text not null default 'waiting' check (state in ('waiting', 'sending', 'sent', 'failed')),
  send_after timestamptz not null default now(),
  taken_at timestamptz,
  created_at timestamptz not null default now()
);
comment on table app.emails is 'Emails to several people: waiting, sent and not sent. The server sends them.';
create index emails_due on app.emails (send_after) where state = 'waiting';
create index emails_taken on app.emails (taken_at) where state in ('sent', 'sending');
create index emails_workshop on app.emails (workshop, kind);
create index emails_person on app.emails (person);
create index emails_sender on app.emails (sender);

-- The place on the waiting list, first come first served, as my_application counts it.
create function app.waiting_place(a public.workshop_applications)
returns bigint
language sql
stable
set search_path = ''
as $$
  select count(*) from public.workshop_applications o
   where o.workshop = a.workshop and o.status = 'waiting' and (o.sent_at, o.id) <= (a.sent_at, a.id)
$$;
revoke all on function app.waiting_place(public.workshop_applications) from public, anon, authenticated;

-- How a workshop's result emails stand.
create function app.result_emails(w uuid)
returns jsonb
language sql
stable
set search_path = ''
as $$
  select jsonb_build_object(
    'waiting', count(*) filter (where e.state in ('waiting', 'sending') and e.send_after <= now()),
    'later', count(*) filter (where e.state = 'waiting' and e.send_after > now()),
    'sent', count(*) filter (where e.state = 'sent'),
    'failed', count(*) filter (where e.state = 'failed'))
  from app.emails e where e.workshop = w and e.kind = 'result'
$$;
revoke all on function app.result_emails(uuid) from public, anon, authenticated;

create function public.results_to_send(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshops;
begin
  perform app.must_review(results_to_send.workshop, false);
  select * into w from public.workshops x where x.id = results_to_send.workshop;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'seats', w.seats, 'hold', w.hold_results,
    'may_send', app.edits_workshop((select auth.uid()), w.id),
    'applied', (select count(*) from public.workshop_applications a where a.workshop = w.id and a.status <> 'withdrawn'),
    'first', (
      select jsonb_build_object('day', to_char(s.day, 'YYYY-MM-DD'), 'starts', to_char(s.starts, 'HH24:MI'),
               'room', coalesce(s.room, w.default_room))
        from public.workshop_sessions s where s.workshop = w.id and s.day is not null
       order by s.day, s.starts nulls last limit 1),
    'emails', app.result_emails(w.id))) || jsonb_build_object(
    'messages', coalesce((
      select jsonb_object_agg(m.outcome, jsonb_build_object('subject', m.subject, 'body', m.body))
        from public.result_messages m where m.workshop = w.id), '{}'::jsonb),
    'people', coalesce((
      with info as (
        select x.person, q.key, x.value #>> '{}' as value
          from public.profile_answers x join public.profile_questions q on q.id = x.question
         where q.key in ('level', 'group'))
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', a.id, 'name', p.full_name, 'status', a.status,
          'level', (select i.value from info i where i.person = p.id and i.key = 'level'),
          'group', (select i.value from info i where i.person = p.id and i.key = 'group'),
          'place', case when a.status = 'waiting' then app.waiting_place(a) end,
          'told', a.answered_at is not null, 'message', a.message,
          'own', case when o.application is not null then jsonb_build_object('subject', o.subject, 'body', o.body) end))
        order by case when a.status = 'waiting' then a.sent_at end, p.full_name, a.id)
        from public.workshop_applications a
        join public.profiles p on p.id = a.person
        left join public.own_results o on o.application = a.id
       where a.workshop = w.id and a.status in ('accepted', 'waiting', 'declined') and a.decided_at is not null), '[]'::jsonb));
end;
$$;
comment on function public.results_to_send(uuid) is 'P2.19: the decided applications of a workshop, their messages, and how the emails stand.';
revoke all on function public.results_to_send(uuid) from public, anon;
grant execute on function public.results_to_send(uuid) to authenticated;

create function public.hold_results(workshop uuid, hold boolean)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_review(hold_results.workshop, true);
  if hold_results.hold is null then
    raise exception 'On or off' using errcode = '22023';
  end if;
  update public.workshops x set hold_results = hold_results.hold where x.id = hold_results.workshop;
end;
$$;
comment on function public.hold_results(uuid, boolean) is 'P2.19: whether decisions wait until the organisers send them.';
revoke all on function public.hold_results(uuid, boolean) from public, anon;
grant execute on function public.hold_results(uuid, boolean) to authenticated;

-- A group's message, or one person's own; without a subject the own one goes.
create function public.save_result_message(
  workshop uuid, outcome text, application uuid, subject text, body text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  s text := nullif(btrim(coalesce(save_result_message.subject, '')), '');
  b text := nullif(btrim(coalesce(save_result_message.body, '')), '');
begin
  perform app.must_review(save_result_message.workshop, true);
  if (s is null) <> (b is null) or length(s) > 160 or length(b) > 4000
     or (save_result_message.outcome is null) = (save_result_message.application is null) then
    raise exception 'Not a message' using errcode = '22023';
  end if;
  if save_result_message.application is not null then
    if not exists (select 1 from public.workshop_applications a
        where a.id = save_result_message.application and a.workshop = save_result_message.workshop) then
      raise exception 'No such application' using errcode = 'P0002';
    end if;
    if s is null then
      delete from public.own_results o where o.application = save_result_message.application;
    else
      insert into public.own_results as o (application, subject, body, updated_by)
      values (save_result_message.application, s, b, me)
      on conflict on constraint own_results_pkey do update
        set subject = excluded.subject, body = excluded.body, updated_by = me, updated_at = now();
    end if;
    return;
  end if;
  if save_result_message.outcome not in ('accepted', 'waiting', 'declined') or s is null then
    raise exception 'Not a message' using errcode = '22023';
  end if;
  insert into public.result_messages as m (workshop, outcome, subject, body, updated_by)
  values (save_result_message.workshop, save_result_message.outcome, s, b, me)
  on conflict on constraint result_messages_pkey do update
    set subject = excluded.subject, body = excluded.body, updated_by = me, updated_at = now();
end;
$$;
comment on function public.save_result_message(uuid, text, uuid, text, text) is 'P2.19: the message of a group, or of one person instead.';
revoke all on function public.save_result_message(uuid, text, uuid, text, text) from public, anon;
grant execute on function public.save_result_message(uuid, text, uuid, text, text) to authenticated;

-- The fields filled in for one person. One pass, so a name can't bring in another field.
create function app.fill_result(words text, full_name text, place bigint)
returns text
language sql
immutable
set search_path = ''
as $$
  select coalesce(string_agg(case p.part
      when '{first_name}' then split_part(btrim(full_name), ' ', 1)
      when '{full_name}' then btrim(full_name)
      when '{place}' then coalesce(place::text, '')
      else p.part end, '' order by p.n), '')
    from regexp_split_to_table(
      regexp_replace(words, '(\{first_name\}|\{full_name\}|\{place\})', E'\x01\\1\x01', 'g'), E'\x01')
      with ordinality p(part, n)
$$;
revoke all on function app.fill_result(text, text, bigint) from public, anon, authenticated;

-- Tells the ones decided and not told yet: all, one group, or the applications named.
-- messages: the text of each group as the sender sees it, { "accepted": { subject, body } }.
create function public.send_results(
  workshop uuid, messages jsonb, outcome text default null, applications uuid[] default null, lang text default 'en')
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  g text;
  n int;
begin
  perform app.must_review(send_results.workshop, true);
  if send_results.lang is null or send_results.lang not in ('en', 'fr', 'ar')
     or (send_results.outcome is not null and send_results.outcome not in ('accepted', 'waiting', 'declined'))
     or jsonb_typeof(send_results.messages) is distinct from 'object' then
    raise exception 'Not a sending' using errcode = '22023';
  end if;
  -- Two people pressing Send at once: the second finds nothing left.
  perform 1 from public.workshop_applications a
    where a.workshop = send_results.workshop order by a.id for update;
  for g in select distinct a.status from public.workshop_applications a
      where a.workshop = send_results.workshop and a.decided_at is not null and a.answered_at is null
        and a.status in ('accepted', 'waiting', 'declined')
        and (send_results.outcome is null or a.status = send_results.outcome)
        and (send_results.applications is null or a.id = any (send_results.applications)) loop
    if length(btrim(coalesce(send_results.messages -> g ->> 'subject', ''))) not between 1 and 160
       or length(btrim(coalesce(send_results.messages -> g ->> 'body', ''))) not between 1 and 4000 then
      raise exception 'A group has no message' using errcode = '22023';
    end if;
  end loop;

  with told as (
    update public.workshop_applications a set answered_at = now(), updated_at = now()
     where a.workshop = send_results.workshop and a.decided_at is not null and a.answered_at is null
       and a.status in ('accepted', 'waiting', 'declined')
       and (send_results.outcome is null or a.status = send_results.outcome)
       and (send_results.applications is null or a.id = any (send_results.applications))
    returning a.*
  ), said as (
    select t.id, t.person, t.status, app.fill_result(coalesce(o.subject, send_results.messages -> t.status ->> 'subject'), p.full_name, x.place) as subject,
           app.fill_result(coalesce(o.body, (send_results.messages -> t.status ->> 'body')
             || coalesce(E'\n\n' || t.message, '')), p.full_name, x.place) as body
      from told t
      join public.profiles p on p.id = t.person and p.closed_at is null
      left join public.own_results o on o.application = t.id
      cross join lateral (
        select case when t.status = 'waiting' then (
          select count(*) from public.workshop_applications q
           where q.workshop = t.workshop and q.status = 'waiting' and (q.sent_at, q.id) <= (t.sent_at, t.id)) end as place) x
  ), noted as (
    insert into public.inbox_notes (person, kind, data)
    select s.person, 'result', jsonb_build_object('workshop', send_results.workshop, 'outcome', s.status,
             'title', btrim(s.subject), 'body', jsonb_build_array(jsonb_build_object('t', btrim(s.body))))
      from said s
    returning 1
  ), queued as (
    insert into app.emails (sender, person, workshop, kind, subject, body, lang)
    select me, s.person, send_results.workshop, 'result', btrim(s.subject), btrim(s.body), send_results.lang from said s
    returning 1
  ), logged as (
    insert into app.audit_log (actor, action, subject, row_id, person, new)
    select me, 'update', 'workshop_applications', t.id::text, t.person,
           jsonb_build_object('workshop', send_results.workshop, 'status', t.status, 'told', true)
      from told t
    returning 1
  )
  select count(*) into n from told, (select count(*) from noted) a, (select count(*) from queued) b, (select count(*) from logged) c;
  return jsonb_build_object('sent', n, 'emails', app.result_emails(send_results.workshop));
end;
$$;
comment on function public.send_results(uuid, jsonb, text, uuid[], text) is 'P2.19: tells the decided applicants, in their Inbox at once and by email.';
revoke all on function public.send_results(uuid, jsonb, text, uuid[], text) from public, anon;
grant execute on function public.send_results(uuid, jsonb, text, uuid[], text) to authenticated;

-- "Send the 3 again".
create function public.retry_result_emails(workshop uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_review(retry_result_emails.workshop, true);
  update app.emails e set state = 'waiting', send_after = now(), taken_at = null
   where e.workshop = retry_result_emails.workshop and e.kind = 'result' and e.state = 'failed';
  return app.result_emails(retry_result_emails.workshop);
end;
$$;
comment on function public.retry_result_emails(uuid) is 'P2.19: the emails that weren''t sent wait to be sent again.';
revoke all on function public.retry_result_emails(uuid) from public, anon;
grant execute on function public.retry_result_emails(uuid) to authenticated;

-- For the server only: the next few emails, one caller at a time. With a sender, only what
-- they sent; without, everything due (the morning's call).
create function public.take_emails(sender uuid default null, how_many int default 5)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  room int;
  taken jsonb;
begin
  perform pg_advisory_xact_lock(hashtext('app.emails'));
  update app.emails e set state = 'failed'
   where e.state = 'sending' and e.taken_at < now() - interval '10 minutes';
  select 450 - count(*) into room from app.emails e
   where e.state in ('sent', 'sending') and e.taken_at > now() - interval '24 hours';
  if room <= 0 then
    -- The next 08:00 in Algiers.
    update app.emails e set send_after = ((now() at time zone 'Africa/Algiers' - interval '8 hours')::date + 1 + time '08:00') at time zone 'Africa/Algiers'
     where e.state = 'waiting' and e.send_after <= now();
    return '[]'::jsonb;
  end if;
  with due as (
    select e.id from app.emails e
     where e.state = 'waiting' and e.send_after <= now()
       and (take_emails.sender is null or e.sender = take_emails.sender)
     order by e.created_at, e.id
     limit least(room, greatest(1, least(coalesce(how_many, 5), 20)))
     for update
  ), now_sending as (
    update app.emails e set state = 'sending', taken_at = now()
      from due where e.id = due.id
    returning e.*
  )
  select coalesce(jsonb_agg(jsonb_build_object('id', s.id, 'email', coalesce(u.email, ''),
      'subject', s.subject, 'body', s.body, 'lang', s.lang)), '[]'::jsonb) into taken
    from now_sending s left join auth.users u on u.id = s.person;
  return taken;
end;
$$;
comment on function public.take_emails(uuid, int) is 'For the server: the next emails to send, within Gmail''s day.';
revoke all on function public.take_emails(uuid, int) from public, anon, authenticated;
grant execute on function public.take_emails(uuid, int) to service_role;

create function public.email_done(email uuid, ok boolean)
returns void
language sql
security definer
set search_path = ''
as $$
  update app.emails e set state = case when email_done.ok then 'sent' else 'failed' end
   where e.id = email_done.email and e.state = 'sending'
$$;
comment on function public.email_done(uuid, boolean) is 'For the server: how an email went.';
revoke all on function public.email_done(uuid, boolean) from public, anon, authenticated;
grant execute on function public.email_done(uuid, boolean) to service_role;
