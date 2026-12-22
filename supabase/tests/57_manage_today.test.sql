-- pgTAP tests for Manage's coming week and what waits (P1.10, 22 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005701', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one57@example.com', '', now(), '{"full_name": "Organiser 57"}'),
  ('00000000-0000-7000-8000-000000005702', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two57@example.com', '', now(), '{"full_name": "Member 57"}');
insert into public.workshops (id, name, created_by, published_at) values
  ('00000000-0000-7000-8000-0000000057a1', 'Soon 57', '00000000-0000-7000-8000-000000005701', now()),
  ('00000000-0000-7000-8000-0000000057a2', 'Later 57', '00000000-0000-7000-8000-000000005701', now());
insert into public.workshop_sessions (workshop, position, day) values
  ('00000000-0000-7000-8000-0000000057a1', 1, (now() at time zone 'Africa/Algiers')::date + 1),
  ('00000000-0000-7000-8000-0000000057a2', 1, (now() at time zone 'Africa/Algiers')::date + 30);
insert into public.workshop_applications (workshop, person, status) values
  ('00000000-0000-7000-8000-0000000057a1', '00000000-0000-7000-8000-000000005702', 'accepted');

set local role anon;
select throws_ok($$select public.manage_today()$$, '42501', null, 'signed in only');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005701", "role": "authenticated"}';
select ok(jsonb_path_exists(public.manage_today(), '$.coming[*] ? (@.name == "Soon 57")'), 'the coming week');
select ok(not jsonb_path_exists(public.manage_today(), '$.coming[*] ? (@.name == "Later 57")'), 'not later');
select is((select (x ->> 'accepted')::int from jsonb_array_elements(public.manage_today() -> 'coming') x
            where x ->> 'name' = 'Soon 57'), 1, 'with how many were accepted');
select ok(public.manage_today() ? 'drafts', 'and what waits, as Workshop management has it');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005702", "role": "authenticated"}';
select ok(not jsonb_path_exists(public.manage_today(), '$.coming[*] ? (@.name == "Soon 57")'), 'only for who works on it');

select * from finish();
rollback;
