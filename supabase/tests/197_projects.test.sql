-- pgTAP tests: projects, their teams and who asks to join (P6.06 to P6.08), 31 Dec.
begin;
create extension if not exists pgtap with schema extensions;
select plan(52);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000197' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'head197'), ('02', 'mentor197'), ('03', 'member197'), ('04', 'second197'), ('05', 'viewer197'), ('06', 'outsider197')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000019701', 'projects', true, true),
  ('00000000-0000-7000-8000-000000019705', 'projects', true, false);
insert into public.title_holders (person, title)
select ('00000000-0000-7000-8000-0000000197' || n)::uuid, t.id from public.titles t, (values ('02'), ('03'), ('04')) v (n) where t.builtin = 'member'
on conflict do nothing;
delete from public.title_holders h using public.titles t where t.id = h.title and t.builtin = 'member' and h.person = '00000000-0000-7000-8000-000000019706';

create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000197%s", "role": "authenticated"}', n), true) $$;
create function pg_temp.pid(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000197a' || n)::uuid $$;
create function pg_temp.entry(n text, name text, more jsonb default '{}') returns jsonb language sql as $$
  select jsonb_build_object('id', pg_temp.pid(n), 'name', name, 'objective', '[{"k": "p", "c": [{"t": "Water "}, {"t": "the garden", "b": true}]}, {"k": "ul", "items": [[{"t": "by itself"}]]}]'::jsonb,
    'looking', 'Embedded C, mechanics', 'places', 1, 'mentor', '00000000-0000-7000-8000-000000019702',
    'audience', '{"see": {"mode": "members", "groups": []}, "apply": {"mode": "same", "groups": []}}'::jsonb) || more $$;
create function pg_temp.names() returns text language sql as $$
  select coalesce(string_agg(c ->> 'name', ', '), '') from jsonb_array_elements(public.projects_home() -> 'projects') c where c ->> 'name' like '%197' $$;
create function pg_temp.request(n text) returns uuid language sql as $$
  select (r ->> 'id')::uuid from jsonb_array_elements(public.project_requests()) r
   where r #>> '{person,id}' = '00000000-0000-7000-8000-0000000197' || n and r ->> 'status' = 'waiting' limit 1 $$;
create function pg_temp.told(n text, what text) returns bigint language sql security definer as $$
  select count(*) from public.inbox_notes i where i.person = ('00000000-0000-7000-8000-0000000197' || n)::uuid and i.kind = 'project' and i.data ->> 'what' = told.what $$;
grant execute on all functions in schema pg_temp to authenticated, anon;

set local role authenticated;
select pg_temp.as_who('03');
select throws_ok($$ select public.save_project(pg_temp.entry('1', 'Garden 197')) $$, '42501', null, 'making one needs the power');
select pg_temp.as_who('05');
select throws_ok($$ select public.save_project(pg_temp.entry('1', 'Garden 197')) $$, '42501', null, 'to edit, not only to see');

select pg_temp.as_who('01');
select throws_ok($$ select public.save_project(pg_temp.entry('1', '  ')) $$, '22023', null, 'a name is needed');
select throws_ok($$ select public.save_project(pg_temp.entry('1', 'X', '{"places": 0}')) $$, '22023', null, 'not zero places');
select throws_ok($$ select public.save_project(pg_temp.entry('1', 'X', '{"objective": [{"nope": 1}]}')) $$, '22023', null, 'a text the app knows');
select lives_ok($$ select public.save_project(pg_temp.entry('1', 'Garden 197')) $$, 'made');
select lives_ok($$ select public.save_project(pg_temp.entry('1', 'Garden 197')) $$, 'asked twice, made once');
select lives_ok($$ select public.save_project(jsonb_build_object('id', pg_temp.pid('2'), 'name', 'Printer 197', 'shown', false,
  'audience', '{"see": {"mode": "anyone", "groups": []}, "apply": {"mode": "members", "groups": []}}'::jsonb)) $$, 'only a name is needed');
select is(pg_temp.names(), 'Garden 197, Printer 197', 'the head sees the hidden one');
select is(pg_temp.told('02', 'mentor'), 1::bigint, 'the mentor is told, once');

select pg_temp.as_who('05');
select is(pg_temp.names(), 'Garden 197, Printer 197', 'and so does who may see them all');
select ok(not (public.projects_home() ? 'edits'), 'without changing them');

select pg_temp.as_who('03');
select is(pg_temp.names(), 'Garden 197', 'a member sees what is shown');
select throws_ok($$ select public.project_page(pg_temp.pid('2')) $$, 'P0002', null, 'a hidden one isn''t there');
select is(public.project_page(pg_temp.pid('1')) ->> 'about', 'Water the garden by itself', 'its words for the list');
select ok((public.project_page(pg_temp.pid('1')) ->> 'can_ask')::boolean, 'open to them');
select ok(not (public.project_page(pg_temp.pid('1')) ? 'audience'), 'who sees it is for who changes it');
select throws_ok($$ select public.project_requests() $$, '42501', null, 'requests are for mentors');

select pg_temp.as_who('06');
select is(pg_temp.names(), '', 'not a member: nothing');
select throws_ok($$ select public.ask_project(pg_temp.pid('1'), null, null) $$, 'P0002', null, 'nor asking');

select pg_temp.as_who('02');
select throws_ok($$ select public.ask_project(pg_temp.pid('1'), null, null) $$, '42501', null, 'its mentor doesn''t ask');
select throws_ok($$ select public.set_project(pg_temp.pid('1'), '{"shown": false}') $$, '42501', null, 'nor hides it');

select pg_temp.as_who('03');
select lives_ok($$ select public.ask_project(pg_temp.pid('1'), ' Embedded C ', 'I want to learn') $$, 'asks');
select lives_ok($$ select public.ask_project(pg_temp.pid('1'), 'Again', null) $$, 'pressed twice, asked once');
select ok(public.project_page(pg_temp.pid('1')) ? 'asked_on', 'and sees when');
select lives_ok($$ select public.withdraw_project_request(pg_temp.pid('1')) $$, 'takes it back');
select throws_ok($$ select public.withdraw_project_request(pg_temp.pid('1')) $$, 'P0002', null, 'once');
select lives_ok($$ select public.ask_project(pg_temp.pid('1'), 'Embedded C', 'I want to learn') $$, 'and asks again');
select pg_temp.as_who('04');
select lives_ok($$ select public.ask_project(pg_temp.pid('1'), null, null) $$, 'a second one, saying nothing');
select is(pg_temp.told('02', 'asked'), 1::bigint, 'one unread note, not one a request');

select pg_temp.as_who('02');
select is(jsonb_array_length(public.project_requests()), 2, 'the mentor has both');
select is(public.project_requests() #>> '{0,part}', 'Embedded C', 'the first asked first');
select is((public.projects_home() ->> 'waiting')::int, 2, 'and how many');
select lives_ok($$ select public.answer_project_request(pg_temp.request('03'), true) $$, 'accepts one');
select is(public.project_requests() #>> '{0,full}', 'true', 'the only place is taken');
select throws_ok($$ select public.answer_project_request(pg_temp.request('04'), true) $$, '23505', null, 'nobody over the places');
select lives_ok($$ select public.answer_project_request(pg_temp.request('04'), false, 'Ask again in February') $$, 'not this time');

select pg_temp.as_who('04');
select is(public.project_page(pg_temp.pid('1')) #>> '{refused,word}', 'Ask again in February', 'the word is theirs to read');
select is(pg_temp.told('04', 'refused'), 1::bigint, 'and in Inbox');
select is((public.project_page(pg_temp.pid('1')) ->> 'left')::int, 0, 'no places left');
select throws_ok($$ select public.ask_project(pg_temp.pid('1'), null, null) $$, '23505', null, 'so nobody asks');

select pg_temp.as_who('03');
select ok((public.project_page(pg_temp.pid('1')) ->> 'inside')::boolean, 'on the team');
select is(public.project_page(pg_temp.pid('1')) #>> '{team,0,part}', 'Embedded C', 'with the part they take');

select pg_temp.as_who('01');
select lives_ok($$ select public.set_project(pg_temp.pid('2'), '{"shown": true}') $$, 'shown from its menu');
select pg_temp.as_who('03');
select is(public.project_page(pg_temp.pid('2')) ->> 'elsewhere', 'Garden 197', 'on one already');
select throws_ok($$ select public.ask_project(pg_temp.pid('2'), null, null) $$, '23505', null, 'one project at a time');
reset role;
select set_config('request.jwt.claims', '', true);
set local role anon;
select is(pg_temp.names(), 'Printer 197', 'a visitor sees what is for anyone');
select ok(not (public.project_page(pg_temp.pid('2')) ? 'can_ask'), 'and logs in to ask');
reset role;
select is((select g.members -> 0 ->> 'name' from app.loan_groups() g where g.source = 'project' and g.id = pg_temp.pid('1')), 'member197',
  'a project borrows as one');
set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.delete_project(pg_temp.pid('1')) $$, 'deleted');
select is(pg_temp.told('03', 'gone') + pg_temp.told('02', 'gone'), 2::bigint, 'its team and its mentor are told');
select is(pg_temp.names(), 'Printer 197', 'and it isn''t there');
select * from finish();
rollback;
