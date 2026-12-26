-- P2.15 Notifications: what lands in Inbox also reaches the person's phone or browser.
--
-- * public.devices: where to reach someone. A device belongs to whoever signed in on it
--   last, and leaves the list when they sign out or when it stops existing.
-- * public.notify_off: the types a person switched off in Settings (P0.20), on every
--   device; Inbox keeps the notes all the same.
-- * app.push_queue: the notes still to send. The trigger on public.inbox_notes fills it,
--   then asks the server (POST /api/push) to empty it. The call carries nothing and only
--   makes the server read the queue, so anybody may make it. Asked again every 5 minutes
--   while something waits.
-- * public.push_due / public.push_done: for the server only.
-- * "Also by email" (P0.46, R93) goes to the people no device is known for.

create table public.devices (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  kind text not null check (kind in ('android', 'web')),
  -- Firebase's token, or the browser's own push address with its two keys.
  address text not null unique check (length(address) between 20 and 2000),
  keys jsonb,
  lang text not null default 'en' check (lang in ('en', 'fr', 'ar')),
  added_at timestamptz not null default now(),
  seen_at timestamptz not null default now(),
  check (kind = 'android' and keys is null
    or kind = 'web' and address ~ '^https://[^[:space:]]+$' and keys is not null and keys ?& array['p256dh', 'auth'])
);
comment on table public.devices is 'P2.15: the phones and browsers that get someone''s notifications.';
create index devices_person on public.devices (person);
alter table public.devices enable row level security;
revoke all on public.devices from anon, authenticated;

create table public.notify_off (
  person uuid not null references public.profiles (id) on delete cascade,
  type text not null check (type in ('applied', 'new', 'news')),
  primary key (person, type)
);
comment on table public.notify_off is 'P0.20: the notifications a person switched off.';
alter table public.notify_off enable row level security;
revoke all on public.notify_off from anon, authenticated;

create table app.push_queue (
  note uuid primary key references public.inbox_notes (id) on delete cascade,
  added_at timestamptz not null default now(),
  taken_at timestamptz,
  tries int not null default 0
);
comment on table app.push_queue is 'P2.15: the notes still to send to a device.';
revoke all on app.push_queue from public, anon, authenticated;

create function public.register_device(kind text, address text, keys jsonb default null, lang text default 'en')
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
begin
  if me is null or not exists (select 1 from public.profiles p where p.id = me and p.closed_at is null) then
    raise exception 'Notifications need an account' using errcode = '42501';
  end if;
  insert into public.devices as d (person, kind, address, keys, lang)
  values (me, register_device.kind, register_device.address, register_device.keys, coalesce(register_device.lang, 'en'))
  on conflict on constraint devices_address_key do update
    set person = excluded.person, kind = excluded.kind, keys = excluded.keys, lang = excluded.lang, seen_at = now();
  -- Ten devices each: the ones not opened for longest go first.
  delete from public.devices d where d.id in (
    select x.id from public.devices x where x.person = me order by x.seen_at desc, x.id offset 10);
exception
  when check_violation then
    raise exception 'Not a device' using errcode = '22023';
end;
$$;
comment on function public.register_device(text, text, jsonb, text) is 'P2.15: my notifications come to this device too.';

-- Asked before the session ends.
create function public.forget_device(address text)
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  delete from public.devices d where d.address = forget_device.address and d.person = (select auth.uid())
$$;
comment on function public.forget_device(text) is 'P2.15: nothing of mine comes to this device any more.';

create function public.my_notify_off()
returns text[]
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(array_agg(o.type order by o.type), '{}') from public.notify_off o where o.person = (select auth.uid())
$$;
comment on function public.my_notify_off() is 'P0.20: the notifications I switched off.';

