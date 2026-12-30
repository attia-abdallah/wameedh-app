-- pgTAP tests for a file in a field admins fill in (P0.31).
begin;
create extension if not exists pgtap with schema extensions;
select plan(17);

-- 1 the app admin, 2 the person, 3 somebody else.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000185' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '185@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 3) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000185' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.title_holders (person, title) select pg_temp.p(1), id from public.titles where builtin = 'app_admin';
insert into public.admin_fields (key, kind, label, person_sees, position) values
  ('contract185', 'file', '{"en": "Signed form"}', false, 900), ('photo185', 'file', '{"en": "Student card"}', true, 901);
create temp table f185 (k text, id uuid);
grant select on f185 to authenticated;
insert into f185 values
  ('a', public.task_file_add(pg_temp.p(1), '{"drive_id": "185a", "name": "form.pdf", "mime": "application/pdf", "size": 180000}')),
  ('b', public.task_file_add(pg_temp.p(1), '{"drive_id": "185b", "name": "form-2.pdf", "mime": "application/pdf", "size": 190000}')),
  ('c', public.task_file_add(pg_temp.p(3), '{"drive_id": "185c", "name": "other.pdf", "mime": "application/pdf", "size": 1}')),
  ('d', public.task_file_add(pg_temp.p(1), '{"drive_id": "185d", "name": "card.png", "mime": "image/png", "size": 9}'));
create function pg_temp.f(what text) returns uuid language sql as $$ select id from f185 where k = what $$;
create function pg_temp.fill(field text, what text) returns void language sql as $$
  select public.set_admin_answer(pg_temp.p(2), field, coalesce(to_jsonb(pg_temp.f(what)::text), '""'), null) $$;
create function pg_temp.has(field text) returns jsonb language sql as $$
  select x -> 'value' from jsonb_array_elements(public.person_page(pg_temp.p(2)) -> 'admin') x where x ->> 'key' = field $$;

set local role authenticated;
select pg_temp.me(3);
select throws_ok($$select pg_temp.fill('contract185', 'c')$$, '42501', null, 'not without the power');
select pg_temp.me(1);
select throws_ok($$select pg_temp.fill('contract185', 'c')$$, '22023', null, 'nor with a file somebody else sent');
select throws_ok($$select public.set_admin_answer(pg_temp.p(2), 'contract185', '"form.pdf"', null)$$, '22023', null, 'nor with words');
select lives_ok($$select pg_temp.fill('contract185', 'a')$$, 'filled');
select is(pg_temp.has('contract185'), jsonb_build_object('id', pg_temp.f('a'), 'name', 'form.pdf', 'mime', 'application/pdf', 'size', 180000), 'the page has its name and size');
select lives_ok($$select pg_temp.fill('contract185', 'a')$$, 'saved again with the same one');
select lives_ok($$select pg_temp.fill('photo185', 'd')$$, 'another field');
select throws_ok($$select pg_temp.fill('photo185', 'a')$$, '22023', null, 'one file isn''t in two fields');
reset role;
select ok(public.task_file_opens(pg_temp.p(1), pg_temp.f('a')), 'who reads the page opens it');
select ok(not public.task_file_opens(pg_temp.p(2), pg_temp.f('a')), 'the person doesn''t when the field is hidden from them');
select ok(public.task_file_opens(pg_temp.p(2), pg_temp.f('d')), 'and does when they see the field');
select ok(not public.task_file_opens(pg_temp.p(3), pg_temp.f('d')), 'nobody else');
select is(public.task_files_unused(pg_temp.p(1), array[pg_temp.f('a')]), '[]', 'in use: never for the trash');

set local role authenticated;
select pg_temp.fill('contract185', 'b');
reset role;
select is(public.task_files_unused(pg_temp.p(1)), jsonb_build_array(jsonb_build_object('id', pg_temp.f('a'), 'file', '185a')), 'the one before goes to the trash');
set local role authenticated;
select pg_temp.fill('contract185', 'none');
select is(pg_temp.has('contract185'), null, 'emptied');
reset role;
select is(jsonb_array_length(public.task_files_unused(pg_temp.p(1))), 2, 'and its file too');
delete from public.admin_fields where key = 'photo185';
select is(jsonb_array_length(public.task_files_unused(pg_temp.p(1))), 3, 'a field deleted takes its files');
select * from finish();
rollback;
