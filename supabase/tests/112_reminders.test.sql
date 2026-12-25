-- pgTAP tests for reminders and their answers (P2.10, P2.11).
begin;
create extension if not exists pgtap with schema extensions;
select plan(30);

-- 1 has nothing, 2 reminds, 3 looks; 4 and 5 accepted (5 in a group with its own time),
-- 6 accepted and not told, 7 waiting, 8 excused.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000112' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '112@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 8) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000112' || lpad(n::text, 2, '0'))::uuid $$;
create temp table soon as select (now() at time zone 'Africa/Algiers') + interval '23 hours 50 minutes' as t;
insert into public.workshops (id, name, slug, audience, published_at, default_room) values
  ('00000000-0000-7000-8000-0000000112a1', 'Python 112', 'python-112', '{"see": {"mode": "accounts"}}', now(), 'A103');
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  ('00000000-0000-7000-8000-0000000112b1', '00000000-0000-7000-8000-0000000112a1', 1, (now() at time zone 'Africa/Algiers')::date - 7, '14:00'),
  ('00000000-0000-7000-8000-0000000112b2', '00000000-0000-7000-8000-0000000112a1', 2, (select t::date from soon), (select date_trunc('minute', t)::time from soon));
insert into public.workshop_groups (id, workshop, position, name, room) values
  ('00000000-0000-7000-8000-0000000112c1', '00000000-0000-7000-8000-0000000112a1', 1, 'B', 'Lab B12');
insert into public.workshop_group_times (grp, session, day, starts) values
  ('00000000-0000-7000-8000-0000000112c1', '00000000-0000-7000-8000-0000000112b2', (select t::date + 3 from soon), '10:00');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(2), 'messages', '00000000-0000-7000-8000-0000000112a1', true, true),
  (pg_temp.p(3), 'messages', '00000000-0000-7000-8000-0000000112a1', true, false);
insert into public.workshop_applications (id, workshop, person, status, answered_at)
select ('00000000-0000-7000-8000-0000000112d' || n)::uuid, '00000000-0000-7000-8000-0000000112a1', pg_temp.p(n),
       case n when 7 then 'waiting' else 'accepted' end, case when n <> 6 then now() end
  from generate_series(4, 8) n;
insert into public.workshop_places (application, grp) values
  ('00000000-0000-7000-8000-0000000112d5', '00000000-0000-7000-8000-0000000112c1');
insert into public.workshop_attendance (session, person, status, reason) values
  ('00000000-0000-7000-8000-0000000112b2', pg_temp.p(8), 'justified', 'Exam');

select is(app.run_reminders(), 1, 'a day before: only who is accepted, told, and starts then');
select is((select array_agg(person) from public.inbox_notes where kind = 'reminder'), array[pg_temp.p(4)], 'that person');
select is((select data - 'day' - 'starts' - 'workshop' - 'session' from public.inbox_notes where kind = 'reminder'),
  '{"title": "Python 112", "n": 2, "room": "A103", "when": "day"}'::jsonb, 'what it says');
select is(app.run_reminders(), 0, 'once');
update public.workshop_sessions set day = ((now() at time zone 'Africa/Algiers') + interval '50 minutes')::date,
  starts = date_trunc('minute', (now() at time zone 'Africa/Algiers') + interval '50 minutes')::time where id = '00000000-0000-7000-8000-0000000112b2';
update public.workshops set remind_hour = false where id = '00000000-0000-7000-8000-0000000112a1';
select is(app.run_reminders(), 0, 'an hour before, turned off');
update public.workshops set remind_hour = true where id = '00000000-0000-7000-8000-0000000112a1';
select is(app.run_reminders(), 1, 'an hour before');
delete from public.session_reminders;
update public.workshop_sessions set starts = date_trunc('minute', (now() at time zone 'Africa/Algiers') + interval '20 minutes')::time,
  day = ((now() at time zone 'Africa/Algiers') + interval '20 minutes')::date where id = '00000000-0000-7000-8000-0000000112b2';
select is(app.run_reminders(), 0, 'never late');
select ok(exists(select 1 from cron.job where jobname = 'reminders'), 'the database looks by itself');

set local role anon;
select throws_ok($$select public.my_reminder('00000000-0000-7000-8000-0000000112b2')$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011201", "role": "authenticated"}';
select throws_ok($$select public.workshop_reminders('00000000-0000-7000-8000-0000000112a1')$$, '42501', null, 'needs the power');
select throws_ok($$select public.remind_now('00000000-0000-7000-8000-0000000112a1')$$, '42501', null, 'sending too');
select throws_ok($$select 1 from public.session_answers$$, '42501', null, 'the answers are closed');
select throws_ok($$select 1 from public.session_reminders$$, '42501', null, 'and the reminders');
select throws_ok($$select public.my_reminder('00000000-0000-7000-8000-0000000112b2')$$, 'P0002', null, 'no place, no reminder');
select throws_ok($$select public.answer_reminder('00000000-0000-7000-8000-0000000112b2', true)$$, 'P0002', null, 'and no answer');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011203", "role": "authenticated"}';
select is(public.workshop_reminders('00000000-0000-7000-8000-0000000112a1') ->> 'may_edit', 'false', 'looking');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000112a1') -> 'reminders', '{"day": true, "hour": true}', 'Manage says what reminds them');
select throws_ok($$select public.set_reminders('00000000-0000-7000-8000-0000000112a1', false, false)$$, '42501', null, 'isn''t changing');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011202", "role": "authenticated"}';
select is(public.workshop_reminders('00000000-0000-7000-8000-0000000112a1') #>> '{next,n}', '2', 'the next session');
select ok(not (public.workshop_reminders('00000000-0000-7000-8000-0000000112a1') -> 'next' ? 'day_at'), 'a day before is past');
select is(public.workshop_reminders('00000000-0000-7000-8000-0000000112a1') ->> 'reaches', '2', 'who a reminder reaches');
select lives_ok($$select public.set_reminders('00000000-0000-7000-8000-0000000112a1', false, true)$$, 'turning one off');
select is(public.workshop_reminders('00000000-0000-7000-8000-0000000112a1') ->> 'day', 'false', 'kept');
select is(public.remind_now('00000000-0000-7000-8000-0000000112a1'), '{"sent": 2}'::jsonb, 'now');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011205", "role": "authenticated"}';
select is(public.my_reminder('00000000-0000-7000-8000-0000000112b2') ->> 'room', 'Lab B12', 'their group''s room');
select is(public.my_reminder('00000000-0000-7000-8000-0000000112b2') ->> 'starts', '10:00', 'and time');
select lives_ok($$select public.answer_reminder('00000000-0000-7000-8000-0000000112b2', false, ' Exam ')$$, 'can''t come');
select is(public.my_reminder('00000000-0000-7000-8000-0000000112b2') ->> 'note', 'Exam', 'with a note');
select lives_ok($$select public.answer_reminder('00000000-0000-7000-8000-0000000112b2', true)$$, 'changing it');
reset role;
update public.workshop_group_times set day = (now() at time zone 'Africa/Algiers')::date - 1;
set local role authenticated;
select throws_ok($$select public.answer_reminder('00000000-0000-7000-8000-0000000112b2', true)$$, '22023', null, 'too late');
reset role;
select * from finish();
rollback;
