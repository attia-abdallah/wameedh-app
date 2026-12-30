-- pgTAP tests for what a check page shows (P4.07, P4.08).
begin;
create extension if not exists pgtap with schema extensions;
select plan(38);

-- 1 confirms, 2 only looks, 3 and 4 were accepted, 5 has nothing to do with it, 7 confirms for the whole club.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000169' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '169@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 7) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000169' || lpad(n::text, 2, '0'))::uuid $$;
-- a: the workshop, b: tasks, c: certificates, d and e: files.
create function pg_temp.i(x text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000169' || x)::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, slug, published_at) values
  (pg_temp.i('a1'), 'Embedded 169', 'embedded-169', now()), (pg_temp.i('a2'), 'Other 169', 'other-169', now());
insert into public.workshop_sessions (workshop, position, day, starts, ends, title, files) values
  (pg_temp.i('a1'), 1, '2026-02-01', '14:00', '16:00', 'Blink', '[]'),
  (pg_temp.i('a1'), 2, '2026-02-03', '14:00', '16:00', 'A small project', '[{"link": "https://github.com/wameedh/embedded-systems"}]');
insert into public.workshop_applications (workshop, person, status, answered_at) values
  (pg_temp.i('a1'), pg_temp.p(3), 'accepted', now()), (pg_temp.i('a1'), pg_temp.p(4), 'accepted', now());
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'certificates', pg_temp.i('a1'), true, true), (pg_temp.p(2), 'certificates', pg_temp.i('a1'), true, false),
  (pg_temp.p(7), 'certificates', null, true, true);
-- Whoever holds them all (R46: four powers since 20270129090000).
insert into public.person_powers (person, power, event, can_view, can_edit)
select pp.person, k.key, pp.event, true, true from public.person_powers pp, (values ('certificates_create'), ('certificates_confirm')) k (key)
 where pp.power = 'certificates' and pp.can_edit;
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  (pg_temp.i('d1'), 'drive-169-1', 'main.c', 'text/x-c', 4000, 'workshop_task_file', pg_temp.p(3)),
  (pg_temp.i('d2'), 'drive-169-2', 'demo.jpg', 'image/jpeg', 9000, 'workshop_task_file', pg_temp.p(3)),
  (pg_temp.i('d3'), 'drive-169-3', 'blink.c', 'text/x-c', 1000, 'workshop_task_file', pg_temp.p(3)),
  (pg_temp.i('d4'), 'drive-169-4', 'draft.c', 'text/x-c', 1000, 'workshop_task_file', pg_temp.p(3));
insert into public.workshop_tasks (id, workshop, position, title) values
  (pg_temp.i('b1'), pg_temp.i('a1'), 1, 'Blink'), (pg_temp.i('b2'), pg_temp.i('a1'), 2, 'Final project');
insert into public.task_work (task, person, people, files, draft_files, handed_at) values
  (pg_temp.i('b1'), pg_temp.p(3), array[pg_temp.p(3)], jsonb_build_array(jsonb_build_object('file', pg_temp.i('d3'))), '[]', now()),
  (pg_temp.i('b2'), pg_temp.p(3), array[pg_temp.p(3)], jsonb_build_array(jsonb_build_object('file', pg_temp.i('d1')),
     jsonb_build_object('file', pg_temp.i('d2')), '{"link": "https://github.com/amina-bk/alert-system"}'::jsonb),
     jsonb_build_array(jsonb_build_object('file', pg_temp.i('d4'))), now());
