-- pgTAP tests for sending missing parts as tickets (P1.12, P1.22, 21 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(16);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005501', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one55@example.com', '', now(), '{"full_name": "Creator 55"}'),
  ('00000000-0000-7000-8000-000000005502', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two55@example.com', '', now(), '{"full_name": "Media 55"}'),
  ('00000000-0000-7000-8000-000000005503', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'three55@example.com', '', now(), '{"full_name": "Nobody 55"}'),
  ('00000000-0000-7000-8000-000000005504', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'four55@example.com', '', now(), '{"full_name": "Media too 55"}');
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000005502', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000005504', 'pictures', true, true);
insert into public.workshops (id, name, created_by) values
  ('00000000-0000-7000-8000-0000000055a1', 'Tickets 55', '00000000-0000-7000-8000-000000005501');
insert into public.workshop_sessions (workshop, position, day) values
  ('00000000-0000-7000-8000-0000000055a1', 1, '2026-12-28');

set local role anon;
select throws_ok($$select public.workshop_tickets('00000000-0000-7000-8000-0000000055a1')$$, '42501', null, 'signed in only');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005503", "role": "authenticated"}';
select throws_ok($$select public.send_workshop_tickets('00000000-0000-7000-8000-0000000055a1', '[]')$$, '42501', null, 'editors only');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005501", "role": "authenticated"}';
select ok(jsonb_path_exists(public.workshop_tickets('00000000-0000-7000-8000-0000000055a1'),
  '$[*] ? (@.part == "artwork").people[*] ? (@.name == "Media 55")'), 'who can fill the artwork');
select ok(not jsonb_path_exists(public.workshop_tickets('00000000-0000-7000-8000-0000000055a1'),
  '$[*].people[*] ? (@.name == "Nobody 55")'), 'not someone without the power');
select ok(not jsonb_path_exists(public.workshop_tickets('00000000-0000-7000-8000-0000000055a1'),
  '$[*] ? (@.part == "sessions")'), 'a filled part has no ticket');
select throws_ok($$select public.send_workshop_tickets('00000000-0000-7000-8000-0000000055a1',
  '[{"part": "artwork", "people": ["00000000-0000-7000-8000-000000005599"]}]')$$, '22023', null, 'only to someone with an account');
select throws_ok($$select public.send_workshop_tickets('00000000-0000-7000-8000-0000000055a1',
  '[{"part": "sessions", "people": ["00000000-0000-7000-8000-000000005502"]}]')$$, '22023', null, 'only a missing part');
select throws_ok($$select public.send_workshop_tickets('00000000-0000-7000-8000-0000000055a1',
  '[{"part": "artwork", "people": []}]')$$, '22023', null, 'to somebody');
select ok(jsonb_path_exists(public.send_workshop_tickets('00000000-0000-7000-8000-0000000055a1',
  '[{"part": "artwork", "people": ["00000000-0000-7000-8000-000000005502"]}]'),
  '$[*] ? (@.part == "artwork").sent[*] ? (@.name == "Media 55")'), 'sent');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005502", "role": "authenticated"}';
select is(public.workshop_management() -> 'tickets' -> 0 ->> 'part', 'artwork', 'it shows in Workshop management');
select is(public.workshop_management() -> 'tickets' -> 0 ->> 'by', 'Creator 55', 'and who asked');
select is(public.workshop_management() -> 'tickets' -> 0 ->> 'starts', '2026-12-28', 'and when the workshop starts');
select is((select count(*)::int from public.inbox_notes where kind = 'workshop_ticket'), 1, 'with a note');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005501", "role": "authenticated"}';
select lives_ok($$select public.send_workshop_tickets('00000000-0000-7000-8000-0000000055a1',
  '[{"part": "artwork", "people": ["00000000-0000-7000-8000-000000005504"]}]')$$, 'change who');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005502", "role": "authenticated"}';
select is(jsonb_array_length(public.workshop_management() -> 'tickets'), 0, 'the first one no longer has it');

reset role;
insert into public.workshop_tickets (workshop, part, person) values
  ('00000000-0000-7000-8000-0000000055a1', 'sessions', '00000000-0000-7000-8000-000000005502');
set local role authenticated;
select is(jsonb_array_length(public.workshop_management() -> 'tickets'), 0, 'a ticket for a filled part is closed');

select * from finish();
rollback;
