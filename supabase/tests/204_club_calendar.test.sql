-- pgTAP tests: the club's calendar (P6.24), 1 Jan 2027.
begin;
create extension if not exists pgtap with schema extensions;
select plan(25);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000204' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'learner204'), ('02', 'caller204'), ('03', 'other204'), ('04', 'tickets204')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000204' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000204%s", "role": "authenticated"}', n), true) $$;
create function pg_temp.d(n int) returns date language sql as $$ select (now() at time zone 'Africa/Algiers')::date + n $$;
delete from public.year_periods;
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.id('04'), 'tickets', true, false);

-- Two workshops: one for everybody, one only for who was accepted in it.
insert into public.workshops (id, name, slug, default_room, audience, published_at) values
  (pg_temp.id('a1'), 'Kicad 204', 'kicad-204', 'B12', null, now()),
  (pg_temp.id('a2'), 'Hidden 204', 'hidden-204', null, null, null);
insert into public.workshop_sessions (id, workshop, position, day, ends_day, starts, room) values
  (pg_temp.id('b1'), pg_temp.id('a1'), 1, pg_temp.d(-1), pg_temp.d(1), '10:00', null),
  (pg_temp.id('b2'), pg_temp.id('a1'), 2, pg_temp.d(2), null, '10:00', 'B14'),
  (pg_temp.id('b3'), pg_temp.id('a1'), 3, pg_temp.d(80), null, '10:00', null),
  (pg_temp.id('b4'), pg_temp.id('a2'), 1, pg_temp.d(2), null, '10:00', null);
insert into public.workshop_groups (id, workshop, position, name) values (pg_temp.id('c1'), pg_temp.id('a1'), 1, 'Group 1');
insert into public.workshop_group_times (grp, session, day, starts) values (pg_temp.id('c1'), pg_temp.id('b2'), pg_temp.d(3), '14:00');
insert into public.workshop_applications (id, workshop, person, status, answered_at) values (pg_temp.id('e1'), pg_temp.id('a1'), pg_temp.id('01'), 'accepted', now());
insert into public.workshop_places (application, grp) values (pg_temp.id('e1'), pg_temp.id('c1')) on conflict (application) do update set grp = excluded.grp;
insert into public.workshop_tasks (id, workshop, position, title, closes_at) values
  (pg_temp.id('f1'), pg_temp.id('a1'), 1, 'Board 204', (pg_temp.d(4) + time '23:59') at time zone 'Africa/Algiers');

insert into public.meetings (id, title, day, starts, place, called_by) values
  (pg_temp.id('11'), 'Board meeting 204', pg_temp.d(1), '18:00', 'Club room', pg_temp.id('02')),
  (pg_temp.id('12'), 'Old meeting 204', pg_temp.d(-3), '18:00', 'Club room', pg_temp.id('02'));
insert into public.meeting_people (meeting, person) values (pg_temp.id('11'), pg_temp.id('01'));

insert into public.tasks (id, title, due_on, due_at, opened_by, shown) values
  (pg_temp.id('21'), 'Photos 204', pg_temp.d(5), '23:59', pg_temp.id('02'), true),
  (pg_temp.id('22'), 'Secret 204', pg_temp.d(5), null, pg_temp.id('02'), false);
insert into public.task_to (task, person) values (pg_temp.id('21'), pg_temp.id('01')), (pg_temp.id('22'), pg_temp.id('02'));

insert into public.year_periods (id, name, from_day, to_day, kind, level) values
  (pg_temp.id('31'), 'Holidays 204', pg_temp.d(-2), pg_temp.d(6), 'none', null),
  (pg_temp.id('32'), 'Exams 204', pg_temp.d(20), pg_temp.d(30), 'exams', null),
  (pg_temp.id('33'), 'Exams with a session 204', pg_temp.d(0), pg_temp.d(3), 'exams', null),
  (pg_temp.id('34'), 'Another level 204', pg_temp.d(8), pg_temp.d(9), 'mark', 'L9');

create function pg_temp.one(n text) returns jsonb language sql as $$
  select x from jsonb_array_elements(public.club_calendar() -> 'items') x where x ->> 'id' = pg_temp.id(n)::text $$;
create function pg_temp.all_of() returns text language sql as $$
  select string_agg(right(x ->> 'id', 2), ' ' order by n) from jsonb_array_elements(public.club_calendar() -> 'items') with ordinality w (x, n)
   where x ->> 'id' like '%-0000000204%' $$;
grant execute on all functions in schema pg_temp to authenticated, anon;

set local role authenticated;
select pg_temp.as_who('01');
select is(pg_temp.all_of(), '33 31 b1 11 b2 f1 21 32', 'the days in order, what has no hour first');
select is(pg_temp.one('b1') ->> 'day', pg_temp.d(0)::text, 'what began before stands on today');
select is(pg_temp.one('b1') ->> 'began', pg_temp.d(-1)::text, 'and says when it began');
select is(pg_temp.one('b1') ? 'time', false, 'without the hour it began at');
select is(pg_temp.one('b1') ->> 'place', 'B12', 'the workshop''s room');
select is(pg_temp.one('b2') ->> 'day', pg_temp.d(3)::text, 'their own group''s day');
select is(pg_temp.one('b2') ->> 'time', '14:00', 'and its hour');
select is((pg_temp.one('b2') ->> 'number')::int, 2, 'which session it is');
select is(pg_temp.one('b2') -> 'mine', 'true', 'they''re in it');
select is(pg_temp.one('11') -> 'mine', 'true', 'they''re invited');
select is(pg_temp.one('21') -> 'mine', 'true', 'the ticket is theirs');
select is(pg_temp.one('f1') ->> 'name', 'Kicad 204', 'a workshop''s task says which workshop');
select is(pg_temp.one('32') -> 'paused', 'true', 'the club waits for the exams');
select is(pg_temp.one('33') ? 'paused', false, 'not when a session is in them');

select pg_temp.as_who('03');
select is(pg_temp.all_of(), '33 31 b1 b2 32', 'somebody else: what is for everyone');
select is(pg_temp.one('b2') ->> 'day', pg_temp.d(2)::text, 'the session''s own day');
select is(pg_temp.one('b2') ? 'mine', false, 'not theirs');

select pg_temp.as_who('04');
select is(pg_temp.all_of(), '33 31 b1 b2 21 32', 'who sees the club''s tickets sees the shared one');
select is(pg_temp.one('21') ? 'mine', false, 'as somebody else''s');
select is(pg_temp.one('21') #>> '{to,0,name}', 'learner204', 'with whose it is');

select pg_temp.as_who('02');
select is(pg_temp.one('11') -> 'mine', 'true', 'whoever called a meeting has it');
select is(pg_temp.one('21') ? 'mine', false, 'a ticket opened for somebody else isn''t theirs to do');
select is(pg_temp.one('22') -> 'mine', 'true', 'one opened for oneself is');

set local role anon;
select set_config('request.jwt.claims', '', true);
select throws_ok($$ select public.club_calendar() $$, '42501', null, 'a visitor has no calendar');
reset role;
select is(has_function_privilege('authenticated', 'app.calendar_tasks(uuid, date, date)', 'execute'), false, 'its parts stay closed');
select * from finish();
rollback;