insert into public.certificates (id, code, workshop, person, side, role, name, about, month, state, given)
select pg_temp.i(v.i), v.code, v.w, v.p, v.side, 'attendee', v.name, 'Embedded 169', '2026-02-01', v.state,
       jsonb_build_object('name', v.name, 'about', 'Embedded 169', 'month', '2026-02')
  from (values ('c1', 'W-2026-9691', pg_temp.i('a1'), pg_temp.p(3), 'attendee', 'Guest 3', 'confirmed'),
               ('c2', 'W-2026-9692', pg_temp.i('a1'), pg_temp.p(4), 'attendee', 'Guest 4', 'confirmed'),
               ('c3', 'W-2026-9693', pg_temp.i('a1'), pg_temp.p(5), 'organiser', 'Guest 5', 'confirmed'),
               ('c4', 'W-2026-9694', null::uuid, pg_temp.p(3), 'attendee', 'Guest 3', 'confirmed')) v (i, code, w, p, side, name, state);
create function pg_temp.page(code text) returns jsonb language sql as $$ select public.check_certificate(code) -> 'page' $$;
create function pg_temp.names(code text) returns jsonb language sql as $$
  select jsonb_path_query_array(pg_temp.page(code), '$.project.files[*].name') $$;
create function pg_temp.whole(more jsonb) returns jsonb language sql as $$
  select '{"covered": true, "repo": true, "text": "Everyone''s project", "hand_ins": true, "repos": true}'::jsonb || more $$;

set local role anon;
select is(pg_temp.page('W-2026-9691'), null, 'nothing more is shown until somebody says so');
select throws_ok($$select public.save_check_page(pg_temp.i('a1'), '{}')$$, '42501', null, 'signed out changes nothing');

set local role authenticated;
select pg_temp.me(5);
select throws_ok($$select public.check_page_setup(pg_temp.i('a1'))$$, '42501', null, 'it needs the certificates power');
select throws_ok($$select public.save_check_page(pg_temp.i('a1'), '{}')$$, '42501', null, 'to save as well');
select pg_temp.me(2);
select is(public.check_page_setup(pg_temp.i('a1')) -> 'may_edit', 'false'::jsonb, 'looking is allowed');
select throws_ok($$select public.save_check_page(pg_temp.i('a1'), '{}')$$, '42501', null, 'but not saving');
select throws_ok($$select public.save_certificate_check(pg_temp.i('c1'), '{}')$$, '42501', null, 'nor one person''s');
select pg_temp.me(1);
select throws_ok($$select public.check_page_setup(pg_temp.i('a2'))$$, '42501', null, 'a power for one workshop is not for another');
select is(public.check_page_setup(pg_temp.i('a1')) -> 'covered', '["Blink", "A small project"]'::jsonb, 'what it covered is its sessions');
select is(jsonb_path_query_array(public.check_page_setup(certificate => pg_temp.i('c1')), '$.one.sent[*].name'),
  '["blink.c", "main.c", "demo.jpg"]'::jsonb, 'one person''s hand-ins to pick from, not what they are still putting together');
select is(jsonb_path_query_array(public.check_page_setup(pg_temp.i('a1')), '$.tasks[*] ? (@.project == true).title'), '["Final project"]'::jsonb,
  'the last task is the project');

select lives_ok($$select public.save_check_page(pg_temp.i('a1'), pg_temp.whole(jsonb_build_object('tasks', jsonb_build_array(pg_temp.i('b1')))))$$, 'saved for everyone');
set local role anon;
select is(pg_temp.page('W-2026-9691') - 'project' - 'tasks',
  '{"covered": ["Blink", "A small project"], "repo": "https://github.com/wameedh/embedded-systems"}'::jsonb, 'the workshop''s part');
