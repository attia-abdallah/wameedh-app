-- pgTAP tests: who is free (P7.11): the people to ask about and their busy times over some days.
begin;
create extension if not exists pgtap with schema extensions;

select plan(19);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000098' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'student98'), ('02', 'reader98'), ('03', 'nogroup98'), ('04', 'closed98')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009802', 'schedules', true, false);
update public.profile_questions set options = '[{"value": "1", "for": "L1"}]' where key = 'group';
insert into public.profile_answers (person, question, value)
select '00000000-0000-7000-8000-000000009801', q.id, to_jsonb(v)
  from (values ('level', 'L1'), ('group', '1')) as a (k, v) join public.profile_questions q on q.key = a.k;
update public.week_count set odd_from = '2026-12-05' where true;
insert into public.timetables (id, level, grp) values ('00000000-0000-7000-8000-000000009810', 'L1', '1');
insert into public.timetable_sessions (timetable, day, starts, ends, subject, kind, room, weeks) values
  ('00000000-0000-7000-8000-000000009810', 1, '08:00', '09:30', 'Signals', 'lecture', 'Amphi B', 'every');
insert into public.own_times (person, day, on_week, starts, ends, kind, label) values
  ('00000000-0000-7000-8000-000000009801', 2, null, '10:00', '11:00', 'away', 'Dentist');
insert into public.year_periods (name, from_day, to_day, kind, level) values
  ('Exams, semester 1', '2027-01-09', '2027-01-21', 'exams', 'L1'),
  ('Tests', '2026-12-13', '2026-12-17', 'exams', 'L2');
insert into public.titles (id, name) values ('00000000-0000-7000-8000-000000009820', 'Media 98'), ('00000000-0000-7000-8000-000000009821', 'Nobody 98');
insert into public.title_holders (title, person) values
  ('00000000-0000-7000-8000-000000009820', '00000000-0000-7000-8000-000000009801'),
  ('00000000-0000-7000-8000-000000009820', '00000000-0000-7000-8000-000000009803'),
  ('00000000-0000-7000-8000-000000009820', '00000000-0000-7000-8000-000000009804');
update public.profiles set closed_at = now() where id = '00000000-0000-7000-8000-000000009804';

create function pg_temp.sees(who text) returns void language sql as
$$ select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000098%s", "role": "authenticated"}', who), true) $$;
create function pg_temp.asks(f date, t date) returns jsonb language sql as
$$ select public.busy_times(array['00000000-0000-7000-8000-000000009801', '00000000-0000-7000-8000-000000009803',
     '00000000-0000-7000-8000-000000009804']::uuid[], f, t) $$;

set local role authenticated;
select set_config('request.jwt.claims', '{"role": "authenticated"}', true);
select throws_ok('select public.schedule_people()', '42501', null, 'a visitor sees nobody');
select throws_ok($$ select pg_temp.asks('2026-12-12', '2026-12-17') $$, '42501', null, 'nor when they are busy');
select pg_temp.sees('01');
select throws_ok('select public.schedule_people()', '42501', null, 'nor does someone without the power');
select throws_ok($$ select pg_temp.asks('2026-12-12', '2026-12-17') $$, '42501', null, 'not even when others are busy');

select pg_temp.sees('02');
select is((select x -> 'people' from jsonb_array_elements(public.schedule_people() -> 'titles') x where x ->> 'name' = 'Media 98'),
  '["00000000-0000-7000-8000-000000009801", "00000000-0000-7000-8000-000000009803"]'::jsonb, 'a title comes with who holds it, not closed accounts');
select ok(not public.schedule_people()::text like '%Nobody 98%', 'a title nobody holds is left out');
select ok(public.schedule_people() -> 'people' @> '[{"id": "00000000-0000-7000-8000-000000009801", "name": "student98"}]', 'the people come by name');
select ok(not public.schedule_people()::text like '%closed98%', 'a closed account does not');
select ok(not public.schedule_people()::text like '%reader98%', 'nor who has no title');

select is(jsonb_array_length(pg_temp.asks('2026-12-12', '2026-12-17') -> 'busy'), 2, 'the class and their own time');
select is(pg_temp.asks('2026-12-12', '2026-12-17') #> '{busy,0}',
  '{"person": "00000000-0000-7000-8000-000000009801", "day": "2026-12-13", "from": "08:00", "to": "09:30", "state": "class", "subject": "Signals", "kind": "lecture", "room": "Amphi B"}'::jsonb,
  'a class says which one');
select is(pg_temp.asks('2026-12-12', '2026-12-17') #> '{busy,1}',
  '{"person": "00000000-0000-7000-8000-000000009801", "day": "2026-12-14", "from": "10:00", "to": "11:00", "state": "away"}'::jsonb,
  'their own time says only that they are away');
select ok(not pg_temp.asks('2026-12-12', '2026-12-17')::text like '%Dentist%', 'never what it is');
select is(pg_temp.asks('2026-12-12', '2026-12-17') -> 'unknown', '["00000000-0000-7000-8000-000000009803"]'::jsonb, 'who has no timetable is named apart');
select is(pg_temp.asks('2026-12-12', '2026-12-17') -> 'exams', '[]'::jsonb, 'the exams of another level are not theirs');
select is(pg_temp.asks('2027-01-09', '2027-01-14') #>> '{exams,0,name}', 'Exams, semester 1', 'their own exams are named');
select throws_ok($$ select pg_temp.asks('2026-12-17', '2026-12-12') $$, '22023', null, 'the days go forwards');
select throws_ok($$ select pg_temp.asks('2026-12-12', '2027-01-20') $$, '22023', null, 'five weeks at most');
select throws_ok($$ select public.busy_times(array_fill('00000000-0000-7000-8000-000000009801'::uuid, array[501]), '2026-12-12', '2026-12-17') $$,
  '22023', null, '500 people at most');

select * from finish();
rollback;
