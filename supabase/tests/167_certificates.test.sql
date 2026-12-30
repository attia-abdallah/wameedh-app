-- pgTAP tests for the certificates (P4.02 to P4.07, P4.09).
begin;
create extension if not exists pgtap with schema extensions;
select plan(59);

-- 1 confirms, 2 only looks, 3 is the app admin, 4 and 5 were accepted, 6 was let in at the door,
-- 7 teaches, 8 was declined, 9 mentors a team.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000167' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '167@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 9) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000167' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000167a1'::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
-- The certificate of someone, as the page gives it.
create function pg_temp.c(n int) returns jsonb language sql as $$
  select jsonb_path_query_first(public.workshop_certificates(pg_temp.w()), '$.certificates[*] ? (@.person == $p)', jsonb_build_object('p', pg_temp.p(n))) $$;
insert into public.workshops (id, name, slug, published_at) values
  (pg_temp.w(), 'Arduino 167', 'arduino-167', now()), ('00000000-0000-7000-8000-0000000167a2', 'Later 167', 'later-167', now());
insert into public.workshop_sessions (id, workshop, position, day, starts, ends) values
  ('00000000-0000-7000-8000-0000000167b1', pg_temp.w(), 1, '2026-02-01', '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000167b2', pg_temp.w(), 2, '2026-02-03', '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000167b3', '00000000-0000-7000-8000-0000000167a2', 1, '2090-02-03', '14:00', '16:00');
insert into public.workshop_applications (workshop, person, status) values
  (pg_temp.w(), pg_temp.p(4), 'accepted'), (pg_temp.w(), pg_temp.p(5), 'accepted'), (pg_temp.w(), pg_temp.p(8), 'declined'),
  ('00000000-0000-7000-8000-0000000167a2', pg_temp.p(4), 'accepted');
insert into public.workshop_attendance (session, person, status, at, let_in, reason) values
  ('00000000-0000-7000-8000-0000000167b1', pg_temp.p(4), 'present', '2026-02-01 13:58+01', false, null),
  ('00000000-0000-7000-8000-0000000167b2', pg_temp.p(4), 'justified', null, false, 'Exam'),
  ('00000000-0000-7000-8000-0000000167b2', pg_temp.p(6), 'present', '2026-02-03 13:58+01', true, null);
insert into public.workshop_team (workshop, person, role) values (pg_temp.w(), pg_temp.p(7), 'instructor');
insert into public.workshop_teams (workshop, position, people, mentor) values (pg_temp.w(), 0, 4, pg_temp.p(9));
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'certificates', pg_temp.w(), true, true), (pg_temp.p(2), 'certificates', pg_temp.w(), true, false),
  (pg_temp.p(1), 'certificates', '00000000-0000-7000-8000-0000000167a2', true, true);
-- Whoever holds them all (R46: four powers since 20270129090000).
insert into public.person_powers (person, power, event, can_view, can_edit)
select pp.person, k.key, pp.event, true, true from public.person_powers pp, (values ('certificates_create'), ('certificates_confirm')) k (key)
 where pp.power = 'certificates' and pp.can_edit;
insert into public.title_holders (person, title) select pg_temp.p(3), t.id from public.titles t where t.builtin = 'app_admin';
insert into public.profile_answers (person, question, value) select pg_temp.p(4), q.id, '"202331204410"' from public.profile_questions q where q.key = 'student_id';

set local role authenticated;
select pg_temp.me(5);
select throws_ok($$select public.workshop_certificates(pg_temp.w())$$, '42501', null, 'not for everyone');
select is(public.my_certificates(), '[]'::jsonb, 'nothing is theirs yet');
select pg_temp.me(1);
select throws_ok($$select public.workshop_certificates(gen_random_uuid())$$, 'P0002', null, 'no such workshop');
select is(public.workshop_certificates('00000000-0000-7000-8000-0000000167a2') -> 'certificates', '[]'::jsonb, 'none before the last session');
select is(public.workshop_certificates('00000000-0000-7000-8000-0000000167a2') ->> 'ends', '2090-02-03', 'which is said');
select is((select jsonb_agg(jsonb_build_array(x -> 'now' ->> 'name', x ->> 'side', x ->> 'role', x ->> 'state')) from jsonb_array_elements(public.workshop_certificates(pg_temp.w()) -> 'certificates') x),
  '[["Guest 4", "attendee", "attendee", "to_confirm"], ["Guest 5", "attendee", "attendee", "to_confirm"], ["Guest 6", "attendee", "attendee", "to_confirm"], ["Guest 7", "organiser", "instructor", "to_confirm"], ["Guest 9", "organiser", "mentor", "to_confirm"]]'::jsonb,
  'the accepted, who was let in, and who ran it');