select is(pg_temp.page('W-2026-9691') #>> '{project,text}', 'Everyone''s project', 'the text for everyone');
select is(pg_temp.page('W-2026-9691') #>> '{project,repo}', 'https://github.com/amina-bk/alert-system', 'the repository they gave');
select is(pg_temp.names('W-2026-9691'), '["main.c", "demo.jpg"]'::jsonb, 'their hand-in for the project');
select is(jsonb_path_query_array(pg_temp.page('W-2026-9691'), '$.tasks[*].files[*].name'), '["blink.c"]'::jsonb, 'and the task that was chosen');
select ok(pg_temp.page('W-2026-9691')::text !~ 'draft|drive-169|example\.com', 'never a draft, a place on the Drive or an email');
select is(pg_temp.page('W-2026-9692') -> 'project', '{"text": "Everyone''s project"}'::jsonb, 'who handed in nothing has only the text');
select is(pg_temp.page('W-2026-9693') -> 'project', null, 'an organiser has no project');
select is(pg_temp.page('W-2026-9694'), null, 'one for no event follows no workshop');

set local role authenticated;
select lives_ok($$select public.save_certificate_check(pg_temp.i('c1'), jsonb_build_object('text', 'Room thermometer', 'repo', '',
  'picked', jsonb_build_array(pg_temp.i('d2'), pg_temp.i('d4'), pg_temp.i('d9'))))$$, 'one person''s own');
select is(pg_temp.page('W-2026-9691') #>> '{project,text}', 'Room thermometer', 'has its own text');
select is(pg_temp.names('W-2026-9691'), '["demo.jpg"]'::jsonb, 'only what was picked, and never what they did not hand in');
select is(pg_temp.page('W-2026-9691') #> '{project,repo}', null, 'an empty part is hidden');
select is(pg_temp.page('W-2026-9691') -> 'covered', '["Blink", "A small project"]'::jsonb, 'the workshop''s part stays');
select throws_ok($$select public.save_certificate_check(pg_temp.i('c1'), '{"repo": "https://example.com/a/b"}')$$, '22023', null, 'a repository is on GitHub');
select throws_ok($$select public.save_certificate_check(pg_temp.i('c1'), jsonb_build_object('files', jsonb_build_array(jsonb_build_object('file', pg_temp.i('d1')))))$$,
  '22023', null, 'a file added is one sent for it');
select throws_ok($$select public.save_certificate_check(pg_temp.i('c4'), '{}')$$, '42501', null, 'one for no event needs the power for the whole club');

-- The server's: which files anyone may open.
reset role;
set local role service_role;
select is(public.check_page_file_opens('w-2026-9691', pg_temp.i('d2')) ->> 'file', 'drive-169-2', 'a file the page shows opens');
select is(public.check_page_file_opens('W-2026-9691', pg_temp.i('d1')), null, 'one it does not show stays closed');
select is(public.check_page_file_opens('W-2026-9692', pg_temp.i('d2')), null, 'nor through somebody else''s');
select is(public.check_page_file_place(pg_temp.p(2), pg_temp.i('a1')), null, 'who only looks sends nothing');
select is(public.check_page_file_place(pg_temp.p(1), pg_temp.i('a1')) ->> 'name', 'Embedded 169', 'who edits does');
create temporary table readme on commit drop as
  select public.check_page_file_add(pg_temp.p(1), pg_temp.i('a1'), '{"drive_id": "drive-169-9", "name": "README.pdf", "mime": "application/pdf", "size": 500}') as id;
select is(jsonb_array_length(public.check_page_files_unused(pg_temp.p(1), pg_temp.i('a1'), array[(select id from readme)])), 1, 'a file no page has can go');
grant select on readme to authenticated;
set local role authenticated;
select public.save_check_page(pg_temp.i('a1'), pg_temp.whole(jsonb_build_object('files', jsonb_build_array(jsonb_build_object('file', (select id from readme))))));
select is(pg_temp.names('W-2026-9692'), '["README.pdf"]'::jsonb, 'a file for everyone');
reset role;
set local role service_role;
select is(public.check_page_files_unused(pg_temp.p(1), pg_temp.i('a1'), array[(select id from readme)]), '[]'::jsonb, 'then it stays');
reset role;
update public.certificates set state = 'withdrawn' where id = pg_temp.i('c1');
set local role service_role;
select is(public.check_page_file_opens('W-2026-9691', pg_temp.i('d2')), null, 'a withdrawn one opens nothing');
reset role;
select * from finish();
rollback;
