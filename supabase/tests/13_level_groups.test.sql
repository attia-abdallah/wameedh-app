-- pgTAP tests for the level_groups migration (Level Other, Group per level, IGEE only).
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000131', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'grp@example.com', '', now(), '{"full_name": "Grp"}');

select ok((select options @> '[{"value": "Other"}]' from public.profile_questions where key = 'level'), 'Level offers Other');
select is((select follows from public.profile_questions where key = 'group'), 'level', 'Group follows Level');
select is((select shown_when from public.profile_questions where key = 'group'), '{"igee_student": true}'::jsonb,
  'Group is asked only of IGEE students');

-- Two groups for L3, none for Other.
update public.profile_questions
  set options = '[{"value": "G1", "for": "L3", "en": "G1"}, {"value": "G2", "for": "L3", "en": "G2"}]'
  where key = 'group';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000131", "role": "authenticated"}';
select is(public.save_profile('{"student_id": "242431211504"}') ->> 'status', 'ok', 'a student ID from a second bac (2424) is fine');
select is(public.save_profile('{"igee_student": true, "level": "L3", "group": "G2"}') ->> 'status', 'ok', 'an IGEE student in L3 picks G2');
set constraints all immediate;
select is((select count(*) from public.profile_answers a join public.profile_questions q on q.id = a.question
  where q.key = 'group')::int, 1, 'and the group is kept');
set constraints all deferred;

select is(public.save_profile('{"level": "Other"}') ->> 'status', 'ok', 'then the level changes to Other');
set constraints all immediate;
select is((select count(*) from public.profile_answers a join public.profile_questions q on q.id = a.question
  where q.key = 'group')::int, 0, 'and the group, which no longer fits, is removed');
set constraints all deferred;

select public.save_profile('{"level": "L3", "group": "G1"}');
-- IGEE locks once answered: an admin's unlock lets the change through.
reset role;
update public.profile_answers set unlocked = true
  where question = (select id from public.profile_questions where key = 'igee_student');
update public.profile_answers set value = 'false'
  where question = (select id from public.profile_questions where key = 'igee_student');
set constraints all immediate;
select is((select count(*) from public.profile_answers a join public.profile_questions q on q.id = a.question
  where q.key = 'group')::int, 0, 'someone not at IGEE keeps no group');

select * from finish();
rollback;
