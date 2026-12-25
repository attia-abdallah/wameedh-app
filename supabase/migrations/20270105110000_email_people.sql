-- P2.18 Email people (R27): one email to each person of a list, on their own, from the
-- club's Gmail. They wait in app.emails like the results (20270102130000): a few at a time,
-- within Gmail's day, the rest the next morning.

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''email_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create table public.people_emails (
  id uuid primary key default gen_random_uuid(),
  sender uuid references public.profiles (id) on delete set null,
  -- The workshop whose applicants they are; none: members, from People.
  workshop uuid references public.workshops (id) on delete cascade,
  -- "accepted, group A", as the sender's list said it.
  told text not null default '' check (length(told) <= 300),
  people int not null check (people between 1 and 5000),
  subject text not null check (length(btrim(subject)) between 1 and 160),
  body text not null check (length(btrim(body)) between 1 and 4000),
  -- One file goes with it, 5 MB at most.
  file uuid references public.files (id) on delete set null,
  created_at timestamptz not null default now()
);
comment on table public.people_emails is 'P2.18: an email written to several people; read and written by the functions only.';
create index people_emails_workshop on public.people_emails (workshop, created_at desc);
create index people_emails_sender on public.people_emails (sender, created_at desc);
alter table public.people_emails enable row level security;
revoke all on public.people_emails from anon, authenticated;

alter table app.emails add column batch uuid references public.people_emails (id) on delete cascade;
create index emails_batch on app.emails (batch) where batch is not null;

-- "Hello Amina," instead of "Hello,": into the greeting it starts with, or a new one.
create function app.greet(words text, full_name text, lang text)
returns text
language plpgsql
immutable
set search_path = ''
as $$
declare
  first text := split_part(btrim(full_name), ' ', 1);
  -- The greeting, then what follows it: a comma, a mark or the end of the line.
  hello text[] := regexp_match(ltrim(words), '^(hello|hi|dear|bonjour|bonsoir|salut|cher|chère|مرحبًا|مرحبا|أهلًا|السلام عليكم)\s*([,،!\n].*|$)', 'is');
begin
  if hello is not null then
    return hello[1] || ' ' || first || hello[2];
  end if;
  return case greet.lang when 'fr' then 'Bonjour ' || first || ',' when 'ar' then 'مرحبًا ' || first || '،' else 'Hello ' || first || ',' end
    || E'\n\n' || words;
end;
$$;
revoke all on function app.greet(text, text, text) from public, anon, authenticated;

-- May the signed-in person email this list?
create function app.must_email(w uuid)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if w is not null then
    perform app.must_review(w, true);
  elsif not coalesce(app.holds((select auth.uid()), 'people', false, null) and app.holds((select auth.uid()), 'notify', true, null), false) then
    raise exception 'Emailing members needs the powers to see and to notify them' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.must_email(uuid) from public, anon, authenticated;

create function app.batch_emails(b uuid)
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
  from app.emails e where e.batch = b
$$;
revoke all on function app.batch_emails(uuid) from public, anon, authenticated;

create function public.email_people(workshop uuid, people uuid[], subject text, body text, told text default '',
  first_name boolean default true, lang text default 'en', file uuid default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  made uuid;
  n int;
begin
  perform app.must_email(email_people.workshop);
  if length(btrim(coalesce(email_people.subject, ''))) not between 1 and 160
     or length(btrim(coalesce(email_people.body, ''))) not between 1 and 4000
     or email_people.lang not in ('en', 'fr', 'ar')
     or coalesce(cardinality(email_people.people), 0) not between 1 and 5000 then
    raise exception 'Not an email' using errcode = '22023';
  end if;
  if email_people.file is not null and not exists (select 1 from public.files f
       where f.id = email_people.file and f.purpose = 'email_file' and f.owner = me
         and not exists (select 1 from public.people_emails x where x.file = f.id)) then
    raise exception 'Not a file sent for this email' using errcode = '22023';
  end if;
  -- Only who is in that list: an applicant who didn't withdraw, or a member.
  select count(distinct p.id) into n
    from unnest(email_people.people) x join public.profiles p on p.id = x and p.closed_at is null
   where email_people.workshop is null
      or exists (select 1 from public.workshop_applications a
                  where a.workshop = email_people.workshop and a.person = p.id and a.status <> 'withdrawn');
  if n = 0 then
    raise exception 'Nobody to send it to' using errcode = 'P0002';
  end if;
  insert into public.people_emails (sender, workshop, told, people, subject, body, file)
  values (me, email_people.workshop, left(coalesce(email_people.told, ''), 300), n, btrim(email_people.subject), btrim(email_people.body), email_people.file)
  returning id into made;
  insert into app.emails (sender, person, workshop, kind, subject, body, lang, batch)
  select me, p.id, email_people.workshop, 'people', btrim(email_people.subject),
         case when email_people.first_name then app.greet(btrim(email_people.body), p.full_name, email_people.lang) else btrim(email_people.body) end,
         email_people.lang, made
    from (select distinct unnest(email_people.people) as x) d join public.profiles p on p.id = d.x and p.closed_at is null
   where email_people.workshop is null
      or exists (select 1 from public.workshop_applications a
                  where a.workshop = email_people.workshop and a.person = p.id and a.status <> 'withdrawn');
  insert into app.audit_log (actor, action, subject, row_id, new)
  values (me, 'insert', 'people_emails', made::text,
          jsonb_strip_nulls(jsonb_build_object('workshop', email_people.workshop, 'reached', n)));
  return jsonb_build_object('id', made, 'people', n);
end;
$$;
comment on function public.email_people(uuid, uuid[], text, text, text, boolean, text, uuid) is 'P2.18: one email to each of these people, waiting to be sent.';
revoke all on function public.email_people(uuid, uuid[], text, text, text, boolean, text, uuid) from public, anon;
grant execute on function public.email_people(uuid, uuid[], text, text, text, boolean, text, uuid) to authenticated;

-- What was sent from this list before, newest first, and how each one stands.
create function public.people_emails_sent(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.must_email(people_emails_sent.workshop);
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', e.id, 'subject', e.subject, 'body', e.body, 'told', e.told,
             'people', e.people, 'by', (select p.full_name from public.profiles p where p.id = e.sender),
             'file', (select f.name from public.files f where f.id = e.file),
             'at', to_char(e.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD HH24:MI'),
             'today', (e.created_at at time zone 'Africa/Algiers')::date = (now() at time zone 'Africa/Algiers')::date,
             'emails', app.batch_emails(e.id))) order by e.created_at desc, e.id)
      from (select * from public.people_emails x where x.workshop is not distinct from people_emails_sent.workshop
             order by x.created_at desc limit 50) e), '[]'::jsonb);
