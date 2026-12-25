-- pgTAP tests: people's own times, their weeks, and who is busy at a time (P7.10).
begin;
create extension if not exists pgtap with schema extensions;

select plan(46);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000097' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'student97'), ('02', 'reader97'), ('03', 'editor97'), ('04', 'nogroup97'), ('05', 'other97')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009702', 'schedules', true, false),
  ('00000000-0000-7000-8000-000000009703', 'schedules', true, true);
update public.profile_questions set options = '[{"value": "1", "for": "L1"}, {"value": "2", "for": "L1"}]' where key = 'group';
insert into public.profile_answers (person, question, value)
select '00000000-0000-7000-8000-000000009701', q.id, to_jsonb(v)
  from (values ('level', 'L1'), ('group', '1')) as a (k, v) join public.profile_questions q on q.key = a.k;
-- Sunday: Signals every week, Lab in odd ones. Weeks are odd from 5 Dec 2026.
update public.week_count set odd_from = '2026-12-05' where true;
insert into public.timetables (id, level, grp) values ('00000000-0000-7000-8000-000000009710', 'L1', '1');
insert into public.timetable_sessions (timetable, day, starts, ends, subject, kind, room, weeks) values
  ('00000000-0000-7000-8000-000000009710', 1, '08:00', '09:30', 'Signals', 'lecture', 'Amphi B', 'every'),
  ('00000000-0000-7000-8000-000000009710', 1, '09:40', '11:10', 'Circuits', 'lab', 'Lab 3', 'odd');
insert into public.year_periods (name, from_day, to_day, kind, level) values
  ('Winter holidays', '2026-12-27', '2026-12-31', 'none', null),
  ('Exams, semester 1', '2027-01-09', '2027-01-21', 'exams', 'L1'),
  ('Tests', '2026-12-13', '2026-12-17', 'exams', 'L2');

create function pg_temp.sees(who text) returns void language sql as
$$ select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000097%s", "role": "authenticated"}', who), true) $$;
-- "1 08:00-09:30 class Signals", one per piece.
create function pg_temp.week(day date, who uuid default null) returns text[] language sql as
$$ select coalesce(array_agg(concat_ws(' ', x ->> 'day', (x ->> 'from') || '-' || (x ->> 'to'), x ->> 'state', x ->> 'subject', x ->> 'label')), '{}')
     from jsonb_array_elements(public.schedule_week(day, who) -> 'pieces') x $$;
create function pg_temp.saves(day text, f text, t text, kind text, every boolean, label text default null, id uuid default null, who uuid default null)
returns uuid language sql volatile as
$$ select public.save_own_time(jsonb_build_object('id', id, 'day', day, 'from', f, 'to', t, 'kind', kind, 'every', every, 'label', label), who) $$;
create function pg_temp.busy(day date, f time, t time, who text default '01') returns text language sql as
$$ select concat_ws(' ', x ->> 'state', x ->> 'subject', x ->> 'kind', x ->> 'room', x ->> 'until', x ->> 'exams')
     from jsonb_array_elements(public.who_is_busy(array[('00000000-0000-7000-8000-0000000097' || who)::uuid], day, f, t)) x $$;

set local role authenticated;
select throws_ok('select * from public.own_times', '42501', null, 'nobody reads the table directly');
select throws_ok($$ select app.busy_at('{}', '2026-12-13', '08:00', '09:00') $$, '42501', null, 'nor the inside function');
select set_config('request.jwt.claims', '{"role": "authenticated"}', true);
select throws_ok($$ select public.schedule_week('2026-12-13') $$, '42501', null, 'a visitor has no week');

