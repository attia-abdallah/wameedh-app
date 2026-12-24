-- pgTAP tests: the default timetables and the year's calendar (P7.09).
begin;
create extension if not exists pgtap with schema extensions;

select plan(41);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000096' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'secretary96'), ('02', 'reader96'), ('03', 'nobody96')) as u (n, name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000009601', t.id from public.titles t where t.builtin = 'secretary';
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009602', 'schedules', true, false);
-- L1 has two groups here; the other levels have none.
update public.profile_questions set options = '[{"value": "1", "for": "L1"}, {"value": "2", "for": "L1"}]' where key = 'group';

create function pg_temp.week(l text, g text) returns jsonb language sql stable as
$$ select x from jsonb_array_elements(public.timetables_book() -> 'groups') x
    where x ->> 'level' = l and x ->> 'group' is not distinct from g $$;
create function pg_temp.saves(l text, g text, subject text, starts text default '08:00', ends text default '09:30', id uuid default null)
returns uuid language sql volatile as
$$ select public.save_timetable_session(l, g, jsonb_build_object('id', id, 'day', 1, 'from', starts, 'to', ends, 'subject', subject, 'kind', 'lecture', 'room', ' Amphi B ')) $$;

select is(app.saturday(d), '2026-12-19'::date, 'the week of ' || d || ' starts on Sat 19 Dec')
from unnest(array['2026-12-19', '2026-12-20', '2026-12-25']::date[]) d;
select is(app.saturday('2026-12-26'), '2026-12-26'::date, 'and Saturday starts the next');
select ok(app.odd_week('2026-08-29'), 'weeks are counted from an odd one');
select ok(not app.odd_week('2026-09-05') and app.odd_week('2026-09-18') and not app.odd_week('2026-08-28'), 'one in two, before it too');

set local role authenticated;
select throws_ok('select * from public.' || t, '42501', null, 'nobody reads ' || t || ' directly')
from unnest(array['timetables', 'timetable_sessions', 'year_periods', 'week_count']) t;

-- Without the power, and with view only.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009603", "role": "authenticated"}';
select throws_ok('select public.timetables_book()', '42501', null, 'nobody else reads the timetables');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009602", "role": "authenticated"}';
select is(public.timetables_book() ->> 'edit', 'false', 'view reads them');
select throws_ok(q, '42501', null, 'view changes nothing: ' || q)
from unnest(array[
  $$ select pg_temp.saves('L1', '1', 'Signals') $$,
  $$ select public.delete_timetable_session('00000000-0000-7000-8000-000000009699') $$,
  $$ select public.copy_timetable('L1', '1', 'L1', '2') $$,
  $$ select public.save_year_period('{"name": "Ramadan", "from": "2027-02-08", "to": "2027-03-09"}') $$,
  $$ select public.delete_year_period('00000000-0000-7000-8000-000000009699') $$,
  $$ select public.set_week_odd(true) $$]) q;

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009601", "role": "authenticated"}';
select is((select jsonb_agg(concat_ws(' ', x ->> 'level', x ->> 'group')) from jsonb_array_elements(public.timetables_book() -> 'groups') x),
  '["L1 1", "L1 2", "L2", "L3", "M1", "M2"]'::jsonb, 'every group is there, and a level without groups once');

-- Sessions.
select throws_ok($$ select pg_temp.saves('L1', '1', ' ') $$, '22023', null, 'a session needs a subject');
select throws_ok($$ select pg_temp.saves('L1', '1', 'Signals', '10:00', '09:00') $$, '22023', null, 'and ends after it starts');
select throws_ok($$ select pg_temp.saves('L1', '9', 'Signals') $$, 'P0002', null, 'its group is one people can choose');
select throws_ok($$ select pg_temp.saves('L1', null, 'Signals') $$, 'P0002', null, 'a level with groups has no week of its own');
select lives_ok($$ select pg_temp.saves('L1', '1', 'Signals', '09:40', '11:10'), pg_temp.saves('L1', '1', 'Analog electronics') $$, 'two are added');
select is((select jsonb_agg(s - 'id') from jsonb_array_elements(pg_temp.week('L1', '1') -> 'sessions') s),
  '[{"day": 1, "from": "08:00", "to": "09:30", "subject": "Analog electronics", "kind": "lecture", "room": "Amphi B", "weeks": "every"},
    {"day": 1, "from": "09:40", "to": "11:10", "subject": "Signals", "kind": "lecture", "room": "Amphi B", "weeks": "every"}]'::jsonb, 'they read back by day and time');
