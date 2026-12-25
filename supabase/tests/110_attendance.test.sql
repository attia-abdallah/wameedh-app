-- pgTAP tests for check-in and attendance (P2.06, P2.07, P2.08).
begin;
create extension if not exists pgtap with schema extensions;
select plan(47);

-- 1 has nothing, 2 checks people in for one workshop, 3 only looks; 4 to 7 applied.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000110' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '110@example.com', '', now(), jsonb_build_object('full_name', 'Doorperson ' || n)
  from generate_series(1, 8) n;
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  ('00000000-0000-7000-8000-0000000110a1', 'Python 110', 'python-110', '{"see": {"mode": "accounts"}}', now(), 12),
  ('00000000-0000-7000-8000-0000000110a2', 'Other 110', 'other-110', '{"see": {"mode": "accounts"}}', now(), 12);
insert into public.workshop_sessions (id, workshop, position, day, starts, ends) values
  ('00000000-0000-7000-8000-0000000110b1', '00000000-0000-7000-8000-0000000110a1', 1, (now() at time zone 'Africa/Algiers')::date, '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000110b2', '00000000-0000-7000-8000-0000000110a1', 2, (now() at time zone 'Africa/Algiers')::date + 1, '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000110b3', '00000000-0000-7000-8000-0000000110a2', 1, (now() at time zone 'Africa/Algiers')::date, '14:00', '16:00');
insert into public.workshop_groups (id, workshop, position, name, seats) values
  ('00000000-0000-7000-8000-0000000110c1', '00000000-0000-7000-8000-0000000110a1', 1, 'A', 1),
  ('00000000-0000-7000-8000-0000000110c2', '00000000-0000-7000-8000-0000000110a1', 2, 'B', 20),
  ('00000000-0000-7000-8000-0000000110c3', '00000000-0000-7000-8000-0000000110a2', 1, 'Z', 20);
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000011002', 'attendance', '00000000-0000-7000-8000-0000000110a1', true, true),
  ('00000000-0000-7000-8000-000000011003', 'attendance', '00000000-0000-7000-8000-0000000110a1', true, false);
insert into public.workshop_applications (id, workshop, person, status, sent_at) values
  ('00000000-0000-7000-8000-0000000110d4', '00000000-0000-7000-8000-0000000110a1', '00000000-0000-7000-8000-000000011004', 'accepted', now() - interval '9 days'),
  ('00000000-0000-7000-8000-0000000110d5', '00000000-0000-7000-8000-0000000110a1', '00000000-0000-7000-8000-000000011005', 'accepted', now() - interval '8 days'),
  ('00000000-0000-7000-8000-0000000110d6', '00000000-0000-7000-8000-0000000110a1', '00000000-0000-7000-8000-000000011006', 'waiting', now() - interval '7 days'),
  ('00000000-0000-7000-8000-0000000110d7', '00000000-0000-7000-8000-0000000110a1', '00000000-0000-7000-8000-000000011007', 'waiting', now() - interval '6 days');
insert into public.workshop_places (application, grp, grp_locked) values
  ('00000000-0000-7000-8000-0000000110d5', '00000000-0000-7000-8000-0000000110c1', true);

create temp table code as select person, app.card_number(person) || '.' || secret as c from public.member_codes;
grant select on code to authenticated;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000110' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.c(n int) returns text language sql as $$ select c from code where person = pg_temp.p(n) $$;
create function pg_temp.s(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000110b' || n)::uuid $$;
create function pg_temp.one(session int, entry jsonb) returns jsonb language sql as $$ select public.check_in(pg_temp.s(session), jsonb_build_array(entry)) -> 0 $$;

select is((select count(*)::int from code where person in (select pg_temp.p(n) from generate_series(1, 8) n)), 8, 'every account has a code');
select matches(pg_temp.c(4), '^W-[0-9]{4,}\.[0-9a-f]{32}$', 'the number and a secret');

set local role anon;
select throws_ok($$select public.my_code()$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011001", "role": "authenticated"}';
select is(public.my_code(), pg_temp.c(1), 'my QR');
select throws_ok($$select 1 from public.member_codes$$, '42501', null, 'nobody reads another''s');
select throws_ok($$select 1 from public.workshop_attendance$$, '42501', null, 'the table is closed');
select throws_ok($$select public.workshop_door('00000000-0000-7000-8000-0000000110a1')$$, '42501', null, 'the door needs the power');
select throws_ok($$select public.check_in(pg_temp.s(1), '[{}]')$$, '42501', null, 'checking in too');
select is(public.door_workshops(), '[]'::jsonb, 'no workshop to check in to');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011003", "role": "authenticated"}';
select is(public.workshop_door('00000000-0000-7000-8000-0000000110a1') ->> 'may_edit', 'false', 'looking isn''t checking in');
select ok(not (public.workshop_door('00000000-0000-7000-8000-0000000110a1') -> 'people' -> 0 ? 'key'), 'who only looks gets no hashes');
select throws_ok($$select public.check_in(pg_temp.s(1), '[{}]')$$, '42501', null, 'and checks nobody in');
select throws_ok($$select public.mark_attendance(pg_temp.s(1), array[pg_temp.p(4)], 'absent')$$, '42501', null, 'nor marks');
select throws_ok($$select public.door_search('00000000-0000-7000-8000-0000000110a1', 'door')$$, '42501', null, 'nor searches every account');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011002", "role": "authenticated"}';
select is(jsonb_array_length(public.workshop_door('00000000-0000-7000-8000-0000000110a1') -> 'people'), 2, 'the accepted people');
select is(public.workshop_door('00000000-0000-7000-8000-0000000110a1') -> 'people' -> 0 ->> 'key',
  encode(sha256(convert_to(split_part(pg_temp.c(4), '.', 2), 'UTF8')), 'hex'), 'with what checks their QR offline');
select throws_ok($$select public.workshop_door('00000000-0000-7000-8000-0000000110a2')$$, '42501', null, 'only for that workshop');
select throws_ok($$select public.check_in(pg_temp.s(3), '[{}]')$$, '42501', null, 'nor its sessions');
select is(jsonb_array_length(public.door_workshops()), 1, 'the workshop to check in to');
select is(public.door_workshops() -> 0 ->> 'n', '1', 'and today''s session');

select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(4), 'grp', '00000000-0000-7000-8000-0000000110c2')) ->> 'state', 'in', 'a scan');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(4), 'grp', '00000000-0000-7000-8000-0000000110c1')) - 'at',
  jsonb_build_object('state', 'already', 'person', pg_temp.p(4), 'name', 'Doorperson 4', 'grp', '00000000-0000-7000-8000-0000000110c2'), 'a second one changes nothing, the group neither');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(5), 'grp', '00000000-0000-7000-8000-0000000110c2')) - 'name' - 'person',
  '{"state": "other_group", "grp": "00000000-0000-7000-8000-0000000110c1"}', 'someone of another group is asked about');