end;
$$;
comment on function public.people_emails_sent(uuid) is 'P2.18: the emails already written to people of a list.';
revoke all on function public.people_emails_sent(uuid) from public, anon;
grant execute on function public.people_emails_sent(uuid) to authenticated;

-- The ones Gmail refused, again.
create function public.retry_people_email(email uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  one public.people_emails;
begin
  select * into one from public.people_emails x where x.id = retry_people_email.email;
  if not found then
    raise exception 'No such email' using errcode = 'P0002';
  end if;
  perform app.must_email(one.workshop);
  update app.emails e set state = 'waiting', send_after = now(), taken_at = null, sender = (select auth.uid())
   where e.batch = one.id and e.state = 'failed';
  return app.batch_emails(one.id);
end;
$$;
comment on function public.retry_people_email(uuid) is 'P2.18: the emails of one message that weren''t sent wait to be sent again.';
revoke all on function public.retry_people_email(uuid) from public, anon;
grant execute on function public.retry_people_email(uuid) to authenticated;

-- The server hands the file over with each email.
create or replace function public.take_emails(sender uuid default null, how_many int default 5)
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
      'subject', s.subject, 'body', s.body, 'lang', s.lang,
      'file', (select jsonb_build_object('drive_id', f.drive_id, 'name', f.name, 'mime', f.mime)
                 from public.people_emails b join public.files f on f.id = b.file where b.id = s.batch))), '[]'::jsonb) into taken
    from now_sending s left join auth.users u on u.id = s.person;
  return taken;
end;
$$;

-- The email's file. May this person email some list? Sending checks which.
create function public.email_file_may(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(email_file_may.viewer, 'people', false, null) and app.holds(email_file_may.viewer, 'notify', true, null), false)
      or exists (select 1 from public.workshops w where w.published_at is not null and app.edits_workshop(email_file_may.viewer, w.id));
$$;
comment on function public.email_file_may(uuid) is 'P2.18: whether this person may send a file for an email; the server asks.';
revoke all on function public.email_file_may(uuid) from public, anon, authenticated;
grant execute on function public.email_file_may(uuid) to service_role;

create function public.email_file_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not public.email_file_may(viewer) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (email_file_add.file ->> 'drive_id', email_file_add.file ->> 'name', email_file_add.file ->> 'mime',
          (email_file_add.file ->> 'size')::bigint, 'email_file', viewer)
  returning id into made;
  return made;
end;
$$;
comment on function public.email_file_add(uuid, jsonb) is 'P2.18: records a file sent for an email; the server asks.';
revoke all on function public.email_file_add(uuid, jsonb) from public, anon, authenticated;
grant execute on function public.email_file_add(uuid, jsonb) to service_role;

-- Files no email went with, for the trash: those of `files` this person sent, and what was
-- sent a week ago. `gone`: the Drive has them in its trash, and the app forgets them.
create function public.email_files_unused(viewer uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  asked uuid[] := coalesce(email_files_unused.files, '{}');
begin
  if email_files_unused.gone then
    delete from public.files f where f.id = any (asked) and f.purpose = 'email_file'
       and (f.owner = email_files_unused.viewer or f.created_at < now() - interval '7 days')
       and not exists (select 1 from public.people_emails e where e.file = f.id);
    return '[]'::jsonb;
  end if;
  return coalesce((select jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id))
    from (select f.id, f.drive_id from public.files f
           where f.purpose = 'email_file' and not exists (select 1 from public.people_emails e where e.file = f.id)
             and ((f.id = any (asked) and f.owner = email_files_unused.viewer) or f.created_at < now() - interval '7 days')
           order by f.created_at limit 50) u), '[]'::jsonb);
end;
$$;
comment on function public.email_files_unused(uuid, uuid[], boolean) is 'P2.18: emails'' files that go to the Drive''s trash; the server asks.';
revoke all on function public.email_files_unused(uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.email_files_unused(uuid, uuid[], boolean) to service_role;
