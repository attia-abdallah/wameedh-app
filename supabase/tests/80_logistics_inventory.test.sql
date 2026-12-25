-- pgTAP tests: the inventory (P9.01), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(39);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000080' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'editor80'), ('02', 'viewer80'), ('03', 'member80'), ('04', 'borrower80')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008001', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008002', 'inventory', true, false);

select is((select count(*)::int from public.item_categories), 10, 'ten categories to start');
select is((select code from public.item_categories where name = 'Microcontrollers'), 'MCU', 'each with its letters');
select throws_ok($$ insert into public.item_categories (code, name) values ('SNS', 'sensors') $$, '23505', null, 'a name once, ignoring capitals');
select throws_ok($$ insert into public.item_categories (code, name) values ('SEN', 'Sensors 80') $$, '23505', null, 'letters once');
select throws_ok($$ insert into public.item_categories (code, name) values ('S', 'One letter') $$, '23514', null, 'two letters at least');
select throws_ok($$ insert into public.item_categories (code, name) values ('123', 'No letter') $$, '23514', null, 'and a letter');

insert into public.items (id, code, name, category, description, total) values
  ('00000000-0000-7000-8000-0000000080a1', 'T80-001', 'Arduino Uno 80', (select id from public.item_categories where code = 'MCU'), ' ', 15),
  ('00000000-0000-7000-8000-0000000080a2', 'T80-002', 'ESP32 80', null, 'Two cores', 6);
select throws_ok($$ insert into public.items (code, name) values ('t80-001', 'Another') $$, '23505', null, 'a code once, ignoring capitals');
select throws_ok($$ insert into public.items (code, name) values ('T80-003', ' ') $$, '23514', null, 'an item has a name');
select throws_ok($$ delete from public.item_categories where code = 'MCU' $$, '23503', null, 'a category with items stays');

insert into public.borrowers (id, person, name) values
  ('00000000-0000-7000-8000-0000000080c1', null, 'Team Volt'), ('00000000-0000-7000-8000-0000000080c2', '00000000-0000-7000-8000-000000008004', 'An old name'), ('00000000-0000-7000-8000-0000000080c3', null, 'All back');
insert into public.loans (id, borrower, name, purpose, lent_at) values
  ('00000000-0000-7000-8000-0000000080b1', '00000000-0000-7000-8000-0000000080c1', 'Team Volt', 'Hack It 2027', '2026-12-07 23:30+00'),
  ('00000000-0000-7000-8000-0000000080b2', '00000000-0000-7000-8000-0000000080c2', 'An old name', null, '2026-12-01 10:00+01'),
  ('00000000-0000-7000-8000-0000000080b3', '00000000-0000-7000-8000-0000000080c3', 'All back', null, '2026-11-01 10:00+01');
insert into public.loan_items (loan, item, lent, back) values
  ('00000000-0000-7000-8000-0000000080b1', '00000000-0000-7000-8000-0000000080a1', 3, 1),
  ('00000000-0000-7000-8000-0000000080b2', '00000000-0000-7000-8000-0000000080a1', 1, 0),
  ('00000000-0000-7000-8000-0000000080b3', '00000000-0000-7000-8000-0000000080a1', 4, 4);
select throws_ok($$ update public.loan_items set back = 5 where loan = '00000000-0000-7000-8000-0000000080b3' $$, '23514', null, 'no more comes back than was lent');

select is((select count(*)::int from app.audit_log where subject = 'items' and row_id = '00000000-0000-7000-8000-0000000080a1'), 1, 'a new item is in the log');

-- The photo, through the server only: as the server's own role, which has no table rights.
set local role service_role;
select throws_ok('select 1 from public.items', '42501', null, 'the server reaches no table');
select is(public.item_photo_place('00000000-0000-7000-8000-000000008001', '00000000-0000-7000-8000-0000000080a1'), 'T80-001', 'who edits the inventory may change a photo');
select is(public.item_photo_place('00000000-0000-7000-8000-000000008002', '00000000-0000-7000-8000-0000000080a1'), null, 'who only sees it may not');
select is(public.item_photo_set('00000000-0000-7000-8000-000000008002', '00000000-0000-7000-8000-0000000080a1',
  '{"drive_id": "no80", "name": "a.png", "mime": "image/png", "size": 5}'), null, 'and nothing is set for them');
select is(public.item_photo_set('00000000-0000-7000-8000-000000008001', '00000000-0000-7000-8000-0000000080a1',
  '{"drive_id": "d80", "thumb": "t80", "name": "T80-001.jpg", "mime": "image/jpeg", "size": 5}') -> 'before', '[]'::jsonb, 'the first one replaces nothing');
select is(public.item_photo_set('00000000-0000-7000-8000-000000008001', '00000000-0000-7000-8000-0000000080a1',
  '{"drive_id": "d80", "thumb": "u80", "name": "T80-001.jpg", "mime": "image/jpeg", "size": 5}') -> 'before', '["u80"]'::jsonb, 'the same file again is not another one, only its new copy goes');