-- The group's timetable, on odd and even weeks and in the holidays.
select pg_temp.sees('01');
select is(pg_temp.week('2026-12-13'), '{"1 08:00-09:30 class Signals"}', 'an even week');
select is(pg_temp.week('2026-12-24'), '{"1 08:00-09:30 class Signals","1 09:40-11:10 class Circuits"}', 'an odd week, asked by any of its days');
select is(pg_temp.week('2026-12-26'), '{}', 'no class in the holidays');
select is(public.schedule_week('2027-01-10') -> 'pieces', '[]'::jsonb, 'nor during the exams of their level');
select is(public.schedule_week('2027-01-10') #>> '{periods,0,name}', 'Exams, semester 1', 'which the week names');
select is(public.schedule_week('2026-12-13') -> 'periods', '[]'::jsonb, 'another level''s tests are not theirs');
select is(public.schedule_week('2026-12-13') - 'pieces' - 'periods' - 'times',
  '{"week": "2026-12-12", "level": "L1", "group": "1", "edit": true, "known": true}'::jsonb, 'whose week it is');

-- Their own times.
select throws_ok($$ select pg_temp.saves('2026-12-13', '10:00', '09:00', 'away', true) $$, '22023', null, 'one ends after it starts');
select throws_ok($$ select pg_temp.saves('2026-12-13', '10:00', '11:00', 'party', true) $$, '22023', null, 'and is of a kind there is');
select lives_ok($$ select pg_temp.saves('2026-12-15', '15:00', '17:00', 'away', true, ' Driving lessons ') $$, 'one for every week');
select is(pg_temp.week('2026-12-20'), '{"1 08:00-09:30 class Signals","1 09:40-11:10 class Circuits","3 15:00-17:00 away Driving lessons"}', 'it is there the week after');
select lives_ok($$ select pg_temp.saves('2026-12-13', '08:30', '09:00', 'free', false) $$, 'part of a class is taken out, this week');
select is(pg_temp.week('2026-12-13'), '{"1 08:00-08:30 class Signals","1 08:30-09:00 free","1 09:00-09:30 class Signals","3 15:00-17:00 away Driving lessons"}', 'the class is cut around it');
select is(pg_temp.week('2026-12-06') @> '{"1 08:00-09:30 class Signals"}', true, 'the other weeks keep theirs');
select is(jsonb_array_length(public.schedule_week('2026-12-13') -> 'times'), 2, 'both are there to change');

-- An every week time, moved for one week.
select lives_ok($$ select pg_temp.saves('2026-12-15', '16:00', '18:00', 'away', false, 'Driving exam',
  (select (x ->> 'id')::uuid from jsonb_array_elements(public.schedule_week('2026-12-13') -> 'times') x where x ->> 'label' = 'Driving lessons')) $$, 'it moves this week');
select is(pg_temp.week('2026-12-13') @> '{"3 15:00-16:00 free","3 16:00-18:00 away Driving exam"}', true, 'its old hour is free');
select is(pg_temp.week('2026-12-20') @> '{"3 15:00-17:00 away Driving lessons"}', true, 'next week it is where it was');
select lives_ok($$ select pg_temp.saves('2026-12-15', '16:00', '18:30', 'class', false, null,
  (select (x ->> 'id')::uuid from jsonb_array_elements(public.schedule_week('2026-12-13') -> 'times') x where x ->> 'label' = 'Driving exam')) $$, 'one of a single week is changed in place');
select is(pg_temp.week('2026-12-13') @> '{"3 16:00-18:30 class"}', true, 'and reads back');
select throws_ok($$ select pg_temp.saves('2026-12-15', '16:00', '18:00', 'away', false, null, '00000000-0000-7000-8000-000000009799') $$, 'P0002', null, 'one that is gone isn''t');
select throws_ok($$ select public.who_is_busy('{}', '2026-12-13', '08:00', '09:00') $$, '42501', null, 'without the power nobody asks who is busy');
select throws_ok($$ select public.schedule_week('2026-12-13', '00000000-0000-7000-8000-000000009705') $$, '42501', null, 'nor reads another week');
select throws_ok($$ select pg_temp.saves('2026-12-15', '16:00', '18:00', 'away', false, null, null, '00000000-0000-7000-8000-000000009705') $$, '42501', null, 'nor writes in one');

-- Who sees availability.
select pg_temp.sees('02');
select is(pg_temp.week('2026-12-20', '00000000-0000-7000-8000-000000009701'),
  '{"1 08:00-09:30 class Signals","1 09:40-11:10 class Circuits","3 15:00-17:00 away"}', 'they see when, never what it is called');
select ok(not public.schedule_week('2026-12-13', '00000000-0000-7000-8000-000000009701') ? 'times'
  and public.schedule_week('2026-12-13', '00000000-0000-7000-8000-000000009701')::text !~ 'Driving|free|"own"', 'nor what was taken out');
select throws_ok($$ select pg_temp.saves('2026-12-15', '16:00', '18:00', 'away', false, null, null, '00000000-0000-7000-8000-000000009701') $$, '42501', null, 'view changes nothing');
select is(pg_temp.busy('2026-12-20', '10:00', '12:00'), 'class Circuits lab Lab 3 11:10', 'in class, which one and until when');
select is(pg_temp.busy('2026-12-13', '10:00', '12:00'), 'free', 'free in an even week');
select is(pg_temp.busy('2026-12-20', '09:30', '09:40'), 'free', 'and between two classes');
select is(pg_temp.busy('2026-12-22', '16:00', '18:00'), 'away 17:00', 'not available, without a reason');
select is(pg_temp.busy('2026-12-15', '16:00', '18:00'), 'class 18:30', 'nor what they wrote as a class');
select is(pg_temp.busy('2026-12-13', '08:30', '09:00'), 'free', 'a class taken out leaves them free');
select is(pg_temp.busy('2027-01-10', '08:00', '09:00'), 'free Exams, semester 1', 'during exams it says so');
select is(pg_temp.busy('2026-12-20', '10:00', '12:00', '04'), 'unknown', 'without a timetable, nobody knows');
select throws_ok($$ select public.who_is_busy('{}', '2026-12-13', '09:00', '09:00') $$, '22023', null, 'a time has a length');
select is(jsonb_array_length(public.who_is_busy(array(select id from public.profiles where false), '2026-12-13', '08:00', '09:00')), 0, 'nobody asked about, nobody told');

-- Who changes others' times.
select pg_temp.sees('03');
select ok(public.schedule_week('2026-12-20', '00000000-0000-7000-8000-000000009701')::text !~ 'Driving', 'they don''t read the label either');
select lives_ok($$ select pg_temp.saves('2026-12-22', '14:00', '17:00', 'away', true, 'Seen',
  (public.schedule_week('2026-12-20', '00000000-0000-7000-8000-000000009701') #>> '{times,0,id}')::uuid, '00000000-0000-7000-8000-000000009701') $$, 'and change a time');
select pg_temp.sees('01');
select is(pg_temp.week('2026-12-20') @> '{"3 14:00-17:00 away Driving lessons"}', true, 'whose label stays the person''s');
select pg_temp.sees('05');
select throws_ok($$ select public.delete_own_time('00000000-0000-7000-8000-000000009799') $$, 'P0002', null, 'nobody deletes what isn''t theirs');
select pg_temp.sees('01');
select public.delete_own_time((public.schedule_week('2026-12-20') #>> '{times,0,id}')::uuid);
select is(pg_temp.week('2026-12-20'), '{"1 08:00-09:30 class Signals","1 09:40-11:10 class Circuits"}', 'deleted, it is gone from every week');
reset role;
select is((select array_agg(l.action || ' ' || (l.new ? 'label')::text) from app.audit_log l where l.subject = 'own_times'), '{"update false"}',
  'only what someone else changed is in the record, without its label');

select * from finish();
rollback;
