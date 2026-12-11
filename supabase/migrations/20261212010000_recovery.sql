-- Forgot password (P0.14), decided 11 Dec 2026 (docs/decisions/2026-12-11-accounts.md).
--
-- * The person types a username, an email or a phone. The account's email never reaches
--   the app: the server function /api/recover finds it here, asks Supabase Auth to send
--   the code, and returns the email partly hidden (am…bk@gmail.com) unless the person
--   typed it. The app then checks the code through /api/recover/verify with the
--   account's id, never with the email.
-- * Five wrong codes stop that code (A-429) until a new one is sent. Supabase answers a
--   wrong and an expired code the same way, so the time the code was sent is kept here
--   to tell them apart (10 minutes, otp_expiry).
-- * Only the server (service role) may call these functions.

create table app.recoveries (
  user_id uuid primary key references auth.users (id) on delete cascade,
  sent_at timestamptz not null default now(),
  wrong int not null default 0
);
comment on table app.recoveries is 'P0.14: when the last reset code was sent, and how many wrong codes followed.';
alter table app.recoveries enable row level security;

-- The account behind a username, an email or a phone (as log in reads them).
create or replace function app.find_account(identifier text)
returns uuid
language sql
stable
security definer
set search_path = ''
as $$
  select case
    when position('@' in btrim(identifier)) > 0 then
      (select id from auth.users where lower(email) = lower(btrim(identifier)))
    when btrim(identifier) ~ '^[+0-9 ().-]+$' then
      (select id from public.profiles where phone = app.normalize_phone(btrim(identifier)))
    else
      (select id from public.profiles where lower(username) = lower(btrim(identifier)))
  end;
$$;
revoke all on function app.find_account(text) from public, anon, authenticated;

-- A code is about to be sent: the account and its email, or 'unknown'.
create or replace function public.recovery_start(identifier text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  uid uuid := app.find_account(coalesce(identifier, ''));
  mail text;
begin
  if uid is null then
    return jsonb_build_object('status', 'unknown');
  end if;
  select email into mail from auth.users where id = uid;
  insert into app.recoveries (user_id) values (uid)
    on conflict (user_id) do update set sent_at = now(), wrong = 0;
  return jsonb_build_object('status', 'ok', 'id', uid, 'email', mail);
end;
$$;

-- Before checking a code: 'locked' (A-429), 'expired', or 'ok' with the email.
create or replace function public.recovery_check(account uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select case
    when r.user_id is null then jsonb_build_object('status', 'expired')
    when r.wrong >= 5 then jsonb_build_object('status', 'locked')
    when r.sent_at < now() - interval '10 minutes' then jsonb_build_object('status', 'expired')
    else jsonb_build_object('status', 'ok', 'email', (select email from auth.users where id = account))
  end
  from (select account as id) a
  left join app.recoveries r on r.user_id = a.id;
$$;

-- After Supabase refused a code: counts it; 'locked' at the fifth.
create or replace function public.recovery_wrong(account uuid)
returns jsonb
language sql
volatile
security definer
set search_path = ''
as $$
  update app.recoveries set wrong = wrong + 1 where user_id = account
  returning jsonb_build_object('status', case when wrong >= 5 then 'locked' else 'wrong' end);
$$;

-- The code was right: the reset is used up.
create or replace function public.recovery_done(account uuid)
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  delete from app.recoveries where user_id = account;
$$;

revoke all on function public.recovery_start(text) from public, anon, authenticated;
revoke all on function public.recovery_check(uuid) from public, anon, authenticated;
revoke all on function public.recovery_wrong(uuid) from public, anon, authenticated;
revoke all on function public.recovery_done(uuid) from public, anon, authenticated;
grant execute on function public.recovery_start(text) to service_role;
grant execute on function public.recovery_check(uuid) to service_role;
grant execute on function public.recovery_wrong(uuid) to service_role;
grant execute on function public.recovery_done(uuid) to service_role;
