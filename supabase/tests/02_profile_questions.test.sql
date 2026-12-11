-- pgTAP tests for the profile questions migration (P0.13 Complete your profile).
begin;
create extension if not exists pgtap with schema extensions;

select plan(21);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000000011', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'amina@example.com', '', now(), '{"full_name": "Amina Benkhaled"}'),
  ('00000000-0000-7000-8000-000000000012', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'yacine@example.com', '', now(), '{"full_name": "Yacine Haddad"}');

select is((select count(*) from public.profile_questions)::int, 8, 'the eight default questions are there');
select is((select array_agg(key order by position) from public.profile_questions where locks),
  array['student_id', 'igee_student', 'heard_from', 'knew_wameedh'], 'only the facts that never change lock (11 Dec)');

-- Yacine takes a username first.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000012", "role": "authenticated"}';
select is(public.save_profile('{"username": "amina"}') ->> 'status', 'ok', 'Yacine saves the username amina');
reset role;

-- Amina, signed in.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000011", "role": "authenticated"}';

select is((select count(*) from public.profile_questions)::int, 8, 'a signed-in person reads the questions');

select is(public.save_profile('{"username": "Amina"}') ->> 'status', 'taken', 'a username taken in any case says so');
select is(jsonb_array_length(public.save_profile('{"username": "amina"}') -> 'suggestions'), 2, 'with two free usernames');
select is(public.save_profile('{"username": "amina"}') -> 'suggestions' ->> 0, 'amina.be', 'the first from the name: amina.be');

select is(public.save_profile('{"username": "amina bk"}') ->> 'status', 'invalid', 'a username with a space is refused');
select is(public.save_profile('{"student_id": "2324"}') ->> 'status', 'invalid', 'a student ID not in the bac format is refused');

select is(public.save_profile('{"username": "@amina.bk", "phone": "0550 41 27 93", "student_id": "202431211504", "igee_student": true, "level": "L3"}') ->> 'status',
  'ok', 'a full set of answers saves');
select is((select username from public.profiles where id = '00000000-0000-7000-8000-000000000011'), 'amina.bk', 'the @ typed in front is dropped');
select is((select phone from public.profiles where id = '00000000-0000-7000-8000-000000000011'), '+213550412793', 'the phone is kept in one format');
select is((select count(*) from public.profile_answers)::int, 3, 'the other answers are hers, three of them');

-- Locks.
select is(public.save_profile('{"student_id": "202531211504"}') ->> 'status', 'locked', 'a saved student ID cannot change');
select is((select value #>> '{}' from public.profile_answers a join public.profile_questions q on q.id = a.question where q.key = 'student_id'),
  '202431211504', 'and stays as it was');
select is(public.save_profile('{"student_id": "202431211504"}') ->> 'status', 'ok', 'saving the same answer again is fine');
select is(public.save_profile('{"level": "M1"}') ->> 'status', 'ok', 'the level is not locked and changes');
select throws_ok($$update public.profile_answers set unlocked = true$$, '42501', null, 'she cannot unlock her own answer');

delete from public.profile_answers;
select is((select count(*) from public.profile_answers)::int, 2, 'deleting her answers leaves the locked ones (student ID, IGEE)');

-- Others' answers.
reset role;
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000012", "role": "authenticated"}';
select is((select count(*) from public.profile_answers)::int, 0, 'Yacine sees none of Amina''s answers');
reset role;
set local role anon;
select throws_ok('select * from public.profile_questions', '42501', null, 'a visitor cannot read the questions');
reset role;

select * from finish();
rollback;