select is(public.item_photo_set('00000000-0000-7000-8000-000000008001', '00000000-0000-7000-8000-0000000080a1',
  '{"drive_id": "e80", "thumb": "v80", "name": "T80-001.png", "mime": "image/png", "size": 5}') -> 'before', '["d80", "t80"]'::jsonb, 'the next one gives back the first');
reset role;
select is((select count(*)::int from public.files where drive_id in ('d80', 'e80')), 1, 'which is forgotten');
set local role service_role;
select is(public.item_photo_file('00000000-0000-7000-8000-000000008002', '00000000-0000-7000-8000-0000000080a1'),
  '{"file": "e80", "thumb": "v80", "name": "T80-001.png"}'::jsonb, 'who sees the inventory sees the photo');
-- Everyone with an account sees it while the public list shows the item (P9.11).
reset role;
insert into public.components (item, hidden) values ('00000000-0000-7000-8000-0000000080a1', true);
set local role service_role;
select is(public.item_photo_file('00000000-0000-7000-8000-000000008003', '00000000-0000-7000-8000-0000000080a1'), null, 'nobody else, once it is off the public list');
reset role;
select ok(not has_function_privilege('authenticated', 'public.item_photo_file(uuid, uuid)', 'execute'), 'the app can''t ask for a Drive id');
select ok(not has_function_privilege('authenticated', 'public.item_photo_set(uuid, uuid, jsonb)', 'execute'), 'nor set a photo');
select ok(not has_function_privilege('authenticated', 'public.item_photo_place(uuid, uuid)', 'execute'), 'nor ask for someone else');
select ok(not has_function_privilege('anon', 'public.logistics_inventory()', 'execute'), 'a visitor has no inventory');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008003", "role": "authenticated"}';
select throws_ok('select public.logistics_inventory()', '42501', null, 'without the power there is no inventory');
select throws_ok('select 1 from public.items', '42501', null, 'nor its table');
select throws_ok('select 1 from public.loans', '42501', null, 'nor the loans');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008002", "role": "authenticated"}';
select is((public.logistics_inventory() ->> 'edits')::boolean, false, 'view alone doesn''t edit');
select is(jsonb_path_query_first(public.logistics_inventory(), '$.items[*] ? (@.code == "T80-001").lent'), '3'::jsonb, 'what came back is not lent');
select is(jsonb_path_query_array(public.logistics_inventory(), '$.items[*] ? (@.code == "T80-001").who[*].name'),
  '["Team Volt", "borrower80"]'::jsonb, 'who has it, the latest first, an account by its name of today');
select is(jsonb_path_query_first(public.logistics_inventory(), '$.items[*] ? (@.code == "T80-001").who[0].since'), '"2026-12-08"'::jsonb, 'since the day it was in Algeria');
select ok(not jsonb_path_query_first(public.logistics_inventory(), '$.items[*] ? (@.code == "T80-001")') ? 'description', 'an empty description isn''t sent');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008001", "role": "authenticated"}';
select is((public.logistics_inventory() ->> 'edits')::boolean, true, 'edit does');
reset role;

-- An account that goes takes nothing of the club with it.
delete from auth.users where id = '00000000-0000-7000-8000-000000008004';
select is((select b.person::text || ' ' || l.name from public.loans l join public.borrowers b on b.id = l.borrower where l.id = '00000000-0000-7000-8000-0000000080b2'), '00000000-0000-7000-8000-000000008004 An old name', 'a loan stays when the borrower''s account goes');
insert into public.items (id, code, name, total, created_by) values
  ('00000000-0000-7000-8000-0000000080a3', 'T80-003', 'Added by 02', 2, '00000000-0000-7000-8000-000000008002');
delete from auth.users where id = '00000000-0000-7000-8000-000000008002';
select is((select count(*)::int from public.items where code = 'T80-003' and created_by = '00000000-0000-7000-8000-000000008002'), 1, 'an item stays when who added it goes');
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000080f1', 'f80', 'T80-003.jpg', 'image/jpeg', 5, 'item_photo', '00000000-0000-7000-8000-000000008003');
update public.items set photo = '00000000-0000-7000-8000-0000000080f1' where code = 'T80-003';
delete from auth.users where id = '00000000-0000-7000-8000-000000008003';
select is((select photo from public.items where code = 'T80-003'), '00000000-0000-7000-8000-0000000080f1'::uuid, 'and so does the photo they sent');
select is((select owner from public.files where drive_id = 'f80'), '00000000-0000-7000-8000-000000008003'::uuid, 'which is still theirs');

set local role service_role;
select is(public.item_photo_set('00000000-0000-7000-8000-000000008001', '00000000-0000-7000-8000-0000000080a1', null),
  '{"before": ["e80", "v80"]}'::jsonb, 'taken away');
reset role;

select * from finish();
rollback;
