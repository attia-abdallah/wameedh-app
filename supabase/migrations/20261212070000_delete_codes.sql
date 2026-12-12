-- P0.21 Delete account, with an email code (abdallah, 12 Dec): after the person types
-- their username, the server emails a 6-digit code and deletes only once it is entered.
-- Codes are kept hashed, work 10 minutes and 5 tries (as P0.12), and a new one can be
-- asked once a minute. Only the server (service key) uses these.

create table app.delete_codes (
  person uuid primary key references public.profiles (id) on delete cascade,
  code_hash text not null,
  sent_at timestamptz not null default now(),
  tries int not null default 0
);
comment on table app.delete_codes is 'P0.21: the last delete code each person was sent, hashed, and the wrong tries since.';
alter table app.delete_codes enable row level security;
revoke all on app.delete_codes from public, anon, authenticated;

-- A new code for this person, or null when one went out less than a minute ago.
create function public.delete_code_new(person uuid)
returns text
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  code text := lpad(((('x' || encode(extensions.gen_random_bytes(4), 'hex'))::bit(32)::bigint) % 1000000)::text, 6, '0');
begin
  if exists (select 1 from app.delete_codes d where d.person = delete_code_new.person and d.sent_at > now() - interval '1 minute') then
    return null;
  end if;
  insert into app.delete_codes (person, code_hash, sent_at, tries)
  values (delete_code_new.person, encode(extensions.digest(code, 'sha256'), 'hex'), now(), 0)
  on conflict (person) do update set code_hash = excluded.code_hash, sent_at = excluded.sent_at, tries = 0;
  return code;
end;
$$;

-- ok (and the code is spent), wrong, expired or too_many.
create function public.delete_code_check(person uuid, code text)
returns text
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  d app.delete_codes;
begin
  select * into d from app.delete_codes c where c.person = delete_code_check.person for update;
  if not found or d.sent_at < now() - interval '10 minutes' then
    return 'expired';
  end if;
  if d.tries >= 5 then
    return 'too_many';
  end if;
  if d.code_hash = encode(extensions.digest(btrim(code), 'sha256'), 'hex') then
    delete from app.delete_codes c where c.person = delete_code_check.person;
    return 'ok';
  end if;
  update app.delete_codes c set tries = c.tries + 1 where c.person = delete_code_check.person;
  return case when d.tries + 1 >= 5 then 'too_many' else 'wrong' end;
end;
$$;

revoke all on function public.delete_code_new(uuid) from public, anon, authenticated;
revoke all on function public.delete_code_check(uuid, text) from public, anon, authenticated;
grant execute on function public.delete_code_new(uuid) to service_role;
grant execute on function public.delete_code_check(uuid, text) to service_role;