create function public.set_notify(type text, wanted boolean)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Notifications need an account' using errcode = '42501';
  end if;
  if set_notify.type is null or set_notify.type not in ('applied', 'new', 'news') or wanted is null then
    raise exception 'Not a notification' using errcode = '22023';
  end if;
  if wanted then
    delete from public.notify_off o where o.person = me and o.type = set_notify.type;
  else
    insert into public.notify_off (person, type) values (me, set_notify.type) on conflict do nothing;
  end if;
end;
$$;
comment on function public.set_notify(text, boolean) is 'P0.20: a type of notification on or off, on all my devices.';

-- The switch a note answers to; null when none does (a title, a ticket, a message to me).
create function app.note_type(kind text)
returns text
language sql
immutable
set search_path = ''
as $$
  select case when kind in ('result', 'reminder', 'seat', 'workshop_message') then 'applied' end
$$;

create function app.push_kick()
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if to_regprocedure('net.http_post(text,jsonb,jsonb,jsonb,integer)') is not null then
    execute $call$ select net.http_post(url := 'https://app.wameedh.tech/api/push', body := '{}'::jsonb) $call$;
  end if;
exception
  -- A note is never lost because the call failed: the job below asks again.
  when others then
    raise warning 'push: %', sqlerrm;
end;
$$;

create function app.queue_push()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  insert into app.push_queue (note)
  select n.id from added n
   where exists (select 1 from public.devices d where d.person = n.person)
     and not exists (select 1 from public.notify_off o where o.person = n.person and o.type = app.note_type(n.kind))
  on conflict do nothing;
  if found then
    perform app.push_kick();
  end if;
  return null;
end;
$$;
create trigger push after insert on public.inbox_notes
  referencing new table as added for each statement execute function app.queue_push();

-- What a note says needs the names its ids stand for: the same for Inbox and a push.
create function app.note_data(kept jsonb)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select (kept - '{batch,by_email,emailed}'::text[]) || jsonb_strip_nulls(jsonb_build_object(
    'by_name', coalesce(kept ->> 'by_name', kept ->> 'from_name',
      (select p.full_name from public.profiles p where p.id::text = kept ->> 'by')),
    'workshop', coalesce(kept -> 'workshop', kept -> 'event'),
    'workshop_name', coalesce(kept ->> 'name',
      (select w.name from public.workshops w where w.id::text = coalesce(kept ->> 'workshop', kept ->> 'event')))))
$$;

create or replace function public.my_inbox(before uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  first public.inbox_notes;
  notes jsonb;
begin
  if me is null then
    raise exception 'Inbox needs an account' using errcode = '42501';
  end if;
  if before is not null then
    select * into first from public.inbox_notes n where n.id = before and n.person = me;
    if not found then
      raise exception 'No such note' using errcode = 'P0002';
    end if;
  end if;
  -- One more than a page, to know whether there are older ones.
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', n.id, 'kind', n.kind, 'read', n.read_at is not null,
      'day', to_char(n.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
      'time', to_char(n.created_at at time zone 'Africa/Algiers', 'HH24:MI'),
      'data', app.note_data(n.data)) order by n.created_at desc, n.id desc), '[]'::jsonb)
    into notes
    from (select * from public.inbox_notes x
           where x.person = me and (before is null or (x.created_at, x.id) < (first.created_at, first.id))
           order by x.created_at desc, x.id desc limit 51) n;
  return jsonb_build_object(
    'unread', public.inbox_unread(),
    'older', jsonb_array_length(notes) > 50,
    'notes', case when jsonb_array_length(notes) > 50 then notes - 50 else notes end);
end;
$$;

