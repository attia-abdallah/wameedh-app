-- pgTAP tests: the project space, its tasks and its team (P6.19), 31 Dec.
begin;
create extension if not exists pgtap with schema extensions;
select plan(64);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000198' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'head198'), ('02', 'mentor198'), ('03', 'omar198'), ('04', 'meriem198'), ('05', 'viewer198'), ('06', 'outsider198')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000019801', 'projects', true, true), ('00000000-0000-7000-8000-000000019805', 'projects', true, false);

create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000198' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000198%s", "role": "authenticated"}', n), true) $$;
create function pg_temp.told(n text, what text) returns bigint language sql security definer as $$
  select count(*) from public.inbox_notes i where i.person = pg_temp.id(n) and i.kind = 'project' and i.data ->> 'what' = told.what $$;
create function pg_temp.task(title text) returns uuid language sql security definer as $$
  select t.id from public.project_tasks t where t.title = task.title and t.project = pg_temp.id('a1') $$;
create function pg_temp.titles() returns text language sql as $$
  select string_agg(x.v ->> 'title', ', ' order by x.n) from jsonb_array_elements(public.project_space(pg_temp.id('a1')) -> 'tasks') with ordinality x (v, n) $$;
create function pg_temp.state(title text) returns text language sql as $$
  select x ->> 'state' from jsonb_array_elements(public.project_space(pg_temp.id('a1')) -> 'tasks') x where x ->> 'title' = state.title $$;
create function pg_temp.next() returns text language sql as $$
  select x #>> '{next,title}' from jsonb_array_elements(public.projects_home() -> 'projects') x where x ->> 'id' = pg_temp.id('a1')::text $$;
grant execute on all functions in schema pg_temp to authenticated, anon, service_role;

set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.save_project(jsonb_build_object('id', pg_temp.id('a1'), 'name', 'Greenhouse 198', 'places', 2, 'mentor', pg_temp.id('02'),
  'audience', '{"see": {"mode": "members", "groups": []}, "apply": {"mode": "same", "groups": []}}'::jsonb)) $$, 'a project');
select lives_ok($$ select public.save_project(jsonb_build_object('id', pg_temp.id('a2'), 'name', 'Printer 198',
  'audience', '{"see": {"mode": "members", "groups": []}, "apply": {"mode": "same", "groups": []}}'::jsonb)) $$, 'and another');

