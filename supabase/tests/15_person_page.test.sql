-- pgTAP tests for the person_page migration (P0.31 Person, the Person tab).
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000002' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('41', 'boss2', 'Boss'), ('42', 'amina2', 'Amina Belkacem'), ('43', 'sara2', 'Sara Meziane')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000241', id from public.titles where builtin = 'app_admin';

select matches((select a.value #>> '{}' from public.admin_answers a join public.admin_fields f on f.id = a.field
  where f.key = 'member_card' and a.person = '00000000-0000-7000-8000-000000000242'), '^W-[0-9]{4,}$',
  'every new account gets a member card number');

-- A member without the power.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000243", "role": "authenticated"}';
select throws_ok($$select public.person_page('00000000-0000-7000-8000-000000000242')$$, '42501', null,
  'a member without the people power cannot open someone''s page');
select is((select count(*)::int from public.person_notes), 0, 'nor read notes');
select throws_ok($$insert into public.person_notes (person, body) values ('00000000-0000-7000-8000-000000000242', 'hi')$$,
  '42501', null, 'nor add one');
select is((select count(*)::int from public.admin_answers where person = '00000000-0000-7000-8000-000000000242'), 0,
  'nor read what admins filled in about someone else');
select is((select count(*)::int from public.admin_answers a join public.admin_fields f on f.id = a.field
  where a.person = '00000000-0000-7000-8000-000000000243' and f.key = 'member_card'), 1,
  'a person sees their own member card number (person_sees)');
update public.admin_answers set value = '"W-9999"' where person = '00000000-0000-7000-8000-000000000243';
select isnt((select a.value #>> '{}' from public.admin_answers a join public.admin_fields f on f.id = a.field
  where a.person = '00000000-0000-7000-8000-000000000243' and f.key = 'member_card'), 'W-9999',
  'but cannot change it');
reset role;

-- The app admin.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000241", "role": "authenticated"}';
insert into public.person_notes (person, body) values ('00000000-0000-7000-8000-000000000242', 'Reliable at the media table.');
insert into public.admin_answers (person, field, value)
select '00000000-0000-7000-8000-000000000242', id, '"2025-10"' from public.admin_fields where key = 'joined';
select throws_ok($$insert into public.admin_answers (person, field, value)
  select '00000000-0000-7000-8000-000000000242', id, '"other"' from public.admin_fields where key = 'gender'$$,
  '22023', null, 'an answer must fit its field');
create temp table pg as select public.person_page('00000000-0000-7000-8000-000000000242') as page;
select is((select page ->> 'full_name' from pg), 'Amina Belkacem', 'the page reads the person');
select is((select page -> 'notes' -> 0 ->> 'body' from pg), 'Reliable at the media table.', 'with the notes');
select is((select jsonb_array_length(page -> 'admin') from pg), 4, 'and every admin field, filled or not');
select is((select e ->> 'since' from jsonb_array_elements(public.people_list()) e
  where e ->> 'id' = '00000000-0000-7000-8000-000000000242'), '2025-10-01', 'Member since follows Joined the club');
reset role;

select * from finish();
rollback;