-- Notes nobody took, or whose sender went silent for two minutes. After five tries, or a
-- day, a note stays in Inbox only.
create function public.push_due(most int default 100)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  due jsonb;
begin
  delete from app.push_queue q using public.inbox_notes n
   where n.id = q.note and (n.read_at is not null or q.added_at < now() - interval '1 day'
     or (q.tries >= 5 and q.taken_at < now() - interval '2 minutes'));
  with taken as (
    update app.push_queue q set taken_at = now(), tries = q.tries + 1
     where q.note in (
       select x.note from app.push_queue x
        where x.tries < 5 and (x.taken_at is null or x.taken_at < now() - interval '2 minutes')
        order by x.added_at, x.note limit least(greatest(coalesce(most, 100), 1), 500)
        for update skip locked)
    returning q.note
  )
  select coalesce(jsonb_agg(jsonb_build_object(
      'note', n.id, 'kind', n.kind, 'data', app.note_data(n.data),
      'devices', (select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', d.id, 'kind', d.kind, 'address', d.address, 'keys', d.keys, 'lang', d.lang))), '[]'::jsonb)
        from public.devices d where d.person = n.person))), '[]'::jsonb)
    into due
    from taken join public.inbox_notes n on n.id = taken.note;
  return due;
end;
$$;
comment on function public.push_due(int) is 'P2.15, for the server: the next notes to send, with the devices of each.';

create function public.push_done(sent uuid[], gone uuid[] default '{}')
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  delete from app.push_queue q where q.note = any (sent);
  delete from public.devices d where d.id = any (gone);
$$;
comment on function public.push_done(uuid[], uuid[]) is 'P2.15, for the server: these are sent; these devices don''t exist any more.';

create function app.push_again()
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if exists (select 1 from app.push_queue q where coalesce(q.taken_at, q.added_at) < now() - interval '2 minutes') then
    perform app.push_kick();
  end if;
end;
$$;
select cron.schedule('push', '*/5 * * * *', 'select app.push_again()');

-- P0.46: how many of them no device is known for, for "Also by email".
create function public.without_push(people uuid[])
returns int
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'notify', true, null) then
    raise exception 'Sending notifications needs the notify power' using errcode = '42501';
  end if;
  return (select count(*) from public.profiles p where p.id = any (people) and p.closed_at is null
    and not exists (select 1 from public.devices d where d.person = p.id));
end;
$$;
comment on function public.without_push(uuid[]) is 'P0.46: how many of these people get no notification on a device.';

create or replace function public.notify_emails(batch uuid, sender uuid)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  emails jsonb;
begin
  with mine as (
    update public.inbox_notes n
    set data = n.data || '{"emailed": true}'::jsonb
    where n.kind = 'message' and n.data ->> 'batch' = batch::text
      and n.data ->> 'from' = sender::text and (n.data ->> 'by_email')::boolean
      and not n.data ? 'emailed' and n.created_at > now() - interval '15 minutes'
      and not exists (select 1 from public.devices d where d.person = n.person)
    returning n.person, n.data
  )
  select coalesce(jsonb_agg(jsonb_build_object(
      'email', u.email, 'tone', m.data ->> 'tone', 'title', m.data ->> 'title',
      'body', m.data -> 'body', 'from_name', m.data ->> 'from_name')), '[]'::jsonb)
  into emails
  from mine m join auth.users u on u.id = m.person
  where coalesce(u.email, '') <> '';
  return emails;
end;
$$;

revoke all on function app.note_type(text), app.push_kick(), app.queue_push(), app.note_data(jsonb), app.push_again()
  from public, anon, authenticated;
revoke all on function public.register_device(text, text, jsonb, text), public.forget_device(text), public.my_notify_off(),
  public.set_notify(text, boolean), public.without_push(uuid[]), public.push_due(int), public.push_done(uuid[], uuid[])
  from public, anon, authenticated, service_role;
grant execute on function public.register_device(text, text, jsonb, text), public.forget_device(text), public.my_notify_off(),
  public.set_notify(text, boolean), public.without_push(uuid[]) to authenticated;
grant execute on function public.push_due(int), public.push_done(uuid[], uuid[]) to service_role;

-- The extension that makes the call; a database without it (the tests' own) only keeps the queue.
do $$
begin
  if exists (select 1 from pg_available_extensions where name = 'pg_net') then
    create extension if not exists pg_net;
  end if;
end;
$$;
