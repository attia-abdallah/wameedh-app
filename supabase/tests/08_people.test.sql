-- pgTAP tests for the people migration (P0.30 People).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000000' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('61', 'abdallah', 'Abdallah Attia'), ('62', 'mahdi', 'Mahdi Haddad'), ('63', 'rayan', 'Rayan Boudiaf'),
             ('64', 'rayan2005', 'Rayan Boudiaf'), ('65', 'sara', 'Sara Meziane')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000061', id from public.titles where builtin = 'app_admin';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000062', 'titles', true, true);
insert into public.profile_answers (person, question, value)
select p, q.id, '"202231045123"'::jsonb from public.profile_questions q,
  (values ('00000000-0000-7000-8000-000000000063'::uuid), ('00000000-0000-7000-8000-000000000064'::uuid)) as v (p)
where q.key = 'student_id';

-- Sara has no power.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000065", "role": "authenticated"}';
select throws_ok($$select public.people_list()$$, '42501', null, 'a member without the power cannot list people');
reset role;

-- Mahdi gives titles: names, usernames and titles, no contacts.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000062", "role": "authenticated"}';
select is(jsonb_array_length(public.people_list()), 5, 'giving titles lists everyone');
select ok(not exists (select 1 from jsonb_array_elements(public.people_list()) e where e ? 'email' or e ? 'student_id'),
  'but without email, phone or student ID');
reset role;

-- abdallah, app admin: everything, and the same student ID marked.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000061", "role": "authenticated"}';
select is((select e ->> 'email' from jsonb_array_elements(public.people_list()) e where e ->> 'id' = '00000000-0000-7000-8000-000000000065'),
  'sara@example.com', 'the people power shows the email');
select is((select e -> 'same_student_id' from jsonb_array_elements(public.people_list()) e where e ->> 'id' = '00000000-0000-7000-8000-000000000063'),
  '["00000000-0000-7000-8000-000000000064"]'::jsonb, 'two accounts with one student ID point at each other');
select is((select e -> 'titles' -> 0 ->> 'builtin' from jsonb_array_elements(public.people_list()) e where e ->> 'id' = '00000000-0000-7000-8000-000000000061'),
  'app_admin', 'titles come with each person');
select ok(not ((select e from jsonb_array_elements(public.people_list()) e where e ->> 'id' = '00000000-0000-7000-8000-000000000065') ? 'same_student_id'),
  'someone alone with their student ID has no mark');
reset role;

select * from finish();
rollback;
