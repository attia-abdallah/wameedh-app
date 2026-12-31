-- pgTAP tests for the powers_list migration (P0.33 Powers list).
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000001' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('71', 'boss', 'Boss'), ('72', 'amina', 'Amina Belkacem'), ('73', 'sara', 'Sara Meziane'),
             ('74', 'lina', 'Lina Kaci')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000171', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000172', id from public.titles where builtin = 'media_team';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000174', 'attendance', true, true);
insert into public.person_powers (person, power, event, can_view)
values ('00000000-0000-7000-8000-000000000173', 'attendance', '00000000-0000-7000-8000-0000000009a1', true);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000173", "role": "authenticated"}';
select throws_ok($$select public.powers_list()$$, '42501', null, 'a member does not see the powers list');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000171", "role": "authenticated"}';
select is((select jsonb_array_length(public.powers_list())), (select count(*)::int from public.powers),
  'every power has a row');
select is((select r -> 'edit' from jsonb_array_elements(public.powers_list()) r where r ->> 'key' = 'pictures'),
  '["Amina Belkacem"]'::jsonb, 'Media team edits pictures');
select is((select r -> 'edit' from jsonb_array_elements(public.powers_list()) r where r ->> 'key' = 'attendance'),
  '["Lina Kaci"]'::jsonb, 'an extra power counts');
select is((select r -> 'events' from jsonb_array_elements(public.powers_list()) r where r ->> 'key' = 'attendance'),
  '["Sara Meziane"]'::jsonb, 'one event only goes under per event');
select is((select r ->> 'waiting' from jsonb_array_elements(public.powers_list()) r where r ->> 'key' = 'pictures'),
  (select '0'), 'no name typed by a guest waits');
select ok((select bool_and(r ->> 'waiting' is null) from jsonb_array_elements(public.powers_list()) r where r ->> 'key' <> 'pictures'),
  'the other powers have nothing that waits');
select ok(not (public.powers_list()::text like '%Boss%'), 'the app admin is left out of every row');
reset role;

select * from finish();
rollback;
