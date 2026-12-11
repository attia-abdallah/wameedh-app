-- Accounts (vision 4, P0.10 to P0.14).
--
-- * Supabase Auth owns the email and the password. Each account gets a profile row,
--   made by a trigger when the account is created, holding the full name from sign-up
--   (P0.11). Username and phone are kept here as their own columns, unique, because
--   people log in with them (vision 4); the other profile questions the admin edits
--   (P0.13, section 6.1) come with their own tables.
-- * Logging in goes through `public.check_login`: it finds the account from a
--   username, an email or a phone number, checks the password, and counts wrong
--   ones. Five wrong passwords lock the account for 15 minutes (A-429). It returns the
--   email only when the password is right, so nobody learns an address from a
--   username. The app then signs in with Supabase Auth as usual.

-- Profiles ---------------------------------------------------------------------------

create table public.profiles (
  id uuid primary key references auth.users (id) on delete cascade,
  full_name text not null check (length(btrim(full_name)) between 1 and 200),
  username text check (username ~ '^[A-Za-z0-9._]{3,30}$'),
  -- E.164, for example +213555123456 (app.normalize_phone).
  phone text check (phone ~ '^\+[0-9]{8,15}$'),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
comment on table public.profiles is 'One row per account: the name from sign-up, and the username and phone people can log in with.';

create unique index profiles_username_key on public.profiles (lower(username));
create unique index profiles_phone_key on public.profiles (phone);

create trigger profiles_touch before update on public.profiles
  for each row execute function app.touch_updated_at();

alter table public.profiles enable row level security;

-- For now a person sees and edits only their own profile; what others may see
-- follows with the powers (phase 0, People) and the admin's visibility settings.
create policy "own profile: read" on public.profiles
  for select to authenticated using (id = (select auth.uid()));
create policy "own profile: edit" on public.profiles
  for update to authenticated using (id = (select auth.uid())) with check (id = (select auth.uid()));

-- Supabase grants every new table to anon and authenticated by default; take that
-- back and give only what the policies above are for.
revoke all on public.profiles from anon, authenticated;
grant select, update (full_name, username, phone) on public.profiles to authenticated;

create or replace function app.create_profile()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  insert into public.profiles (id, full_name)
  values (new.id, coalesce(nullif(btrim(new.raw_user_meta_data ->> 'full_name'), ''), split_part(new.email, '@', 1)));
  return new;
end;
$$;
comment on function app.create_profile() is 'Trigger on auth.users: every new account gets its profile row.';

create trigger on_auth_user_created after insert on auth.users
  for each row execute function app.create_profile();

-- Phone numbers ----------------------------------------------------------------------

create or replace function app.normalize_phone(raw text)
returns text
language sql
immutable
set search_path = ''
as $$
  -- Algerian numbers are typed as 0555 12 34 56 or +213 555 12 34 56; both become
  -- +213555123456. Other countries need their + and code.
  select case
    when d is null or d = '' then null
    when d ~ '^0[0-9]{9}$' then '+213' || substr(d, 2)
    when d ~ '^00' then '+' || substr(d, 3)
    else '+' || d
  end
  from (select regexp_replace(raw, '[^0-9]', '', 'g') as d) s;
$$;
comment on function app.normalize_phone(text) is 'A typed phone number in E.164; Algerian local numbers get +213.';

-- Logging in -------------------------------------------------------------------------

create table app.login_failures (
  user_id uuid not null references auth.users (id) on delete cascade,
  failed_at timestamptz not null default now()
);
create index login_failures_recent on app.login_failures (user_id, failed_at);
comment on table app.login_failures is 'Wrong passwords, kept 15 minutes for the A-429 lock. Not exposed through the API.';
alter table app.login_failures enable row level security;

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
    return jsonb_build_object('status', 'closed');  -- A-410, R138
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
comment on function public.check_login(text, text) is
  'P0.10: finds the account from a username, email or phone, checks the password, counts wrong ones (5 lock it for 15 minutes, A-429). Returns the email only for the right password.';

revoke all on function public.check_login(text, text) from public;
grant execute on function public.check_login(text, text) to anon, authenticated;