select is(jsonb_array_length(public.workshop_door('00000000-0000-7000-8000-0000000110a1') -> 'attendance'), 1, 'and isn''t in yet');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(5), 'grp', '00000000-0000-7000-8000-0000000110c2', 'here', true)) - 'name' - 'person' - 'at',
  '{"state": "in", "grp": "00000000-0000-7000-8000-0000000110c1"}', 'here for today, their group stays');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(5), 'grp', '00000000-0000-7000-8000-0000000110c2', 'move', true)) - 'name' - 'person' - 'at',
  '{"state": "already", "grp": "00000000-0000-7000-8000-0000000110c2"}', 'or moved to this one');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(4), 'grp', '00000000-0000-7000-8000-0000000110c3')) ->> 'grp',
  '00000000-0000-7000-8000-0000000110c2', 'another workshop''s group counts for nothing');
select is(pg_temp.one(1, jsonb_build_object('code', split_part(pg_temp.c(4), '.', 1))) ->> 'state', 'unknown', 'a number alone proves nothing');
select is(pg_temp.one(1, jsonb_build_object('code', split_part(pg_temp.c(4), '.', 1) || '.' || split_part(pg_temp.c(5), '.', 2))) ->> 'state', 'unknown', 'nor another''s secret');
select is(pg_temp.one(1, '{"code": "https://example.com"}') ->> 'state', 'unknown', 'nor any other QR');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(7))) - 'name' - 'person', '{"state": "not_accepted", "waiting": 2}', 'not accepted, second on the waiting list');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(8))) - 'name' - 'person', '{"state": "not_accepted"}', 'never applied');
select is(pg_temp.one(1, jsonb_build_object('person', pg_temp.p(7), 'anyway', true)) ->> 'state', 'in', 'let in anyway');
select is(pg_temp.one(1, jsonb_build_object('code', pg_temp.c(7))) ->> 'state', 'already', 'and in from then on');
select is(jsonb_array_length(public.workshop_door('00000000-0000-7000-8000-0000000110a1') -> 'people'), 3, 'the list has them');
select is(jsonb_path_query_array(public.check_in(pg_temp.s(2), jsonb_build_array(
    jsonb_build_object('code', pg_temp.c(4), 'at', now() - interval '2 hours'),
    jsonb_build_object('person', pg_temp.p(5), 'at', now() + interval '3 days', 'reason', ' Phone battery dead '))), '$[*].state'), '["in", "in"]', 'a waiting line in one go');
reset role;
select is((select at from public.workshop_attendance where session = pg_temp.s(2) and person = pg_temp.p(4)), now() - interval '2 hours', 'with the time they came');
select is((select at from public.workshop_attendance where session = pg_temp.s(2) and person = pg_temp.p(5)), now(), 'unless that phone''s clock is wrong');
select is((select reason || ', ' || how from public.workshop_attendance where session = pg_temp.s(2) and person = pg_temp.p(5)), 'Phone battery dead, hand', 'a reason');
select ok((select count(*) >= 5 from app.audit_log where subject = 'workshop_attendance' and actor = pg_temp.p(2)), 'the log has them');

set local role authenticated;
select lives_ok($$select public.mark_attendance(pg_temp.s(1), array[pg_temp.p(5)], 'justified', 'An exam')$$, 'a justified absence');
select throws_ok($$select public.mark_attendance(pg_temp.s(1), array[pg_temp.p(8)], 'absent')$$, 'P0002', null, 'only people of the workshop');
select lives_ok($$select public.mark_attendance(pg_temp.s(1), array[pg_temp.p(5)])$$, 'taken back');
select is(jsonb_array_length(jsonb_path_query_array(public.workshop_door('00000000-0000-7000-8000-0000000110a1'), '$.attendance[*] ? (@.session == "00000000-0000-7000-8000-0000000110b1")')), 2, 'nothing is written any more');
select is(public.door_search('00000000-0000-7000-8000-0000000110a1', split_part(pg_temp.c(8), '.', 1)) -> 0 ->> 'name', 'Doorperson 8', 'a card number finds its person');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000110a1') -> 'attendance', '{"n": 2, "present": 2}', 'the workshop says who came last time');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000110a1') -> 'applications', null, 'and nothing about the applications');

select * from finish();
rollback;
