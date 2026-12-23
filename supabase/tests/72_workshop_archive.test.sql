-- pgTAP tests: published workshops in Workshop management, and their archive, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(45);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000072' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'maker72', 'Maker Seventytwo'), ('02', 'went72', 'Went Seventytwo'),
             ('03', 'other72', 'Other Seventytwo')) as u (n, name, full_name);
insert into public.workshops (id, name, slug, created_by, published_at) values
  ('00000000-0000-7000-8000-0000000072a1', 'Ahead 72', 'ahead-72', '00000000-0000-7000-8000-000000007201', now()),
  ('00000000-0000-7000-8000-0000000072a2', 'Over 72', 'over-72', '00000000-0000-7000-8000-000000007201', now()),
  ('00000000-0000-7000-8000-0000000072a3', 'Old 72', 'old-72', '00000000-0000-7000-8000-000000007201', now()),
  ('00000000-0000-7000-8000-0000000072a4', 'Draft 72', null, '00000000-0000-7000-8000-000000007201', null);
insert into public.workshop_sessions (workshop, position, day) values
  ('00000000-0000-7000-8000-0000000072a1', 1, current_date - 5),
  ('00000000-0000-7000-8000-0000000072a1', 2, current_date + 5),
  ('00000000-0000-7000-8000-0000000072a2', 1, current_date - 3),
  ('00000000-0000-7000-8000-0000000072a3', 1, current_date - 40);
insert into public.workshop_applications (workshop, person, status) values
  ('00000000-0000-7000-8000-0000000072a2', '00000000-0000-7000-8000-000000007202', 'accepted'),
  ('00000000-0000-7000-8000-0000000072a3', '00000000-0000-7000-8000-000000007202', 'accepted');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007201", "role": "authenticated"}';
select is(jsonb_path_query_array(public.workshop_management(), '$.published[*].name'), '["Ahead 72", "Over 72"]'::jsonb, 'published workshops stay, what comes next first');
select is(public.workshop_management() #>> '{published,0,next}', (current_date + 5)::text, 'with the next session');
select is(public.workshop_management() #>> '{published,0,done}', 'false', 'not done yet');
select is(public.workshop_management() #>> '{published,1,done}', 'true', 'done once its last session is over');
select is(public.workshop_management() #>> '{published,1,applied}', '1', 'how many applied');
select is(jsonb_path_query_array(public.workshop_management(), '$.archive[*].name'), '["Old 72"]'::jsonb, 'by itself, 30 days after');
select is(jsonb_path_query_array(public.workshop_management(), '$.drafts[*].name'), '["Draft 72"]'::jsonb, 'a draft is a draft');
select lives_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a1', true) $$, 'archived with sessions ahead');
select ok(jsonb_path_exists(public.workshop_management(), '$.archive[*] ? (@.name == "Ahead 72" && @.done == false)'), 'it moves to the archive');
select isnt(public.workshop_page('ahead-72') ->> 'status', 'past', 'its page does not say it is over');
select ok(jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Ahead 72")'), 'everybody still sees it');
select lives_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a1', false) $$, 'and it comes back');
select throws_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a4', true) $$, 'P0002', null, 'nor a draft');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007203", "role": "authenticated"}';
select is(public.workshop_management() -> 'published', '[]'::jsonb, 'someone else sees none');
select is(public.workshop_management() -> 'archive', '[]'::jsonb, 'nor the archive');
select throws_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a2', true) $$, '42501', null, 'nor archives');
select lives_ok($$ select public.workshop_page('over-72') $$, 'its page opens while it is not archived');
select is(jsonb_array_length(jsonb_path_query_array(public.workshops_week(current_date - 3), '$.items[*] ? (@.name == "Over 72")')), 1, 'and it is in the week');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007201", "role": "authenticated"}';
select lives_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a2', true) $$, 'archived by hand');
select is(jsonb_path_query_array(public.workshop_management(), '$.archive[*].name'), '["Over 72", "Old 72"]'::jsonb, 'in the archive, latest first');
select lives_ok($$ select public.workshop_page('over-72') $$, 'who works on it still opens it');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007203", "role": "authenticated"}';
select is(public.workshop_page('over-72') ->> 'status', 'past', 'its page stays for anyone it was meant for, and says when it took place');
reset role;
update public.workshops set audience = '{"see": {"mode": "conditions", "groups": [[{"on": "question", "key": "igee_student", "op": "is", "value": true}]]}, "apply": {"mode": "same"}}'
 where id = '00000000-0000-7000-8000-0000000072a2';
set local role authenticated;
select throws_ok($$ select public.workshop_page('over-72') $$, 'P0002', null, 'gone for whoever it was never meant for');
reset role;
update public.workshops set audience = null where id = '00000000-0000-7000-8000-0000000072a2';
set local role authenticated;
select ok(jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Over 72" && @.status == "past")'), 'it stays in All, under Past');
select is(jsonb_array_length(jsonb_path_query_array(public.workshops_week(current_date - 3), '$.items[*] ? (@.name == "Over 72")')), 1, 'and in the week');
select ok(public.search_workshops('over 72')::text like '%Over 72%', 'and in the search');
select ok(jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Old 72")'), 'one archived by itself too');
select throws_ok($$ select public.show_in_past('00000000-0000-7000-8000-0000000072a2', false) $$, '42501', null, 'someone else doesn''t hide it');

-- Hidden from Past, by who edits it.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007201", "role": "authenticated"}';
select lives_ok($$ select public.show_in_past('00000000-0000-7000-8000-0000000072a2', false) $$, 'hidden from Past');
select throws_ok($$ select public.show_in_past('00000000-0000-7000-8000-0000000072a4', false) $$, 'P0002', null, 'not a draft');
select is(jsonb_path_query_array(public.workshop_management(), '$.archive[*] ? (@.hidden_from_past == true).name'), '["Over 72"]'::jsonb, 'the archive says so');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000072a2') -> 'hidden_from_past', 'true'::jsonb, 'and its own page');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000072a2') -> 'archived', 'true'::jsonb, 'which says it is archived');
select ok(not jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Over 72")'), 'who hides it sees it gone');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007203", "role": "authenticated"}';
select ok(not jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Over 72")'), 'it leaves All');
select is(jsonb_array_length(jsonb_path_query_array(public.workshops_week(current_date - 3), '$.items[*] ? (@.name == "Over 72")')), 0, 'and the week');
select ok(not public.search_workshops('over 72')::text like '%Over 72%', 'and the search');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007202", "role": "authenticated"}';
select lives_ok($$ select public.workshop_page('over-72') $$, 'who took part keeps it');
select ok(jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Over 72")'), 'and it stays in their All');
select ok(public.search_workshops('over 72')::text like '%Over 72%', 'and finds it');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007201", "role": "authenticated"}';
select lives_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a3', false) $$, 'brought back');
select ok(jsonb_path_exists(public.workshop_management(), '$.published[*] ? (@.name == "Old 72")'), 'it stays, however old');

reset role;
insert into public.workshop_sessions (workshop, position, day) values ('00000000-0000-7000-8000-0000000072a2', 2, current_date + 9);
set local role authenticated;
select ok(jsonb_path_exists(public.workshop_management(), '$.published[*] ? (@.name == "Over 72" && @.done == false)'), 'a new session ahead brings it back');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007203", "role": "authenticated"}';
select ok(jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Over 72")'), 'and shows it again, hidden or not');

set local role anon;
set local request.jwt.claims = '{"role": "anon"}';
select throws_ok($$ select public.archive_workshop('00000000-0000-7000-8000-0000000072a2', true) $$, '42501', null, 'not signed out');

select * from finish();
rollback;
