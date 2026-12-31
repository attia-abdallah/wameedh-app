-- pgTAP tests for a file and several choices as profile answers (P0.13, P0.19, P0.41).
begin;
create extension if not exists pgtap with schema extensions;
select plan(20);

-- 1 the app admin, 2 the person, 3 somebody else.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000191' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '191@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 3) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000191' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.title_holders (person, title) select pg_temp.p(1), id from public.titles where builtin = 'app_admin';
insert into public.profile_questions (key, kind, label, options, locks, position) values
  ('cv191', 'file', '{"en": "Your CV"}', null, false, 900),
  ('card191', 'file', '{"en": "Student card"}', null, true, 901),
  ('likes191', 'multi_choice', '{"en": "What do you like?"}', '[{"value": "pcb", "en": "PCB"}, {"value": "code", "en": "Code"}]', false, 902);
create temp table f191 (k text, id uuid);
grant select on f191 to authenticated;
insert into f191 select x.k, public.task_file_add(pg_temp.p(x.who), jsonb_build_object('drive_id', '191' || x.k, 'name', x.k || '.pdf', 'mime', 'application/pdf', 'size', 180000))
  from (values ('a', 2), ('b', 2), ('c', 3), ('d', 2), ('e', 2)) x (k, who);
create function pg_temp.f(what text) returns uuid language sql as $$ select id from f191 where k = what $$;
create function pg_temp.says(q text, v jsonb) returns text language sql as $$ select public.save_profile(jsonb_build_object(q, v)) ->> 'status' $$;
create function pg_temp.has(q text) returns jsonb language sql as $$
  select a.value from public.profile_answers a join public.profile_questions x on x.id = a.question where x.key = q $$;

set local role authenticated;
select pg_temp.me(2);
select throws_ok($$select pg_temp.says('cv191', to_jsonb(pg_temp.f('c')::text))$$, '22023', null, 'not a file somebody else sent');
select throws_ok($$select pg_temp.says('cv191', '"cv.pdf"')$$, '22023', null, 'nor words');
select is(pg_temp.says('cv191', to_jsonb(pg_temp.f('a')::text)), 'ok', 'answered with a file');
select is(pg_temp.has('cv191'), jsonb_build_object('id', pg_temp.f('a'), 'name', 'a.pdf', 'mime', 'application/pdf', 'size', 180000), 'the answer has its name and size');
select is(pg_temp.says('cv191', to_jsonb(pg_temp.f('a')::text)), 'ok', 'saved again with the same one');
select throws_ok($$select pg_temp.says('card191', to_jsonb(pg_temp.f('a')::text))$$, '22023', null, 'one file isn''t two answers');
select is(pg_temp.says('likes191', '["pcb", "code"]'), 'ok', 'several choices');
select is(pg_temp.has('likes191'), '["pcb", "code"]', 'kept as they are');
do $$ begin perform pg_temp.says('likes191', '[]'); end $$;
select is(pg_temp.has('likes191'), null, 'none ticked: no answer');
reset role;
select ok(public.task_file_opens(pg_temp.p(2), pg_temp.f('a')), 'the person opens it');
select ok(public.task_file_opens(pg_temp.p(1), pg_temp.f('a')), 'and who reads the people''s pages');
select ok(not public.task_file_opens(pg_temp.p(3), pg_temp.f('a')), 'nobody else');
select is(public.task_files_unused(pg_temp.p(2), array[pg_temp.f('a')]), '[]', 'in use: never for the trash');

set local role authenticated;
do $$ begin perform pg_temp.says('cv191', to_jsonb(pg_temp.f('b')::text)); end $$;
reset role;
select is(public.task_files_unused(pg_temp.p(2)), jsonb_build_array(jsonb_build_object('id', pg_temp.f('a'), 'file', '191a')), 'the one before goes to the trash');
set local role authenticated;
select is(pg_temp.says('card191', to_jsonb(pg_temp.f('d')::text)), 'ok', 'one that locks');
select is(pg_temp.says('card191', to_jsonb(pg_temp.f('e')::text)), 'locked', 'doesn''t change');
reset role;
select ok(public.task_file_opens(pg_temp.p(2), pg_temp.f('d')) and not exists (select 1 from public.task_files where file = pg_temp.f('d') and dropped),
          'and its file stays');
set local role authenticated;
do $$ begin perform pg_temp.says('cv191', '""'); end $$;
select is(pg_temp.has('cv191'), null, 'taken off');
reset role;
select is(jsonb_array_length(public.task_files_unused(pg_temp.p(2))), 2, 'and its file goes too');
delete from public.profile_questions where key = 'card191';
select is(jsonb_array_length(public.task_files_unused(pg_temp.p(2))), 3, 'a question deleted takes its files');
select * from finish();
rollback;
