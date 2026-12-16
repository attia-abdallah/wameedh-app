-- pgTAP tests for filling a field admins fill in (P0.31, 16 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000043' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss43', 'Boss'), ('02', 'amina43', 'Amina Belkacem'), ('03', 'nobody43', 'Nobody')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004301', id from public.titles where builtin = 'app_admin';
insert into public.admin_fields (key, kind, label, options, asks_reason, position) values
  ('sex43', 'choice', '{"en": "Sex"}', '[{"value": "male", "en": "Male"}, {"value": "female", "en": "Female"}]', false, 900),
  ('skills43', 'multi_choice', '{"en": "Skills"}', '[{"value": "pcb", "en": "PCB"}, {"value": "c", "en": "C"}]', true, 901);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004303", "role": "authenticated"}';
select throws_ok($$ select public.set_admin_answer('00000000-0000-7000-8000-000000004302', 'sex43', '"female"', null) $$,
  '42501', 'This needs the people power', 'someone without the people power can''t');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004301", "role": "authenticated"}';
select lives_ok($$ select public.set_admin_answer('00000000-0000-7000-8000-000000004302', 'sex43', '"female"', null) $$,
  'the app admin fills a choice');
select throws_ok($$ select public.set_admin_answer('00000000-0000-7000-8000-000000004302', 'sex43', '"other"', null) $$,
  '22023', null, 'a choice that isn''t one of the field''s is refused');
select throws_ok($$ select public.set_admin_answer('00000000-0000-7000-8000-000000004302', 'skills43', '["pcb"]', '') $$,
  '22023', 'Say why, for the log', 'a field that asks why needs a reason');
select lives_ok($$ select public.set_admin_answer('00000000-0000-7000-8000-000000004302', 'skills43', '["pcb", "c"]', 'Seen at the open day') $$,
  'several choices, with the reason');
select public.set_admin_answer('00000000-0000-7000-8000-000000004302', 'sex43', '""', null);
reset role;

select ok(not exists (select 1 from public.admin_answers a join public.admin_fields f on f.id = a.field
  where f.key = 'sex43'), 'an emptied answer is cleared');
select is((select a.reason from public.admin_answers a join public.admin_fields f on f.id = a.field
  where f.key = 'skills43'), 'Seen at the open day', 'the reason stays for the log');

select * from finish();
rollback;
