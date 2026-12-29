-- pgTAP tests: a workshop's tasks, the hand-ins and the sign-off (P3.02 to P3.06).
begin;
create extension if not exists pgtap with schema extensions;

select plan(117);

-- 01 made the workshop, 02 mentors team 1, 03 teaches group B; 04 and 05 are team 1 (group A),
-- 06 is team 2 (group B), 07 is in neither, 08 was accepted and not told, 09 is nobody.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000122' || lpad(i::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'p' || i || '.122@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || i)
from generate_series(1, 9) i;
create function pg_temp.who(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000122' || n)::uuid $$;
create function pg_temp.be(n text) returns text language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', pg_temp.who(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, created_by, published_at) values
  (pg_temp.who('a1'), 'Embedded 122', pg_temp.who('01'), now()), (pg_temp.who('a2'), 'Other 122', pg_temp.who('01'), now());
insert into public.workshop_sessions (id, workshop, position, title, day, starts, room) values
  (pg_temp.who('b1'), pg_temp.who('a1'), 1, 'First', current_date - 7, '14:00', 'A103'),
  (pg_temp.who('b2'), pg_temp.who('a1'), 2, 'Second', current_date + 7, '14:00', 'A103'),
  (pg_temp.who('b3'), pg_temp.who('a2'), 1, 'Elsewhere', null, null, null);
insert into public.workshop_groups (id, workshop, position, name, room) values
  (pg_temp.who('c1'), pg_temp.who('a1'), 1, 'Group A', null), (pg_temp.who('c2'), pg_temp.who('a1'), 2, 'Group B', 'B12');
insert into public.workshop_group_times (grp, session, day, starts) values (pg_temp.who('c2'), pg_temp.who('b2'), current_date + 8, '10:00');
insert into public.workshop_teams (id, workshop, grp, position, mentor) values
  (pg_temp.who('d1'), pg_temp.who('a1'), pg_temp.who('c1'), 0, pg_temp.who('02')), (pg_temp.who('d2'), pg_temp.who('a1'), pg_temp.who('c2'), 0, null);
insert into public.workshop_applications (id, workshop, person, status, answered_at) values
  (pg_temp.who('e4'), pg_temp.who('a1'), pg_temp.who('04'), 'accepted', now()), (pg_temp.who('e5'), pg_temp.who('a1'), pg_temp.who('05'), 'accepted', now()),
  (pg_temp.who('e6'), pg_temp.who('a1'), pg_temp.who('06'), 'accepted', now()), (pg_temp.who('e7'), pg_temp.who('a1'), pg_temp.who('07'), 'accepted', now()),
  (pg_temp.who('e8'), pg_temp.who('a1'), pg_temp.who('08'), 'accepted', null);
insert into public.workshop_places (application, grp, team) values
  (pg_temp.who('e4'), pg_temp.who('c1'), pg_temp.who('d1')), (pg_temp.who('e5'), pg_temp.who('c1'), pg_temp.who('d1')),
  (pg_temp.who('e6'), pg_temp.who('c2'), pg_temp.who('d2'));
insert into public.workshop_team (workshop, person, role) values (pg_temp.who('a1'), pg_temp.who('03'), 'instructor');
insert into public.workshop_team_groups (workshop, person, grp) values (pg_temp.who('a1'), pg_temp.who('03'), pg_temp.who('c2'));

create temp table made (name text primary key, id uuid);
grant all on made to authenticated, service_role;
create function pg_temp.t(n text) returns uuid language sql stable as $$ select m.id from made m where m.name = n $$;
create function pg_temp.soon(n int) returns text language sql stable as
$$ select to_char(now() at time zone 'Africa/Algiers' + make_interval(hours => n), 'YYYY-MM-DD"T"HH24:MI') $$;
-- Makes a task as whoever is signed in, and keeps its id under its title.
create function pg_temp.make(title text, more jsonb default '{}', w text default 'a1') returns uuid language plpgsql as $$
declare i uuid := public.save_workshop_task(pg_temp.who(w), jsonb_build_object('title', title) || more);
begin insert into made values (make.title, i) on conflict (name) do update set id = excluded.id; return i; end $$;
create function pg_temp.link(l text default 'https://github.com/wameedh/x') returns jsonb language sql as $$ select jsonb_build_array(jsonb_build_object('link', l)) $$;
create function pg_temp.state(t text) returns text language sql stable as $$ select public.workshop_task_page(pg_temp.t(t)) ->> 'state' $$;
create function pg_temp.notes(p text, what text) returns bigint language sql stable security definer as
$$ select count(*) from public.inbox_notes n where n.person = pg_temp.who(p) and n.kind = 'task' and n.data ->> 'what' = notes.what $$;

create function pg_temp.record(p text) returns text language sql stable security definer as
$$ select r.done || ' of ' || r.tasks || case when r.signed_at is not null then ', signed by ' || (select full_name from public.profiles where id = r.signed_by) else '' end
     from app.learning_record(pg_temp.who('a1'), pg_temp.who(p)) r $$;
create function pg_temp.late(t text) returns void language sql security definer as
$$ update public.workshop_tasks set closes_at = now() - interval '1 hour' where id = pg_temp.t(t) $$;

set local role service_role;
select throws_ok('select * from public.task_work', '42501', null, 'the server reads no hand-in by itself');
set local role authenticated;
select throws_ok('select * from public.workshop_tasks', '42501', null, 'nor the app a task');

-- Who makes tasks ------------------------------------------------------------------------
select pg_temp.be('01');
select lives_ok($$ select pg_temp.make('Blink the LED', jsonb_build_object('session', pg_temp.who('b1'), 'due', pg_temp.soon(5),
  'body', '[{"k":"p","c":[{"t":"Go"}]}]'::jsonb, 'files', pg_temp.link())) $$, 'who edits the workshop makes a task for everyone');
select throws_ok($$ select pg_temp.make(' ') $$, '22023', null, 'with a title');
select throws_ok($$ select pg_temp.make('x', '{"scope":"groups","to":[]}') $$, '22023', null, 'and someone it is for');
select throws_ok($$ select pg_temp.make('x', jsonb_build_object('session', pg_temp.who('b3'))) $$, '22023', null, 'not in another workshop''s session');
select throws_ok($$ select pg_temp.make('x', jsonb_build_object('scope', 'people', 'to', jsonb_build_array(pg_temp.who('09')))) $$, '22023', null, 'nor for who isn''t accepted');
select throws_ok($$ select pg_temp.make('x', '{"due":"2026-13-40T10:00"}') $$, '22023', null, 'nor due on no day');
select throws_ok($$ select pg_temp.make('x', '{"due":"tomorrow"}') $$, '22023', null, 'nor in words');
select throws_ok($$ select pg_temp.make('x', '{"body":[{"k":"picture","file":"00000000-0000-7000-8000-000000012201"}]}') $$, '22023', null, 'its text has no pictures');
select is(pg_temp.notes('04', 'new'), 1::bigint, 'who it is for gets a note');
select is(pg_temp.notes('08', 'new'), 0::bigint, 'not who doesn''t know yet that they are accepted');
select pg_temp.make('Read it', '{"counts":false}');
select pg_temp.make('Extra pin', jsonb_build_object('scope', 'people', 'to', jsonb_build_array(pg_temp.who('07'))));

select pg_temp.be('02');
select throws_ok($$ select pg_temp.make('For all') $$, '42501', null, 'a mentor doesn''t write for everyone');
select throws_ok($$ select pg_temp.make('x', jsonb_build_object('scope', 'teams', 'to', jsonb_build_array(pg_temp.who('d2')))) $$, '42501', null, 'nor for another team');
select throws_ok($$ select pg_temp.make('x', '{"scope":"teams","every_team":true}') $$, '42501', null, 'nor for every team');
select throws_ok($$ select pg_temp.make('x', jsonb_build_object('scope', 'people', 'to', jsonb_build_array(pg_temp.who('04'), pg_temp.who('06')))) $$, '42501', null, 'nor for people of another');
select lives_ok($$ select pg_temp.make('Pick a sensor', jsonb_build_object('scope', 'teams', 'to', jsonb_build_array(pg_temp.who('d1')))) $$, 'but for their own team');
select lives_ok($$ select pg_temp.make('For one', jsonb_build_object('scope', 'people', 'to', jsonb_build_array(pg_temp.who('04')))) $$, 'or some of it');
select throws_ok($$ select public.save_workshop_task(pg_temp.who('a1'), jsonb_build_object('id', pg_temp.t('Blink the LED'), 'title', 'Mine')) $$, '42501', null, 'they don''t change a task of everyone''s');
select throws_ok($$ select public.order_tasks(pg_temp.who('a1'), '{}') $$, '42501', null, 'nor the order');
select throws_ok($$ select pg_temp.make('x', '{}', 'a2') $$, '42501', null, 'nor anything in another workshop');

select pg_temp.be('03');
select lives_ok($$ select pg_temp.make('For B', jsonb_build_object('scope', 'groups', 'to', jsonb_build_array(pg_temp.who('c2')))) $$, 'an instructor writes for their group');
select throws_ok($$ select pg_temp.make('x', jsonb_build_object('scope', 'groups', 'to', jsonb_build_array(pg_temp.who('c1')))) $$, '42501', null, 'not for another');
select is((select string_agg(x ->> 'name', ', ') from jsonb_array_elements(public.workshop_tasks(pg_temp.who('a1')) -> 'groups') x), 'Group B', 'and chooses only from theirs');
select is((select string_agg(x ->> 'name', ', ') from jsonb_array_elements(public.workshop_tasks(pg_temp.who('a1')) -> 'people') x), 'Person 6', 'people too');

select pg_temp.be('04');
select throws_ok($$ select public.workshop_tasks(pg_temp.who('a1')) $$, '42501', null, 'who takes part doesn''t manage tasks');
select throws_ok($$ select pg_temp.make('x') $$, '42501', null, 'nor makes one');
select throws_ok($$ select public.task_hand_ins(pg_temp.t('Blink the LED')) $$, '42501', null, 'nor sees the hand-ins');

-- What each one has ----------------------------------------------------------------------
select is((select string_agg(coalesce(x ->> 'n', '-') || ' ' || (x ->> 'title') || ' ' || (x ->> 'state'), ', ' order by o)
             from jsonb_array_elements(public.learning_space(pg_temp.who('a1')) -> 'tasks') with ordinality j (x, o)),
  '1 Blink the LED open, 2 Read it open, - Pick a sensor open, - For one open', 'the learning space lists my tasks, numbered when they are everyone''s');
select throws_ok($$ select public.workshop_task_page(pg_temp.t('Extra pin')) $$, '42501', null, 'a task for someone else isn''t mine');
select is(public.learning_space(pg_temp.who('a1')) #>> '{team,mentor,name}', 'Person 2', 'and says who mentors my team');
select ok((public.learning_space(pg_temp.who('a1')) #> '{sessions,0}') ? 'begun' and not (public.learning_space(pg_temp.who('a1')) #> '{sessions,1}') ? 'begun', 'which sessions began');
select is(public.workshop_page(pg_temp.who('a1')::text) #>> '{learning,title}', 'Blink the LED', 'the workshop''s page says what is due next');
select pg_temp.be('06');
select is(public.learning_space(pg_temp.who('a1')) #>> '{sessions,1,starts}', '10:00', 'a group that meets at another time sees its own');
select is(public.learning_space(pg_temp.who('a1')) #>> '{sessions,1,room}', 'B12', 'and its room');
select pg_temp.be('08');
select throws_ok($$ select public.learning_space(pg_temp.who('a1')) $$, '42501', null, 'closed until they are told');
select ok(not public.workshop_page(pg_temp.who('a1')::text) ? 'learning', 'and the page doesn''t give it away');
select pg_temp.be('09');
select throws_ok($$ select public.learning_space(pg_temp.who('a1')) $$, '42501', null, 'and to anybody else');
select throws_ok($$ select public.learning_session(pg_temp.who('b1')) $$, '42501', null, 'the sessions too');

-- Handing in, alone ----------------------------------------------------------------------
select pg_temp.be('04');
select throws_ok($$ select public.hand_in(pg_temp.t('Blink the LED')) $$, '22023', null, 'nothing isn''t handed in');
select is(public.change_work(pg_temp.t('Blink the LED'), pg_temp.link('https://a.dz'), '{}', 'Hello') #>> '{draft,note}', 'Hello', 'a draft keeps the note');
select is(jsonb_array_length(public.change_work(pg_temp.t('Blink the LED'), pg_temp.link('https://a.dz') || pg_temp.link('https://b.dz')) #> '{draft,files}'), 2, 'the same link comes once');
select is(public.change_work(pg_temp.t('Blink the LED'), '[]', array['https://a.dz']) #>> '{draft,files,0,link}', 'https://b.dz', 'one is taken off');
select throws_ok($$ select public.change_work(pg_temp.t('Blink the LED'), '[{"link":"javascript:x"}]') $$, '22023', null, 'only web addresses');
select is(public.hand_in(pg_temp.t('Blink the LED')) ->> 'state', 'handed', 'handed in');
select ok(not public.workshop_task_page(pg_temp.t('Blink the LED')) ? 'late' and not public.workshop_task_page(pg_temp.t('Blink the LED')) ? 'may', 'in time, and no more');
select throws_ok($$ select public.hand_in(pg_temp.t('Blink the LED')) $$, '55000', null, 'once (R147)');
select throws_ok($$ select public.change_work(pg_temp.t('Blink the LED'), pg_temp.link()) $$, '55000', null, 'and nothing is added to it');
select is(pg_temp.record('04'), '0 of 3', 'handed in isn''t done; one that doesn''t count isn''t counted');

-- Late, and closed -----------------------------------------------------------------------
select pg_temp.late('Blink the LED');
select pg_temp.be('05');
select is(pg_temp.state('Blink the LED'), 'closed', 'past its end it is closed');
select throws_ok($$ select public.change_work(pg_temp.t('Blink the LED'), pg_temp.link()) $$, '55000', null, 'nothing more goes in');
select pg_temp.be('01');
select public.save_workshop_task(pg_temp.who('a1'), jsonb_build_object('id', pg_temp.t('Blink the LED'), 'title', 'Blink the LED', 'due', pg_temp.soon(-1), 'late', true));
select is(pg_temp.notes('05', 'new'), 3::bigint, 'changing a task tells nobody again');
select pg_temp.be('05');
select is(pg_temp.state('Blink the LED'), 'overdue', 'unless late ones are taken');
select public.change_work(pg_temp.t('Blink the LED'), pg_temp.link());
select is(public.hand_in(pg_temp.t('Blink the LED')) ->> 'late', 'true', 'and it says it was late');

-- Checking -------------------------------------------------------------------------------
select pg_temp.be('01');
select is((select jsonb_build_object('h', x -> 'handed', 'c', x -> 'to_check', 'of', x -> 'of') from public.task_hand_ins(pg_temp.t('Blink the LED')) x), '{"h":2,"c":2,"of":4}', '2 of 4 handed in');
select pg_temp.be('02');
select is((select string_agg(x ->> 'name', ', ' order by x ->> 'name') from jsonb_array_elements(public.task_hand_ins(pg_temp.t('Blink the LED')) -> 'list') x), 'Person 4, Person 5', 'a mentor sees their team only');
select throws_ok($$ select public.hand_in_page(pg_temp.t('Blink the LED'), pg_temp.who('06')) $$, 'P0002', null, 'nobody else''s');
select throws_ok($$ select public.check_work(pg_temp.t('Read it'), pg_temp.who('04')) $$, '55000', null, 'nothing handed in, nothing to check');
select is(public.hand_in_page(pg_temp.t('Blink the LED'), pg_temp.who('04')) #>> '{work,files,0,link}', 'https://b.dz', 'they open one');
select lives_ok($$ select public.check_work(pg_temp.t('Blink the LED'), pg_temp.who('04'), ' Clean ') $$, 'and say it is done');
select is(pg_temp.record('04'), '1 of 3', 'which counts');
select throws_ok($$ select public.close_task(pg_temp.t('Blink the LED')) $$, '42501', null, 'closing it is for who made it for everyone');
select throws_ok($$ select public.reopen_task(pg_temp.t('Blink the LED'), pg_temp.soon(9)) $$, '42501', null, 'opening it for everyone too');
select pg_temp.be('04');
select is(public.workshop_task_page(pg_temp.t('Blink the LED')) #>> '{work,comment}', 'Clean', 'the comment reaches who made it');
select is(pg_temp.notes('04', 'done'), 1::bigint, 'with a note');
select throws_ok($$ select public.check_work(pg_temp.t('Blink the LED'), pg_temp.who('05')) $$, '42501', null, 'nobody checks a friend''s');

-- Reopening ------------------------------------------------------------------------------
select pg_temp.be('02');
select throws_ok($$ select public.reopen_task(pg_temp.t('Blink the LED'), null, array[pg_temp.who('04')]) $$, '22023', null, 'reopening always has an end');
select throws_ok($$ select public.reopen_task(pg_temp.t('Blink the LED'), pg_temp.soon(-1), array[pg_temp.who('04')]) $$, '22023', null, 'still to come');
select throws_ok($$ select public.reopen_task(pg_temp.t('Blink the LED'), pg_temp.soon(9), array[pg_temp.who('04'), pg_temp.who('06')]) $$, '42501', null, 'for people of theirs');
select lives_ok($$ select public.reopen_task(pg_temp.t('Blink the LED'), pg_temp.soon(9), array[pg_temp.who('04')]) $$, 'for one of them');
select is(pg_temp.record('04'), '0 of 3', 'while it is open again it isn''t done');
select pg_temp.be('04');
select is(pg_temp.state('Blink the LED'), 'reopened', 'they see it');
select is(public.workshop_task_page(pg_temp.t('Blink the LED')) #>> '{draft,files,0,link}', 'https://b.dz', 'with what they had handed in');
select is(pg_temp.notes('04', 'reopened'), 1::bigint, 'and a note');
reset role;
update public.task_work set reopened_until = now() - interval '1 hour' where task = pg_temp.t('Blink the LED') and person = pg_temp.who('04');
set local role authenticated;
select is(pg_temp.state('Blink the LED'), 'done', 'not handed in again before its end, the first stands');
reset role;
update public.task_work set reopened_until = now() + interval '1 hour' where task = pg_temp.t('Blink the LED') and person = pg_temp.who('04');
set local role authenticated;
select ok(not public.hand_in(pg_temp.t('Blink the LED')) ? 'late', 'handed in again it isn''t late');
select is(pg_temp.state('Blink the LED'), 'handed', 'and waits to be checked again');
select pg_temp.be('01');
select public.close_task(pg_temp.t('Blink the LED'));
select is(public.task_hand_ins(pg_temp.t('Blink the LED')) ->> 'closed_by', 'Person 1', 'closed by hand, it says by whom');
select pg_temp.be('07');
select is(pg_temp.state('Blink the LED'), 'closed', 'closed for everyone');
select pg_temp.be('01');
select public.reopen_task(pg_temp.t('Blink the LED'), pg_temp.soon(9));
select pg_temp.be('07');
select is(pg_temp.state('Blink the LED'), 'open', 'and open again');
select pg_temp.be('04');
select is(pg_temp.state('Blink the LED'), 'handed', 'what was handed in stays');

-- One for the team -----------------------------------------------------------------------
select public.change_work(pg_temp.t('Pick a sensor'), pg_temp.link('https://four.dz'));
select pg_temp.be('05');
select is(jsonb_array_length(public.change_work(pg_temp.t('Pick a sensor'), pg_temp.link('https://five.dz')) #> '{draft,files}'), 2, 'a team puts it together');
select public.hand_in(pg_temp.t('Pick a sensor'));
select pg_temp.be('04');
select is(public.workshop_task_page(pg_temp.t('Pick a sensor')) #>> '{work,by}', 'Person 5', 'handed in by one, it is everyone''s');
select throws_ok($$ select public.hand_in(pg_temp.t('Pick a sensor')) $$, '55000', null, 'and only once');
select pg_temp.be('02');
select is((select jsonb_build_object('of', x -> 'of', 'who', x #> '{list,0,who}', 'n', jsonb_array_length(x #> '{list,0,people}')) from public.task_hand_ins(pg_temp.t('Pick a sensor')) x),
  jsonb_build_object('of', 1, 'who', pg_temp.who('d1'), 'n', 2), 'the list is of teams');
select is(public.my_people(pg_temp.who('d1')) #>> '{team,to_check}', null, 'My team');
select is((select x ->> 'did' || ' of ' || (x ->> 'tasks') from jsonb_array_elements(public.my_people(pg_temp.who('d1')) -> 'people') x where x ->> 'name' = 'Person 4'), '2 of 4', 'counts what each one did');
select public.check_work(pg_temp.t('Pick a sensor'), pg_temp.who('d1'));
select is(pg_temp.record('05'), '1 of 2', 'done for each of the team');
reset role;
-- They change teams, and the team is removed: what they did stays theirs.
update public.workshop_places set team = pg_temp.who('d2'), grp = pg_temp.who('c2') where application = pg_temp.who('e5');
delete from public.workshop_teams where id = pg_temp.who('d1');
set local role authenticated;
select is(pg_temp.record('05'), '1 of 3', 'after changing teams too');
select pg_temp.be('01');
select is(public.task_hand_ins(pg_temp.t('Pick a sensor')) #>> '{list,0,name}', 'Person 4, Person 5', 'a removed team''s hand-in has their names');
select is(public.task_hand_ins(pg_temp.t('Pick a sensor')) ->> 'of', '1', 'and the task isn''t suddenly for every team');

-- My team and the sign-off ---------------------------------------------------------------
reset role;
update public.workshop_teams set mentor = pg_temp.who('02') where id = pg_temp.who('d2');
insert into public.workshop_attendance (session, person, status) values (pg_temp.who('b1'), pg_temp.who('06'), 'absent'), (pg_temp.who('b1'), pg_temp.who('05'), 'justified');
set local role authenticated;
select pg_temp.be('02');
select throws_ok($$ select public.save_team_job(pg_temp.who('d2'), ' ', '[{"k":"p","c":[{"t":"x"}]}]') $$, '22023', null, 'a job has a title');
select lives_ok($$ select public.save_team_job(pg_temp.who('d2'), 'The alert system', '[{"k":"p","c":[{"t":"Sound it"}]}]', pg_temp.link()) $$, 'the mentor writes the job');
select is(pg_temp.notes('06', 'job'), 1::bigint, 'and the team hears of it');
select lives_ok($$ select public.sign_off(pg_temp.who('a1'), array[pg_temp.who('05'), pg_temp.who('06')]) $$, 'they sign the team off');
select throws_ok($$ select public.sign_off(pg_temp.who('a1'), array[pg_temp.who('07')]) $$, '42501', null, 'nobody else');
select is(pg_temp.record('05'), '1 of 3, signed by Person 2', 'the certificates read tasks done of all, and by whom they are signed off');
select is(public.person_work(pg_temp.who('a1'), pg_temp.who('06')) -> 'missed', '[1]', 'someone''s missed sessions');
select ok(not public.person_work(pg_temp.who('a1'), pg_temp.who('05')) ? 'missed', 'without those that were justified');
select public.sign_off(pg_temp.who('a1'), array[pg_temp.who('05')], false);
select is(pg_temp.record('05'), '1 of 3', 'taken back');
select throws_ok($$ select public.person_work(pg_temp.who('a1'), pg_temp.who('07')) $$, '42501', null, 'a mentor opens nobody else');
select pg_temp.be('03');
select is((select count(*) from jsonb_array_elements(public.my_people(null, pg_temp.who('c2')) -> 'people')), 2::bigint, 'an instructor has their group');
select throws_ok($$ select public.my_people(null, pg_temp.who('c1')) $$, '42501', null, 'not another');
select pg_temp.be('06');
select is(public.team_page(pg_temp.who('d2')) #>> '{people,0,name}', 'Person 5', 'my team, and who is with me');
select is(public.team_page(pg_temp.who('d2')) ->> 'job', 'The alert system', 'and its job');
select pg_temp.be('07');
select throws_ok($$ select public.team_page(pg_temp.who('d2')) $$, '42501', null, 'not another''s');

-- The ways in, and email -----------------------------------------------------------------
select pg_temp.be('02');
select is(public.workshop_manage(pg_temp.who('a1')) #>> '{my_teams,0,job}', 'The alert system', 'a mentor finds their team in Workshop management');
select ok(not public.workshop_manage(pg_temp.who('a1')) ?| array['applications', 'attendance', 'reminders'], 'and nothing they have no power for');
select is(public.my_powers() ->> 'asked', 'true', 'which they reach');
select is(public.email_people(pg_temp.who('a1'), array[pg_temp.who('05'), pg_temp.who('07')], 'Hello', 'Hello') ->> 'people', '1', 'they email their own people only');
select throws_ok($$ select public.email_people(pg_temp.who('a1'), array[pg_temp.who('07')], 'Hello', 'Hello') $$, 'P0002', null, 'and nobody else');
select pg_temp.be('03');
select is(public.people_emails_sent(pg_temp.who('a1')), '[]'::jsonb, 'another one''s emails aren''t theirs to read');
select is(public.workshop_manage(pg_temp.who('a1')) #>> '{my_groups,0,people}', '2', 'an instructor finds their group');
select pg_temp.be('01');
select is(jsonb_array_length(public.people_emails_sent(pg_temp.who('a1'))), 1, 'who edits the workshop sees them all');
select public.order_tasks(pg_temp.who('a1'), array[pg_temp.t('Read it'), pg_temp.t('Blink the LED')]);
select is(public.workshop_tasks(pg_temp.who('a1')) #>> '{tasks,0,title}', 'Read it', 'the order is theirs');
select is(public.workshop_tasks(pg_temp.who('a1')) #>> '{tasks,1,n}', '2', 'and the numbers follow');

-- A team's number starts again in each group, whatever its position says.
reset role;
insert into public.workshop_teams (id, workshop, grp, position) values (pg_temp.who('d3'), pg_temp.who('a1'), pg_temp.who('c2'), 5), (pg_temp.who('d4'), pg_temp.who('a1'), pg_temp.who('c1'), 3);
select is((select string_agg(g.name || ' ' || (app.team_words(t.id) ->> 'n'), ', ' order by g.position, t.position)
  from public.workshop_teams t join public.workshop_groups g on g.id = t.grp where t.workshop = pg_temp.who('a1')),
  'Group A 1, Group B 1, Group B 2', 'each group counts its teams from 1');

select * from finish();
rollback;
