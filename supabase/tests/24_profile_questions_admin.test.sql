-- pgTAP tests for the profile_questions_admin migration (P0.40 Profile questions).
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000005' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'amina', 'Amina Belkacem')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000501', id from public.titles where builtin = 'app_admin';
insert into public.profile_answers (person, question, value)
select '00000000-0000-7000-8000-000000000502', id, '"A friend"' from public.profile_questions where key = 'heard_from';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000502", "role": "authenticated"}';
select throws_ok($$select public.profile_questions_admin()$$, '42501', null, 'a member doesn''t read the list');
select throws_ok($$select public.reorder_profile('questions', array['phone'])$$, '42501', null, 'a member doesn''t reorder');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000501", "role": "authenticated"}';
select is((select q ->> 'answered' from jsonb_array_elements(public.profile_questions_admin() -> 'questions') q
  where q ->> 'key' = 'heard_from'), '1', 'how many answered');
select is(public.profile_questions_admin() -> 'questions' -> 1 ->> 'seen_by', 'everyone', 'everyone sees the username');
select throws_ok($$select public.reorder_profile('questions', array['phone', 'username'])$$, '22023', null,
  'the order names every question');
select lives_ok($$select public.reorder_profile('questions',
  (select array_agg(key order by position desc) from public.profile_questions where active))$$, 'reordered');
select is(public.profile_questions_admin() -> 'questions' -> 0 ->> 'key', 'knew_wameedh', 'the last one is first now');
select throws_ok($$select public.delete_profile_item('questions', 'username')$$, 'P0409', null,
  'username can''t be deleted');
select lives_ok($$select public.delete_profile_item('questions', 'level')$$, 'level deleted');
select lives_ok($$select public.delete_profile_item('questions', 'heard_from')$$, 'a question with answers deleted');
reset role;
select ok((select follows is null from public.profile_questions where key = 'group'), 'group stops following level');
select ok(exists (select 1 from app.audit_log where subject = 'profile_answers' and action = 'delete'
  and person = '00000000-0000-7000-8000-000000000502'), 'its answers stay in the log');

select * from finish();
rollback;
