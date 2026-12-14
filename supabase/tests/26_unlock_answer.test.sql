-- pgTAP tests for the unlock_answer migration (P0.42 Unlock an answer).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000007' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'amina', 'Amina Belkacem')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000701', id from public.titles where builtin = 'app_admin';
insert into public.profile_answers (person, question, value)
select '00000000-0000-7000-8000-000000000702', id, '"Not much"' from public.profile_questions where key = 'knew_wameedh';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000702", "role": "authenticated"}';
select throws_ok($$select public.unlock_answer('00000000-0000-7000-8000-000000000702', 'knew_wameedh', 'mine')$$,
  '42501', null, 'a member can''t unlock their own answer');
select throws_ok($$update public.profile_answers set value = '"A lot"' where person = '00000000-0000-7000-8000-000000000702'$$,
  'P0423', null, 'the answer is locked');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000701", "role": "authenticated"}';
select throws_ok($$select public.unlock_answer('00000000-0000-7000-8000-000000000702', 'knew_wameedh', ' ')$$,
  '22023', null, 'a reason is required');
select lives_ok($$select public.unlock_answer('00000000-0000-7000-8000-000000000702', 'knew_wameedh', 'Wrong field')$$,
  'unlocked');
select is((select e ->> 'reason' from jsonb_array_elements(public.audit_entries()) e where e ->> 'kind' = 'answer_unlocked'),
  'Wrong field', 'the log shows the unlock with its reason');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000702", "role": "authenticated"}';
select lives_ok($$update public.profile_answers set value = '"A lot"' where person = '00000000-0000-7000-8000-000000000702'$$,
  'the person changes it once');
select throws_ok($$update public.profile_answers set value = '"Everything"' where person = '00000000-0000-7000-8000-000000000702'$$,
  'P0423', null, 'then it locks again');
reset role;

select * from finish();
rollback;
