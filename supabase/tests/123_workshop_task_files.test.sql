-- pgTAP tests: the files of tasks, teams' jobs and hand-ins (P3.02, P3.04).
begin;
create extension if not exists pgtap with schema extensions;

select plan(36);

-- 01 made the workshop, 02 mentors team 1, 03 teaches group B; 04 and 05 are team 1 (group A),
-- 06 is team 2 (group B), 07 is in neither, 08 was accepted and not told, 09 is nobody.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000123' || lpad(i::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'p' || i || '.123@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || i)
from generate_series(1, 9) i;
create function pg_temp.who(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000123' || n)::uuid $$;
create function pg_temp.be(n text) returns text language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', pg_temp.who(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, created_by, published_at) values
  (pg_temp.who('a1'), 'Embedded 123', pg_temp.who('01'), now()), (pg_temp.who('a2'), 'Other 123', pg_temp.who('01'), now());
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

create function pg_temp.f(d text) returns uuid language sql stable security definer as
$$ select f.id from public.files f where f.drive_id = d $$;
create function pg_temp.sends(p text, d text, task text default null) returns uuid language sql volatile as
$$ select public.workshop_task_file_add(pg_temp.who(p), pg_temp.who('a1'), pg_temp.t(task), jsonb_build_object('drive_id', d, 'name', d || '.pdf', 'mime', 'application/pdf', 'size', 5)) $$;
create function pg_temp.opens(p text, d text) returns text language sql stable as
$$ select public.workshop_task_file_opens(pg_temp.who(p), pg_temp.f(d)) ->> 'file' $$;
create function pg_temp.it(d text) returns jsonb language sql stable as $$ select jsonb_build_array(jsonb_build_object('file', pg_temp.f(d))) $$;

set local role service_role;
select throws_ok('select * from public.workshop_task_files', '42501', null, 'the server reads the table only through its functions');
select ok(pg_temp.sends('01', 'sheet123') is not null and pg_temp.sends('02', 'job123') is not null, 'who makes tasks sends their files');
select is(pg_temp.sends('04', 'no123'), null, 'who takes part doesn''t');
set local role authenticated;
select throws_ok($$ select public.workshop_task_file_opens(null, null) $$, '42501', null, 'the app can''t ask as the server');
select throws_ok($$ select public.workshop_task_delete(null, null) $$, '42501', null, 'nor delete as it');
select pg_temp.be('01');
select pg_temp.make('Everyone', jsonb_build_object('files', pg_temp.it('sheet123')));
select pg_temp.make('Group B', jsonb_build_object('scope', 'groups', 'to', jsonb_build_array(pg_temp.who('c2'))));
select is(public.workshop_task_page(pg_temp.t('Everyone')) #>> '{files,0,name}', 'sheet123.pdf', 'a file has its name');
select throws_ok($$ select pg_temp.make('x', jsonb_build_object('files', '[{"file":"00000000-0000-7000-8000-0000001239ff"}]'::jsonb)) $$, '22023', null, 'one that wasn''t sent isn''t attached');
select pg_temp.be('02');
select pg_temp.make('Sensor', jsonb_build_object('scope', 'teams', 'to', jsonb_build_array(pg_temp.who('d1'))));
select public.save_team_job(pg_temp.who('d1'), 'Alerts', '[]', pg_temp.it('job123'));

set local role service_role;
select is(pg_temp.opens('07', 'sheet123'), 'sheet123', 'who has the task opens its file');
select is(pg_temp.opens('08', 'sheet123'), null, 'not who doesn''t know yet');
select is(pg_temp.opens('09', 'sheet123'), null, 'nor anybody else');
select is(pg_temp.opens('05', 'job123'), 'job123', 'a team opens its job''s');
select is(pg_temp.opens('06', 'job123'), null, 'another doesn''t');

select is(public.workshop_task_file_place(pg_temp.who('04'), pg_temp.who('a1'), pg_temp.t('Everyone')) ->> 'title', 'Everyone', 'work goes with its task');
select is(public.workshop_task_file_place(pg_temp.who('04'), pg_temp.who('a1'), pg_temp.t('Group B')), null, 'to a task of theirs');
select ok(pg_temp.sends('04', 'mine123', 'Everyone') is not null, 'they send a file');
select ok(pg_temp.sends('04', 'both123', 'Sensor') is not null, 'and one for the team');
select ok(pg_temp.sends('06', 'other123', 'Everyone') is not null, 'another does too');
set local role authenticated;
select pg_temp.be('04');
select throws_ok($$ select public.change_work(pg_temp.t('Everyone'), pg_temp.it('other123')) $$, '22023', null, 'nobody hands in someone else''s file');
select throws_ok($$ select public.change_work(pg_temp.t('Everyone'), pg_temp.it('both123')) $$, '22023', null, 'nor one of another task');
select public.change_work(pg_temp.t('Everyone'), pg_temp.it('mine123'));
select public.change_work(pg_temp.t('Sensor'), pg_temp.it('both123'));
set local role service_role;
select is(pg_temp.opens('02', 'both123'), null, 'a draft isn''t the mentor''s yet');
select is(pg_temp.opens('05', 'both123'), 'both123', 'it is the team''s');
select is(public.workshop_task_files_unused(pg_temp.who('04'), pg_temp.who('a1'), array[pg_temp.f('mine123'), pg_temp.f('other123')]), '[]'::jsonb, 'what is used, or someone else''s, isn''t thrown away');
set local role authenticated;
select public.hand_in(pg_temp.t('Everyone'));
select public.hand_in(pg_temp.t('Sensor'));
set local role service_role;
select is(pg_temp.opens('02', 'both123'), 'both123', 'handed in, the mentor opens it');
select is(pg_temp.opens('02', 'mine123'), 'mine123', 'and what their people did for everyone''s task');
select is(pg_temp.opens('03', 'mine123'), null, 'an instructor of another group doesn''t');
select is(pg_temp.opens('05', 'mine123'), null, 'nor a friend');
select is(pg_temp.sends('04', 'late123', 'Everyone'), null, 'after that nothing more is sent');

select is(public.workshop_task_files_unused(pg_temp.who('09'), pg_temp.who('a1')), null, 'nobody else throws anything away');
select is(public.workshop_task_files_unused(pg_temp.who('06'), pg_temp.who('a1'), array[pg_temp.f('other123')]) #>> '{0,file}', 'other123', 'one never kept goes to the trash');
select public.workshop_task_files_unused(pg_temp.who('06'), pg_temp.who('a1'), array[pg_temp.f('other123')], true);
select is(pg_temp.f('other123'), null, 'and is forgotten');
select is(public.workshop_task_delete(pg_temp.who('02'), pg_temp.t('Everyone')), null, 'a mentor doesn''t delete everyone''s task');
select is((select string_agg(x ->> 'file', ' ' order by x ->> 'file') from jsonb_array_elements(public.workshop_delete(pg_temp.who('01'), pg_temp.who('a1'), false)) x),
  'both123 job123 mine123 sheet123', 'deleting the workshop takes them all');
select is((select string_agg(x ->> 'file', ' ' order by x ->> 'file') from jsonb_array_elements(public.workshop_task_delete(pg_temp.who('01'), pg_temp.t('Everyone'))) x),
  'mine123 sheet123', 'deleting a task takes its files and what was handed in');
select lives_ok($$ select public.workshop_task_delete(pg_temp.who('01'), pg_temp.t('Everyone'), true) $$, 'then the task');
select is(pg_temp.f('mine123'), null, 'and its files');
reset role;
select is((select count(*) from public.task_work k where k.task = pg_temp.t('Everyone')), 0::bigint, 'and the hand-ins');

select * from finish();
rollback;
