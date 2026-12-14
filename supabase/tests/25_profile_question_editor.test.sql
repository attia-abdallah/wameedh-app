-- pgTAP tests for the profile_question_editor migration (P0.41).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000006' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'amina', 'Amina Belkacem')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000601', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000602", "role": "authenticated"}';
select throws_ok($$select public.save_profile_question('{"label": {"en": "X"}, "kind": "short_text"}')$$,
  '42501', null, 'a member doesn''t add questions');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000601", "role": "authenticated"}';
select throws_ok($$select public.save_profile_question('{"label": {"fr": "Département"}, "kind": "short_text"}')$$,
  '22023', null, 'English is required');
select is(public.save_profile_question('{"label": {"en": "Favourite department?", "ar": " "}, "kind": "choice", "required": true}'),
  'favourite_department', 'a key from the English words');
select is((select label from public.profile_questions where key = 'favourite_department'),
  '{"en": "Favourite department?"}'::jsonb, 'empty languages are dropped');
select is((public.profile_questions_admin() -> 'questions' -> -1 ->> 'key'), 'favourite_department', 'a new one goes last');
select is(public.save_profile_question('{"label": {"en": "Favourite department?"}, "kind": "short_text"}'),
  'favourite_department_2', 'the same words get another key');
select lives_ok($$select public.save_profile_question('{"key": "username", "label": {"en": "Your username"}, "kind": "long_text"}')$$,
  'username edited');
select is((select kind from public.profile_questions where key = 'username'), 'username', 'username keeps its type');
select is(public.save_admin_field('{"label": {"en": "Shirt size"}, "kind": "choice", "person_changes": true}'),
  'shirt_size', 'a field added');
select ok((select not person_changes from public.admin_fields where key = 'shirt_size'),
  'the person can''t change what they don''t see');
reset role;

select * from finish();
rollback;
