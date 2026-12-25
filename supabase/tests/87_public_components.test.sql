-- pgTAP tests: the public components (P9.11), 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(43);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000087' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'editor87'), ('02', 'counter87'), ('03', 'member87'), ('04', 'keeper87')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008701', 'components', true, true),
  ('00000000-0000-7000-8000-000000008702', 'components', true, false),
  ('00000000-0000-7000-8000-000000008704', 'inventory', true, true);
insert into public.item_categories (id, code, name) values
  ('00000000-0000-7000-8000-0000000087c1', 'A87', 'First 87'), ('00000000-0000-7000-8000-0000000087c2', 'B87', 'Second 87');
insert into public.files (id, drive_id, thumb_drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000087f1', 'd87-1', 't87-1', 'a.jpg', 'image/jpeg', 10, 'item_photo', '00000000-0000-7000-8000-000000008704');
delete from public.items;
insert into public.items (id, code, name, category, total, photo, removed_at) values
  ('00000000-0000-7000-8000-0000000087a1', 'A87-001', 'Blue Pill 87', '00000000-0000-7000-8000-0000000087c1', 5, '00000000-0000-7000-8000-0000000087f1', null),
  ('00000000-0000-7000-8000-0000000087a2', 'A87-002', 'Arduino 87', '00000000-0000-7000-8000-0000000087c1', 3, null, null),
  ('00000000-0000-7000-8000-0000000087a3', 'A87-003', 'None left 87', '00000000-0000-7000-8000-0000000087c1', 0, null, null),
  ('00000000-0000-7000-8000-0000000087a4', 'A87-004', 'Removed 87', '00000000-0000-7000-8000-0000000087c1', 4, null, now());

select is((select count(*)::int from public.title_powers tp join public.titles t on t.id = tp.title
            where tp.power = 'components' and tp.can_view and t.builtin in ('head_of_logistics', 'logistics', 'head_of_projects')), 3,
  'logistics and the head of projects start with it');
select is((select count(*)::int from public.title_powers tp join public.titles t on t.id = tp.title
            where tp.power = 'components' and t.builtin = 'vice_president'), 0, 'nobody else does');

set local role anon;
select throws_ok($$ select public.public_components() $$, '42501', null, 'no account, no list here');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008703", "role": "authenticated"}';
select is((select jsonb_agg(c ->> 'name') from jsonb_array_elements(public.public_components() -> 'components') c),
  '["Arduino 87", "Blue Pill 87"]'::jsonb, 'a member sees what the club has, by name');
select ok(not (public.public_components()::text like '%"n":%'), 'and no counts');
select ok(not (public.public_components()::text like '%A87-00%'), 'nor codes');
select is(public.public_components() ->> 'edits', 'false', 'nor may they change it');
select throws_ok($$ select public.public_components(true) $$, '42501', null, 'nor manage it');
select throws_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087a1', false, null, null) $$, '42501', null, 'nor hide one');
select throws_ok($$ select public.component_add(gen_random_uuid(), true, 'X', null, null) $$, '42501', null, 'nor add one');
select throws_ok($$ select public.component_remove(gen_random_uuid()) $$, '42501', null, 'nor remove one');
select throws_ok($$ select * from public.components $$, '42501', null, 'the table is closed');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008702", "role": "authenticated"}';
select is((select jsonb_agg(c -> 'n') from jsonb_array_elements(public.public_components() -> 'components') c),
  '[3, 5]'::jsonb, 'with the power, how many');
select throws_ok($$ select public.public_components(true) $$, '42501', null, 'seeing isn''t managing');
select throws_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087a1', false, null, null) $$, '42501', null, 'nor changing');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008701", "role": "authenticated"}';
select lives_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087a1', false, ' STM32   board ', ' ask first ') $$, 'one is hidden');
select is((select c - 'id' - 'category' - 'photo' from jsonb_array_elements(public.public_components(true) -> 'components') c
            where c ->> 'id' = '00000000-0000-7000-8000-0000000087a1'),
  '{"name": "STM32 board", "own_name": "Blue Pill 87", "note": "ask first", "n": 5, "hidden": true}'::jsonb, 'the one who manages still sees it');
select is(jsonb_array_length(public.public_components() -> 'components'), 1, 'the list itself doesn''t show it');
select lives_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087a1', true, 'Blue Pill 87', '') $$, 'shown again under its own name');
reset role;
select is((select (name, note, hidden)::text from public.components where item = '00000000-0000-7000-8000-0000000087a1'), '(,,f)', 'nothing said otherwise any more');
update public.items set name = 'Bluepill 87' where id = '00000000-0000-7000-8000-0000000087a1';
set local role authenticated;
select ok(public.public_components()::text like '%Bluepill 87%', 'a new name in the inventory is the public one');
select throws_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087a4', true, null, null) $$, '22023', null, 'a removed item can''t be changed');
select throws_ok($$ select public.component_save(gen_random_uuid(), true, 'X', null) $$, 'P0002', null, 'nor one that isn''t there');
select throws_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087a1', true, repeat('x', 121), null) $$, '22023', null, 'nor a very long name');

select lives_ok($$ select public.component_add('00000000-0000-7000-8000-0000000087b1', true, 'Jetson Nano 87', 'On its way', '00000000-0000-7000-8000-0000000087c2') $$, 'one the club doesn''t have');
select lives_ok($$ select public.component_add('00000000-0000-7000-8000-0000000087b1', true, 'Jetson Nano 87', 'On its way', '00000000-0000-7000-8000-0000000087c2') $$, 'asked twice');
select is((select count(*)::int from jsonb_array_elements(public.public_components() -> 'components') c where c ->> 'name' = 'Jetson Nano 87' and not c ? 'n'), 1, 'is there once, with no count');
select lives_ok($$ select public.component_add('00000000-0000-7000-8000-0000000087b2', false, 'Lidar 87', null, null) $$, 'one added hidden');
select ok(not (public.public_components()::text like '%Lidar 87%') and public.public_components(true)::text like '%Lidar 87%', 'is only there for who manages');
select throws_ok($$ select public.component_add(gen_random_uuid(), true, '  ', null, null) $$, '22023', null, 'a name is needed');
select throws_ok($$ select public.component_save('00000000-0000-7000-8000-0000000087b1', true, ' ', null) $$, '22023', null, 'and stays needed');

-- What the server asks.
set local role service_role;
select is(public.item_photo_place('00000000-0000-7000-8000-000000008701', '00000000-0000-7000-8000-0000000087b1'), 'Component Jetson Nano 87', 'its photo has a place');
select is(public.item_photo_place('00000000-0000-7000-8000-000000008704', '00000000-0000-7000-8000-0000000087b1'), null, 'not with the inventory power alone');
select is(public.item_photo_place('00000000-0000-7000-8000-000000008704', '00000000-0000-7000-8000-0000000087a1'), 'A87-001', 'an item''s is as before');
select ok(public.item_photo_set('00000000-0000-7000-8000-000000008701', '00000000-0000-7000-8000-0000000087b1',
  '{"drive_id": "d87-2", "thumb": "t87-2", "name": "j.jpg", "mime": "image/jpeg", "size": 10}') ? 'photo', 'and is set');
select is(public.item_photo_set('00000000-0000-7000-8000-000000008703', '00000000-0000-7000-8000-0000000087b1', null), null, 'not by a member');
select is(public.item_photo_file('00000000-0000-7000-8000-000000008703', '00000000-0000-7000-8000-0000000087b1') ->> 'file', 'd87-2', 'a member sees it');
select is(public.item_photo_file('00000000-0000-7000-8000-000000008703', '00000000-0000-7000-8000-0000000087a1') ->> 'file', 'd87-1', 'and an item''s on the list');
reset role;
update public.components set hidden = true where item = '00000000-0000-7000-8000-0000000087a1';
set local role service_role;
select is(public.item_photo_file('00000000-0000-7000-8000-000000008703', '00000000-0000-7000-8000-0000000087a1'), null, 'but not a hidden one''s');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008704", "role": "authenticated"}';
select lives_ok($$ select public.item_category_merge('00000000-0000-7000-8000-0000000087c2', '00000000-0000-7000-8000-0000000087c1') $$, 'its category is merged');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008701", "role": "authenticated"}';
select is((select c ->> 'category' from jsonb_array_elements(public.public_components() -> 'components') c where c ->> 'name' = 'Jetson Nano 87'),
  '00000000-0000-7000-8000-0000000087c1', 'and it goes along');
select lives_ok($$ select public.component_remove('00000000-0000-7000-8000-0000000087b1') $$, 'taken away');
select ok(not (public.public_components(true)::text like '%Jetson%'), 'it is gone');

select * from finish();
rollback;