select is(jsonb_array_length(public.workshop_certificates(pg_temp.w()) -> 'certificates'), 5, 'made once');
select is(pg_temp.c(4) -> 'attendance', '{"00000000-0000-7000-8000-0000000167b1": {"status": "present", "time": "13:58"}, "00000000-0000-7000-8000-0000000167b2": {"status": "justified", "reason": "Exam"}}'::jsonb, 'what they did');
select is(pg_temp.c(4) ->> 'student_id', '202331204410', 'their student ID');
select ok(pg_temp.c(4) ->> 'code' ~ '^W-2026-[0-9]{4}$', 'its number');
select is(pg_temp.c(4) #>> '{now,line}', null, 'an attendee''s line is the design''s');
select is(pg_temp.c(7) #>> '{now,line}', 'taught Arduino 167, February 2026', 'an instructor''s says so');
select is(pg_temp.c(9) #>> '{now,line}', 'mentored a team in Arduino 167, February 2026', 'and a mentor''s');
select is(public.workshop_certificates(pg_temp.w()) ->> 'may_withdraw', 'false', 'withdrawing is not theirs');

select pg_temp.me(2);
select is(public.workshop_certificates(pg_temp.w()) ->> 'may_edit', 'false', 'who only looks');
select throws_ok($$select public.decide_certificates(array[(pg_temp.c(4) ->> 'id')::uuid], 'confirmed')$$, '42501', null, 'confirms nothing');
select throws_ok($$select public.save_certificate((pg_temp.c(4) ->> 'id')::uuid, 'X')$$, '42501', null, 'fixes nothing');
select throws_ok($$select public.add_certificate(pg_temp.w(), 'speaker', null, 'A talk', pg_temp.p(8))$$, '42501', null, 'adds nobody');

select pg_temp.me(1);
select is(public.decide_certificates(array[(pg_temp.c(5) ->> 'id')::uuid], 'held'), 1, 'one held');
select is(pg_temp.c(5) ->> 'state', 'held', 'stays hidden');
select throws_ok($$select public.decide_certificates(array[(pg_temp.c(4) ->> 'id')::uuid, gen_random_uuid()], 'confirmed')$$, 'P0002', null, 'all or none');
select throws_ok($$select public.decide_certificates(array[(pg_temp.c(4) ->> 'id')::uuid], 'withdrawn')$$, '22023', null, 'withdrawing goes elsewhere');
select is(public.decide_certificates(array[(pg_temp.c(4) ->> 'id')::uuid, (pg_temp.c(7) ->> 'id')::uuid], 'confirmed'), 2, 'two confirmed');
select is(public.decide_certificates(array[(pg_temp.c(4) ->> 'id')::uuid], 'confirmed'), 0, 'not twice');
select throws_ok($$select public.decide_certificates(array[(pg_temp.c(4) ->> 'id')::uuid], 'held')$$, '23505', null, 'one given isn''t held');
select ok(not pg_temp.c(4) ? 'changed', 'they have this version');

select pg_temp.me(4);
select is(jsonb_array_length(public.my_certificates()), 1, 'theirs now');
select is(public.my_certificates() #>> '{0,now,name}', 'Guest 4', 'with their name');
select is(public.my_certificates() #>> '{0,new}', 'true', 'to be revealed');
select set_config('t.mine', public.my_certificates() #>> '{0,id}', true);
select pg_temp.me(5);
select lives_ok($$select public.open_certificate(current_setting('t.mine')::uuid)$$, 'someone else opening it changes nothing');
select pg_temp.me(4);
select is(public.my_certificates() #>> '{0,new}', 'true', 'still to be revealed');
select public.open_certificate((public.my_certificates() #>> '{0,id}')::uuid);
select public.open_certificate((public.my_certificates() #>> '{0,id}')::uuid);
select is(public.my_certificates() #>> '{0,new}', null, 'revealed once, however often it is opened');
select is((select count(*)::int from public.inbox_notes where kind = 'certificate'), 1, 'told once');
select pg_temp.me(5);
select is(public.my_certificates(), '[]'::jsonb, 'the held one is nowhere');

-- A name fixed after it was given.
select pg_temp.me(1);
select lives_ok($$select public.save_certificate((pg_temp.c(4) ->> 'id')::uuid, ' Guest Four ', null, null, '{"zones": []}')$$, 'the name is fixed');
select is(pg_temp.c(4) ->> 'changed', 'true', 'they still have the old one');
select throws_ok($$select public.save_certificate((pg_temp.c(4) ->> 'id')::uuid, ' ')$$, '22023', null, 'a name is needed');
select throws_ok($$select public.save_certificate((pg_temp.c(4) ->> 'id')::uuid, 'X', null, gen_random_uuid(), '{"zones": []}')$$, '22023', null, 'no such design');
select pg_temp.me(4);
select is(public.my_certificates() #>> '{0,now,name}', 'Guest 4', 'indeed');
select pg_temp.me(1);
select lives_ok($$select public.send_certificate_again((pg_temp.c(4) ->> 'id')::uuid)$$, 'sent again');
select lives_ok($$select public.send_certificate_again((pg_temp.c(4) ->> 'id')::uuid)$$, 'and pressed twice');
select ok(not pg_temp.c(4) ? 'changed', 'they have the new one');
select throws_ok($$select public.withdraw_certificate((pg_temp.c(4) ->> 'id')::uuid, 'Copied')$$, '42501', null, 'withdrawing is the app admin''s');
select pg_temp.me(4);
select is(public.my_certificates() #>> '{0,now,name}', 'Guest Four', 'the new name');
select is((select count(*)::int from public.inbox_notes where kind = 'certificate_again'), 1, 'told once');
select is(public.my_certificates() #>> '{0,updated}', to_char(now() at time zone 'Africa/Algiers', 'YYYY-MM-DD'), 'the day it came again');
select pg_temp.me(1);
select ok(pg_temp.c(4) ->> 'made' ~ '^\d{4}-\d\d-\d\dT\d\d:\d\d$', 'when it was made');
select is(pg_temp.c(4) ->> 'profile_name', 'Guest 4', 'and the name of the profile');

-- Added by hand.
select pg_temp.me(1);
select lives_ok($$select public.add_certificate(pg_temp.w(), 'speaker', 'gave a talk at Arduino 167', 'The talk of session 2', null, 'Karima Laib', '202331207718', 'k@example.com')$$, 'someone without an account');
select throws_ok($$select public.add_certificate(pg_temp.w(), 'speaker', null, 'x', null, 'Karima', '12')$$, '22023', null, 'not a student ID');
select is(jsonb_array_length(jsonb_path_query_array(public.workshop_certificates(pg_temp.w()), '$.certificates[*] ? (@.reason == "The talk of session 2" && @.side == "organiser")')), 1, 'with the organisers');

-- The check page, signed out.
reset role;
create temporary table codes on commit drop as select c.person, c.code, c.id from public.certificates c where c.workshop = pg_temp.w();
grant select on codes to anon, service_role;
set local role anon;
select is((select public.check_certificate(lower(code)) from codes where person = pg_temp.p(4)) - 'id' - 'code',
  '{"name": "Guest Four", "student_id": "202331204410", "about": "Arduino 167", "month": "2026-02", "role": "attendee", "plain": false}'::jsonb, 'anyone checks one');
select is((select public.check_certificate(code) from codes where person = pg_temp.p(5)), null, 'a held one is unknown');
select is(public.check_certificate('W-2026-9999'), null, 'as is a wrong code');
select throws_ok($$select public.workshop_certificates(pg_temp.w())$$, '42501', null, 'and nothing more');

set local role authenticated;
select pg_temp.me(3);
select lives_ok($$select public.withdraw_certificate((pg_temp.c(4) ->> 'id')::uuid, 'Copied', true)$$, 'the app admin withdraws one');
set local role anon;
select is((select public.check_certificate(code) from codes where person = pg_temp.p(4)) - 'code', '{"withdrawn": true}'::jsonb, 'which the check page says');
reset role;
set local role service_role;
select is(public.certificate_to_draw(pg_temp.p(4), (select id from codes where person = pg_temp.p(4))), null, 'no longer drawn for them');
select is(public.certificate_to_draw(pg_temp.p(7), (select id from codes where person = pg_temp.p(7))) #>> '{shown,name}', 'Guest 7', 'theirs is drawn for them');
select * from finish();
rollback;