select ok(pg_temp.week('L1', '1') ? 'changed' and not pg_temp.week('L1', '2') ? 'changed', 'only a group with sessions says when it changed');
select lives_ok($$ select pg_temp.saves('L1', '1', 'Signals 2', '09:40', '11:10', (pg_temp.week('L1', '1') #>> '{sessions,1,id}')::uuid) $$, 'one is changed');
select throws_ok($$ select pg_temp.saves('L1', '2', 'Signals', '09:40', '11:10', (pg_temp.week('L1', '1') #>> '{sessions,1,id}')::uuid) $$,
  'P0002', null, 'not from another group''s week');

-- Copying.
select throws_ok($$ select public.copy_timetable('L2', null, 'L1', '2') $$, 'P0002', null, 'a week without sessions isn''t copied');
select throws_ok($$ select public.copy_timetable('L1', '1', 'L1', '1') $$, '22023', null, 'nor one into itself');
select lives_ok($$ select pg_temp.saves('L2', null, 'Old'), public.copy_timetable('L1', '1', 'L2', null) $$, 'a week is copied');
select is((select jsonb_agg(s ->> 'subject') from jsonb_array_elements(pg_temp.week('L2', null) -> 'sessions') s),
  '["Analog electronics", "Signals 2"]'::jsonb, 'it replaces what was there');
select lives_ok($$ select public.delete_timetable_session((pg_temp.week('L1', '1') #>> '{sessions,0,id}')::uuid) $$, 'a session is taken out');
select ok(jsonb_array_length(pg_temp.week('L1', '1') -> 'sessions') = 1 and jsonb_array_length(pg_temp.week('L2', null) -> 'sessions') = 2,
  'the copy keeps its own');
select public.copy_timetable(null, null, 'L2', null);
select ok(not pg_temp.week('L2', null) ? 'sessions', 'a week is emptied');

-- The year.
select throws_ok($$ select public.save_year_period('{"name": "Ramadan", "from": "2027-03-09", "to": "2027-02-08"}') $$, '22023', null, 'a period ends after it starts');
select throws_ok($$ select public.save_year_period('{"name": "Tests", "from": "2027-01-03", "to": "2027-01-07", "level": "L9"}') $$, 'P0002', null, 'and is for a level there is');
select lives_ok($$ select public.save_year_period('{"name": "Ramadan", "from": "2027-02-08", "to": "2027-03-09", "about": true}'),
  public.save_year_period('{"name": "Tests", "from": "2027-01-03", "to": "2027-01-07", "kind": "exams", "level": "L1", "group": "2"}') $$, 'two are added');
select is((select jsonb_agg(p - 'id') from jsonb_array_elements(public.timetables_book() -> 'periods') p),
  '[{"name": "Tests", "from": "2027-01-03", "to": "2027-01-07", "kind": "exams", "about": false, "level": "L1", "group": "2"},
    {"name": "Ramadan", "from": "2027-02-08", "to": "2027-03-09", "kind": "mark", "about": true}]'::jsonb, 'they read back by day');
select public.delete_year_period((public.timetables_book() #>> '{periods,0,id}')::uuid);
select is(jsonb_array_length(public.timetables_book() -> 'periods'), 1, 'one is deleted');

select public.set_week_odd(false);
reset role;
select ok(not app.odd_week((now() at time zone 'Africa/Algiers')::date), 'this week becomes an even one');

select * from finish();
rollback;
