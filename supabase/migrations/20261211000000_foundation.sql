-- Foundation: the pieces every later table uses.
--
-- * Ids are UUID v7 (decided 11 Dec 2026): sortable by time and safe to create on the
--   device while offline. Postgres 17 has no built-in v7, so `app.uuid_v7()` makes one;
--   the app makes its own with the same layout (crates/core/src/id.rs).
-- * Times are `timestamptz`, stored in UTC and shown in Africa/Algiers.
-- * Every table gets row-level security in the migration that creates it
--   (vision 17.5); `app.touch_updated_at()` keeps `updated_at` honest.

create schema if not exists app;
comment on schema app is 'Wameedh helpers: ids, timestamps, power checks. Not exposed through the API.';

create or replace function app.uuid_v7()
returns uuid
language plpgsql
volatile
set search_path = ''
as $$
declare
  ms bigint := floor(extract(epoch from clock_timestamp()) * 1000);
  bytes bytea := uuid_send(gen_random_uuid());  -- 16 random bytes, built in
begin
  -- 48 bits of Unix milliseconds, then version 7 and the RFC 9562 variant.
  bytes := set_byte(bytes, 0, ((ms >> 40) & 255)::int);
  bytes := set_byte(bytes, 1, ((ms >> 32) & 255)::int);
  bytes := set_byte(bytes, 2, ((ms >> 24) & 255)::int);
  bytes := set_byte(bytes, 3, ((ms >> 16) & 255)::int);
  bytes := set_byte(bytes, 4, ((ms >> 8) & 255)::int);
  bytes := set_byte(bytes, 5, (ms & 255)::int);
  bytes := set_byte(bytes, 6, (get_byte(bytes, 6) & 15) | 112);
  bytes := set_byte(bytes, 8, (get_byte(bytes, 8) & 63) | 128);
  return encode(bytes, 'hex')::uuid;
end;
$$;
comment on function app.uuid_v7() is 'A UUID v7: 48-bit Unix milliseconds, version 7, RFC 9562 variant.';

create or replace function app.touch_updated_at()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  new.updated_at := now();
  return new;
end;
$$;
comment on function app.touch_updated_at() is 'Trigger: sets updated_at on every update.';

grant usage on schema app to authenticated, anon, service_role;
grant execute on function app.uuid_v7() to authenticated, anon, service_role;
