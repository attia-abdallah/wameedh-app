-- P0.22 Session ended or suspended: what the person sees when an admin paused their
-- applying (R12) or closed their account (R138). The admin side writes these later
-- (P0.36 Suspend or ban, P0.31b Close an account); this is what the screens read.

-- Closed accounts (R138) ---------------------------------------------------------------
-- Closing also bans the sign-in in Supabase Auth (banned_until), which check_login
-- already answers with "closed". These say since when, and which account holds the
-- same student ID, if any.
alter table public.profiles
  add column closed_at timestamptz,
  add column closed_other uuid references public.profiles (id) on delete set null;
comment on column public.profiles.closed_at is 'When an admin closed the account (P0.31b, R138); null while open.';
comment on column public.profiles.closed_other is 'The other account with the same student ID, when that is why it was closed (P0.22 says to sign in with it).';
-- Neither is in the update grant of profiles: only the admin side sets them.

create or replace function public.check_login(identifier text, password text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  ident text := btrim(coalesce(identifier, ''));
  max_tries constant int := 5;
  lock_for constant interval := interval '15 minutes';
  u auth.users%rowtype;
  tries int;
begin
  if ident = '' or coalesce(password, '') = '' then
    return jsonb_build_object('status', 'unknown');
  end if;

  if position('@' in ident) > 0 then
    select * into u from auth.users where lower(email) = lower(ident);
  elsif ident ~ '^[+0-9 ().-]+$' then
    select a.* into u from auth.users a join public.profiles p on p.id = a.id
      where p.phone = app.normalize_phone(ident);
  else
    select a.* into u from auth.users a join public.profiles p on p.id = a.id
      where lower(p.username) = lower(ident);
  end if;

  if u.id is null then
    return jsonb_build_object('status', 'unknown');
  end if;
  if u.banned_until is not null and u.banned_until > now() then
    -- A-410, R138. With the right password, P0.22 says which account and since when,
    -- and whether another account holds the same student ID.
    if u.encrypted_password is not null
       and u.encrypted_password = extensions.crypt(password, u.encrypted_password) then
      return coalesce(
        (select jsonb_strip_nulls(jsonb_build_object(
           'status', 'closed',
           'username', p.username,
           'email', u.email,
           'closed_on', to_char(p.closed_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
           'other', p.closed_other is not null))
         from public.profiles p where p.id = u.id),
        jsonb_build_object('status', 'closed'));
    end if;
    return jsonb_build_object('status', 'closed');
  end if;

  delete from app.login_failures where user_id = u.id and failed_at <= now() - lock_for;
  select count(*) into tries from app.login_failures where user_id = u.id;
  if tries >= max_tries then
    return jsonb_build_object('status', 'locked');  -- A-429
  end if;

  if u.encrypted_password is not null
     and u.encrypted_password = extensions.crypt(password, u.encrypted_password) then
    delete from app.login_failures where user_id = u.id;
    if u.email_confirmed_at is null then
      return jsonb_build_object('status', 'unverified', 'email', u.email);  -- P0.12
    end if;
    return jsonb_build_object('status', 'ok', 'email', u.email);
  end if;

  insert into app.login_failures (user_id) values (u.id);
  tries := tries + 1;
  if tries >= max_tries then
    return jsonb_build_object('status', 'locked');
  end if;
  return jsonb_build_object('status', 'wrong', 'tries', tries, 'max', max_tries);
end;
$$;

-- Suspensions (R12) --------------------------------------------------------------------
-- Never automatic: the president or the app admin writes a message the person reads
-- once, and a reason that stays in the log for the app admin.
create table public.suspensions (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  since date not null default (now() at time zone 'Africa/Algiers')::date,
  until date,
  message text not null check (length(btrim(message)) between 1 and 2000),
  -- Who wrote it, as they were named then ("Yacine Ouali", "president").
  from_name text not null check (length(btrim(from_name)) between 1 and 200),
  from_title text,
  reason text,
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  -- "Understood" pressed: the screen never shows again (R12).
  seen_at timestamptz,
  check (until is null or until >= since)
);
comment on table public.suspensions is 'R12: applying paused by the president or the app admin. The person reads the message once (P0.22); the reason is for the log.';
create index suspensions_person on public.suspensions (person, created_at desc);

alter table public.suspensions enable row level security;
-- No policies: the person reads their message through my_suspension(), never the
-- reason; the admin side comes with P0.36.
revoke all on public.suspensions from anon, authenticated;

create function public.my_suspension()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', s.id, 'since', s.since, 'until', s.until, 'message', s.message,
    'from_name', s.from_name, 'from_title', s.from_title))
  from public.suspensions s
  where s.person = (select auth.uid())
    and s.seen_at is null
    and (s.until is null or s.until >= (now() at time zone 'Africa/Algiers')::date)
  order by s.created_at desc
  limit 1;
$$;
comment on function public.my_suspension() is 'P0.22: the signed-in person''s suspension not yet read, without the reason; null when there is none.';
revoke all on function public.my_suspension() from public;
grant execute on function public.my_suspension() to authenticated;

create function public.suspension_seen(suspension uuid)
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  update public.suspensions set seen_at = now()
  where id = suspension and person = (select auth.uid()) and seen_at is null;
$$;
comment on function public.suspension_seen(uuid) is 'P0.22 "Understood": the person read it; it never shows again (R12).';
revoke all on function public.suspension_seen(uuid) from public;
grant execute on function public.suspension_seen(uuid) to authenticated;
