-- pgTAP tests for who's coming, freed seats and the waiting list (P2.12).
begin;
create extension if not exists pgtap with schema extensions;
select plan(30);

-- 1 decides, 2 looks, 3 to 5 accepted, 6 accepted and not told, 7 to 9 waiting (9 not told yet).
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000116' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '116@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 9) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000116' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000116a1'::uuid $$;
create function pg_temp.s(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000116b' || n)::uuid $$;
create function pg_temp.a(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000116d' || n)::uuid $$;
create function pg_temp.m() returns jsonb language sql as $$ select '{"subject": "You are in", "body": "Hello {first_name}, see you."}'::jsonb $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  (pg_temp.w(), 'Python 116', 'python-116', '{"see": {"mode": "accounts"}}', now(), 4);
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  (pg_temp.s(1), pg_temp.w(), 1, (now() at time zone 'Africa/Algiers')::date + 3, '14:00'),
  (pg_temp.s(2), pg_temp.w(), 2, (now() at time zone 'Africa/Algiers')::date + 9, '14:00');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'workshops', pg_temp.w(), true, true), (pg_temp.p(2), 'workshops', pg_temp.w(), true, false);
insert into public.workshop_applications (id, workshop, person, status, sent_at, decided_at, answered_at)
select pg_temp.a(n), pg_temp.w(), pg_temp.p(n), case when n <= 6 then 'accepted' else 'waiting' end, now() - interval '1 day' + n * interval '1 minute',
       case when n in (6, 9) then now() end, case when n <= 5 then now() end
  from generate_series(3, 9) n;
insert into public.session_answers (session, person, coming, note) values
  (pg_temp.s(1), pg_temp.p(3), true, null), (pg_temp.s(1), pg_temp.p(4), false, 'Exam'), (pg_temp.s(2), pg_temp.p(5), false, null);

set local role anon;
select throws_ok($$select public.workshop_answers(pg_temp.w())$$, '42501', null, 'signed in only');
set local role authenticated;
select pg_temp.me(3);
select throws_ok($$select public.workshop_answers(pg_temp.w())$$, '42501', null, 'not the applicants');
select pg_temp.me(2);
select is((select x - 'cant' - 'waiting' - 'session' - 'today' from public.workshop_answers(pg_temp.w()) x),
  jsonb_build_object('id', pg_temp.w(), 'name', 'Python 116', 'seats', 4, 'may_edit', false, 'sessions', 2, 'accepted', 4, 'coming', 1, 'silent', 1), 'the numbers of the next session');
select is(public.workshop_answers(pg_temp.w()) -> 'cant', jsonb_build_array(jsonb_build_object('application', pg_temp.a(4), 'name', 'Guest 4', 'note', 'Exam')), 'who can''t');
select is((select jsonb_agg(x -> 'place') from jsonb_array_elements(public.workshop_answers(pg_temp.w()) -> 'waiting') x), '[1, 2]'::jsonb, 'the waiting list, who knows it');
select is((public.workshop_answers(pg_temp.w()) -> 'session') - 'day' - 'id' - 'reminds_at', '{"n": 1, "starts": "14:00", "reminded": false}'::jsonb, 'no reminder went yet');
select throws_ok($$select public.free_seat(pg_temp.w(), pg_temp.a(4))$$, '42501', null, 'looking isn''t deciding');
select throws_ok($$select public.let_in(pg_temp.w(), pg_temp.a(7), pg_temp.m())$$, '42501', null, 'nor letting in');
select pg_temp.me(1);
select throws_ok($$select public.free_seat(pg_temp.w(), pg_temp.a(7))$$, 'P0002', null, 'no seat there');
select throws_ok($$select public.free_seat(pg_temp.w(), pg_temp.a(6))$$, 'P0002', null, 'not told yet: not from here');
select is(public.free_seat(pg_temp.w(), pg_temp.a(4)), '{"waiting": true}'::jsonb, 'freed, and people wait');
select throws_ok($$select public.free_seat(pg_temp.w(), pg_temp.a(4))$$, 'P0002', null, 'once');
select is(public.workshop_answers(pg_temp.w()) -> 'cant', '[]'::jsonb, 'out of the list');
select is(public.workshop_answers(pg_temp.w()) -> 'accepted', '3'::jsonb, 'the seat is free');
select is((select count(*)::int from jsonb_array_elements(public.workshop_answers(pg_temp.w()) -> 'waiting')), 2, 'nobody moved up by themselves');
select pg_temp.me(4);
select is(public.my_application(pg_temp.w()) -> 'freed', 'true'::jsonb, 'they read why');
select pg_temp.me(8);
select throws_ok($$select public.let_in(pg_temp.w(), pg_temp.a(8), pg_temp.m())$$, '42501', null, 'nobody lets themselves in');
select pg_temp.me(1);
select throws_ok($$select public.let_in(pg_temp.w(), pg_temp.a(9), pg_temp.m())$$, 'P0002', null, 'not who doesn''t know they wait');
select throws_ok($$select public.let_in(pg_temp.w(), pg_temp.a(8), '{"subject": "", "body": ""}')$$, '22023', null, 'not without a message');
select is(public.workshop_answers(pg_temp.w()) -> 'accepted', '3'::jsonb, 'then nobody is let in');
reset role;
insert into public.own_results (application, subject, body) values (pg_temp.a(8), 'You wait', 'Words about waiting');
update public.workshops set hold_results = true where id = pg_temp.w();
set local role authenticated;
select pg_temp.me(1);
select is(public.let_in(pg_temp.w(), pg_temp.a(8), pg_temp.m(), 'fr'), '{"accepted": 4, "seats": 4, "emails": {"waiting": 1, "later": 0, "sent": 0, "failed": 0}}'::jsonb, 'the second in line gets in, chosen');
select throws_ok($$select public.let_in(pg_temp.w(), pg_temp.a(8), pg_temp.m())$$, 'P0002', null, 'once');
select is((select jsonb_agg(x -> 'name') from jsonb_array_elements(public.workshop_answers(pg_temp.w()) -> 'waiting') x), '["Guest 7"]'::jsonb, 'the first still waits');
select pg_temp.me(8);
select is(public.my_application(pg_temp.w()) ->> 'status', 'accepted', 'they read it at once, results held or not');
reset role;
select is((select array[e.kind, e.subject, e.body, e.lang] from app.emails e where e.person = pg_temp.p(8)), array['result', 'You are in', 'Hello Guest, see you.', 'fr'], 'by email, not the old words');
select is((select array_agg(i.kind || ' ' || coalesce(i.data ->> 'what', i.data ->> 'outcome') order by i.kind) from public.inbox_notes i where i.data ->> 'workshop' = pg_temp.w()::text), array['result accepted', 'seat freed'], 'each one told in their Inbox');
select is((select count(*)::int from app.emails e where e.person = pg_temp.p(6)), 0, 'the ones held stay held');
set local role authenticated;
select pg_temp.me(1);
select is((select jsonb_agg(x ->> 'kind' order by x ->> 'kind') from jsonb_array_elements(public.workshop_activity(pg_temp.w()) -> 'entries') x
              where x ->> 'kind' ~ '^(let|seat|results)_'),
  '["let_in", "seat_freed"]'::jsonb, 'one line each in the activity');
select is(public.let_in(pg_temp.w(), pg_temp.a(7), pg_temp.m()) - 'emails', '{"accepted": 5, "seats": 4}'::jsonb, 'more than the seats: said, not refused');
select is(public.free_seat(pg_temp.w(), pg_temp.a(3)), '{"waiting": false}'::jsonb, 'nobody waits');
select * from finish();
rollback;