-- Its team
select pg_temp.as_who('02');
select lives_ok($$ select public.project_mate(pg_temp.id('a1'), pg_temp.id('03'), 'Firmware') $$, 'the mentor adds somebody');
select is(pg_temp.told('03', 'added'), 1::bigint, 'who is told');
select lives_ok($$ select public.project_mate(pg_temp.id('a1'), pg_temp.id('04')) $$, 'and another');
select throws_ok($$ select public.project_mate(pg_temp.id('a1'), pg_temp.id('06')) $$, '23505', null, 'nobody over the places');
select throws_ok($$ select public.project_mate(pg_temp.id('a2'), pg_temp.id('06')) $$, '42501', null, 'nor to a project they don''t mentor');
select throws_ok($$ select public.project_mate(pg_temp.id('a1'), pg_temp.id('02')) $$, '23505', null, 'the mentor isn''t one of the team');
select lives_ok($$ select public.project_mate(pg_temp.id('a1'), pg_temp.id('04'), 'Sensors') $$, 'the part is written after');
select is(public.project_space(pg_temp.id('a1')) #>> '{team,1,part}', 'Sensors', 'and shows');
select pg_temp.as_who('01');
select throws_ok($$ select public.project_mate(pg_temp.id('a2'), pg_temp.id('03')) $$, '23505', null, 'one project at a time');

-- Who is inside
select pg_temp.as_who('06');
select throws_ok($$ select public.project_space(pg_temp.id('a1')) $$, 'P0002', null, 'nobody else gets in');
select pg_temp.as_who('05');
select ok(not (public.project_space(pg_temp.id('a1')) ? 'runs'), 'who sees every project reads it');
select pg_temp.as_who('03');
select ok((public.project_space(pg_temp.id('a1')) ->> 'inside')::boolean, 'the team is inside');

-- Tasks
select throws_ok($$ select public.save_project_task(pg_temp.id('a1'), '{"title": "Mine"}') $$, '42501', null, 'the mentor makes the tasks');
select pg_temp.as_who('02');
select throws_ok($$ select public.save_project_task(pg_temp.id('a1'), '{"title": " "}') $$, '22023', null, 'a title is needed');
select throws_ok($$ select public.save_project_task(pg_temp.id('a1'), jsonb_build_object('title', 'x', 'to', jsonb_build_array(pg_temp.id('06')))) $$, '22023', null, 'for people of the project');
select throws_ok($$ select public.save_project_task(pg_temp.id('a1'), jsonb_build_object('title', 'x', 'files', jsonb_build_array(jsonb_build_object('file', pg_temp.id('06'))))) $$, '22023', null, 'with files sent for it');
select lives_ok($$ select public.save_project_task(pg_temp.id('a1'), '{"title": "Choose the sensors"}') $$, 'for everyone');
select lives_ok($$ select public.save_project_task(pg_temp.id('a1'), jsonb_build_object('title', 'Wire the sensor', 'due', '2099-12-13T23:59', 'to', jsonb_build_array(pg_temp.id('03')))) $$, 'for one');
select is(pg_temp.told('03', 'task'), 2::bigint, 'a note for each task');
select is(pg_temp.told('04', 'task'), 1::bigint, 'only for who it is for');
select is(pg_temp.titles(), 'Wire the sensor, Choose the sensors', 'the soonest first');
select is(pg_temp.next(), 'Wire the sensor', 'what comes next, for its mentor');
select pg_temp.as_who('04');
select is(pg_temp.next(), 'Choose the sensors', 'and for somebody, theirs');
select ok(not (public.project_task_page(pg_temp.task('Wire the sensor')) ? 'may'), 'another''s task is only read');
select throws_ok($$ select public.change_project_work(pg_temp.task('Wire the sensor'), note => 'Hello') $$, '42501', null, 'and not filled');

-- Handing in
select throws_ok($$ select public.hand_in_project_task(pg_temp.task('Choose the sensors')) $$, '22023', null, 'nothing to hand in yet');
select throws_ok($$ select public.change_project_work(pg_temp.task('Choose the sensors'), jsonb_build_array(jsonb_build_object('file', pg_temp.id('06')))) $$, '22023', null, 'not a file sent for it');
select is(public.change_project_work(pg_temp.task('Choose the sensors'), '[{"link": "https://example.com/a", "name": "a"}]') #>> '{draft,files,0,link}', 'https://example.com/a', 'a link is added');
select pg_temp.as_who('03');
select is(public.change_project_work(pg_temp.task('Choose the sensors'), note => 'Two of them') #>> '{draft,files,0,link}', 'https://example.com/a', 'the other sees it, and adds a note');
select pg_temp.as_who('02');
select ok(not (public.project_task_page(pg_temp.task('Choose the sensors')) ? 'draft'), 'the mentor doesn''t, before it is handed in');
select throws_ok($$ select public.check_project_task(pg_temp.task('Choose the sensors'), true) $$, '55000', null, 'nothing to check');
select pg_temp.as_who('03');
select is(public.hand_in_project_task(pg_temp.task('Choose the sensors')) ->> 'state', 'handed', 'handed in');
select throws_ok($$ select public.hand_in_project_task(pg_temp.task('Choose the sensors')) $$, '55000', null, 'once');
select is(pg_temp.told('02', 'handed'), 1::bigint, 'the mentor is told');
select throws_ok($$ select public.check_project_task(pg_temp.task('Choose the sensors'), true) $$, '42501', null, 'the team doesn''t check');

select pg_temp.as_who('02');
select is(public.project_task_page(pg_temp.task('Choose the sensors')) #>> '{work,note}', 'Two of them', 'the work is read');
select lives_ok($$ select public.check_project_task(pg_temp.task('Choose the sensors'), false, 'Add the prices') $$, 'opened again');
select is(pg_temp.told('04', 'reopened') + pg_temp.told('03', 'reopened'), 2::bigint, 'everyone it is for is told');
select pg_temp.as_who('04');
select is(public.project_task_page(pg_temp.task('Choose the sensors')) #>> '{draft,note}', 'Two of them', 'what was handed in comes back');
select is(public.project_task_page(pg_temp.task('Choose the sensors')) #>> '{work,comment}', 'Add the prices', 'with what is missing');
select is(public.hand_in_project_task(pg_temp.task('Choose the sensors')) ->> 'state', 'handed', 'handed in again');
select pg_temp.as_who('02');
select lives_ok($$ select public.check_project_task(pg_temp.task('Choose the sensors'), true, 'Good') $$, 'validated');
select is(pg_temp.state('Choose the sensors'), 'done', 'and it says so');
select is(pg_temp.told('03', 'validated'), 1::bigint, 'they are told');

-- Files: the server asks
reset role;
select set_config('request.jwt.claims', '', true);
set local role service_role;
select is(public.project_task_file_place(pg_temp.id('02'), pg_temp.id('a1')) ->> 'name', 'Greenhouse 198', 'the mentor sends a task''s file');
select is(public.project_task_file_place(pg_temp.id('03'), pg_temp.id('a1')), null, 'the team doesn''t');
select is(public.project_task_file_place(pg_temp.id('03'), pg_temp.id('a1'), pg_temp.task('Wire the sensor')) ->> 'title', 'Wire the sensor', 'but its work');
select is(public.project_task_file_place(pg_temp.id('04'), pg_temp.id('a1'), pg_temp.task('Wire the sensor')), null, 'for a task of theirs');
select isnt(public.project_task_file_add(pg_temp.id('03'), pg_temp.id('a1'), pg_temp.task('Wire the sensor'), '{"drive_id": "d198", "name": "a.pdf", "mime": "application/pdf", "size": 5}'), null, 'recorded');
reset role;
create temp table sent as select f.id from public.files f where f.drive_id = 'd198';
grant select on sent to authenticated, service_role;
set local role authenticated;
select pg_temp.as_who('03');
select is(jsonb_array_length(public.change_project_work(pg_temp.task('Wire the sensor'), (select jsonb_build_array(jsonb_build_object('file', id)) from sent)) #> '{draft,files}'), 1, 'in the work');
reset role;
set local role service_role;
select is(public.project_task_file_opens(pg_temp.id('02'), (select id from sent)), null, 'not the mentor''s to open yet');
select is(public.project_task_files_unused(pg_temp.id('03'), pg_temp.id('a1'), array[(select id from sent)]), '[]'::jsonb, 'nor to throw away while it is there');
reset role;
set local role authenticated;
select pg_temp.as_who('03');
select is(public.hand_in_project_task(pg_temp.task('Wire the sensor')) ->> 'state', 'handed', 'handed in with it');
reset role;
set local role service_role;
select is(public.project_task_file_opens(pg_temp.id('02'), (select id from sent)) ->> 'file', 'd198', 'then it opens');
select is(public.project_task_file_opens(pg_temp.id('06'), (select id from sent)), null, 'for nobody outside');
select is(public.project_task_delete(pg_temp.id('03'), pg_temp.task('Wire the sensor')), null, 'the team doesn''t delete');
select is(public.project_task_delete(pg_temp.id('02'), pg_temp.task('Wire the sensor')) #>> '{0,file}', 'd198', 'its files first');
select is(public.project_task_delete(pg_temp.id('02'), pg_temp.task('Wire the sensor'), true), '[]'::jsonb, 'then the task');
reset role;

-- Leaving
set local role authenticated;
select pg_temp.as_who('03');
select lives_ok($$ select public.leave_project(pg_temp.id('a1')) $$, 'somebody leaves');
select is(pg_temp.told('02', 'left'), 1::bigint, 'the mentor is told');
select pg_temp.as_who('02');
select lives_ok($$ select public.project_mate_off(pg_temp.id('a1'), pg_temp.id('04')) $$, 'and takes somebody off');
select pg_temp.as_who('04');
select throws_ok($$ select public.project_space(pg_temp.id('a1')) $$, 'P0002', null, 'who isn''t inside any more');
select * from finish();
rollback;
