-- pgTAP tests: an item's page, adding and editing one (P9.02, P9.03), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(64);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000081' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'editor81'), ('02', 'viewer81'), ('03', 'member81')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008101', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008102', 'inventory', true, false);
insert into public.item_categories (id, code, name) values ('00000000-0000-7000-8000-0000000081c1', 'T81', 'Tests 81');

-- What the tables hold, for these tests only: the app's role can't read them.
create function pg_temp.it(c text) returns public.items language sql security definer
as $$ select * from public.items where code = c and removed_at is null $$;
create function pg_temp.saved(item text, name text, code text, total int, fields jsonb default null, category uuid default '00000000-0000-7000-8000-0000000081c1')
returns jsonb language sql as $$ select public.item_save((pg_temp.it(item)).id, name, category, code, total, null, fields) $$;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008103", "role": "authenticated"}';
select throws_ok($$ select public.item_save(null, 'X', null, null, 1, null, null) $$, '42501', null, 'without the power nothing is added');
select throws_ok($$ select public.item_add_to(gen_random_uuid(), 1, null, null) $$, '42501', null, 'nor added to');
select throws_ok($$ select public.item_write_off(gen_random_uuid(), 1, 'x') $$, '42501', null, 'nor written off');
select throws_ok($$ select public.item_remove(gen_random_uuid()) $$, '42501', null, 'nor removed');
select throws_ok($$ select public.item_history(gen_random_uuid()) $$, '42501', null, 'nor read');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008102", "role": "authenticated"}';
select throws_ok($$ select public.item_save(null, 'X', null, null, 1, null, null) $$, '42501', null, 'seeing isn''t changing');
select throws_ok('select 1 from public.item_events', '42501', null, 'the history''s table is out of reach');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008101", "role": "authenticated"}';
select is(pg_temp.saved(null, '  Arduino   Uno 81 ', null, 15) ->> 'code', 'T81-001', 'the category''s first code');
select is(pg_temp.saved(null, 'ESP32 81', null, 6) ->> 'code', 'T81-002', 'then the next one');
select is(pg_temp.saved(null, 'Far 81', 't81-040', 0) ->> 'code', 'T81-040', 'one typed by hand, in capitals');
select is(pg_temp.saved(null, 'After far 81', null, 1) ->> 'code', 'T81-041', 'the next one goes on from the last');
select is(public.item_save(null, 'Loose 81', null, null, 1, null, null) ->> 'code', 'ITM-001', 'without a category it has a code too');
select is(pg_temp.saved(null, 'Shelf 81', 'BOX 7', 1) ->> 'code', 'BOX 7', 'any code can be typed');
select is(pg_temp.saved(null, 'After the box 81', null, 1) ->> 'code', 'T81-042', 'one of another kind isn''t counted');
select throws_ok($$ select pg_temp.saved(null, '  ', null, 1) $$, '22023', null, 'a name is needed');
select throws_ok($$ select pg_temp.saved(null, 'Minus 81', null, -1) $$, '22023', null, 'never fewer than none');
select throws_ok($$ select pg_temp.saved(null, 'Nowhere 81', null, 1, null, gen_random_uuid()) $$, '23503', null, 'a category that is there');
select is(pg_temp.saved(null, 'arduino uno 81', null, 1) - 'id', '{"taken": "name", "name": "Arduino Uno 81", "code": "T81-001"}'::jsonb, 'a name already there is said, not added');
select is(pg_temp.saved(null, 'Another 81', 't81-002', 1) - 'id', '{"taken": "code", "name": "ESP32 81", "code": "T81-002"}'::jsonb, 'and so is a code');
select is(jsonb_path_exists(public.logistics_inventory(), '$.items[*] ? (@.name == "Another 81")'), false, 'nothing was added');

-- The fields of its own (R78).
select ok(pg_temp.saved('T81-001', 'Arduino Uno 81', null, null, '[{"name": " Datasheet ", "value": " ww1.microchip.com "}, {"name": "", "value": " "}, {"name": "Shelf"}]') ? 'id', 'an item takes fields of its own');
select is((pg_temp.it('T81-001')).fields, '[{"name": "Datasheet", "value": "ww1.microchip.com"}, {"name": "Shelf", "value": ""}]'::jsonb, 'cut clean, the empty row left out');
select throws_ok($$ select pg_temp.saved('T81-001', 'Arduino Uno 81', null, null, '[{"value": "of what?"}]') $$, '22023', null, 'a value needs its name');
select throws_ok($$ select pg_temp.saved('T81-001', 'Arduino Uno 81', null, null, '{"a": 1}') $$, '22023', null, 'and they are a list');
select is(jsonb_path_query_first(public.logistics_inventory(), '$.items[*] ? (@.code == "T81-001").fields[0].name'), '"Datasheet"'::jsonb, 'the inventory brings them');
select ok(not jsonb_path_query_first(public.logistics_inventory(), '$.items[*] ? (@.code == "T81-002")') ? 'fields', 'and nothing when there are none');

-- Changing one.
select is(pg_temp.saved('T81-002', 'ESP32 81', null, null) ->> 'code', 'T81-002', 'its own name isn''t in the way, and its code stays');
select is(pg_temp.saved('T81-002', 'Arduino Uno 81', null, null) ->> 'taken', 'name', 'another one''s name is');
select is(pg_temp.saved('T81-002', 'ESP32 81', 'T81-001', null) ->> 'taken', 'code', 'and another one''s code');
select throws_ok($$ select public.item_save(gen_random_uuid(), 'Gone 81', null, null, 1, null, null) $$, 'P0002', null, 'one that isn''t there can''t change');

reset role;
insert into public.borrowers (id, name) values ('00000000-0000-7000-8000-0000000081c1', 'Team Volt');
insert into public.loans (id, borrower, name) values ('00000000-0000-7000-8000-0000000081b1', '00000000-0000-7000-8000-0000000081c1', 'Team Volt');
insert into public.loan_items (loan, item, lent, back) select '00000000-0000-7000-8000-0000000081b1', id, 4, 1 from public.items where code = 'T81-001';
set local role authenticated;
select is(pg_temp.saved('T81-001', 'Arduino Uno 81', null, 2), '{"lent": 3}'::jsonb, 'never fewer than are lent');
select ok(pg_temp.saved('T81-001', 'Arduino Uno 81', null, 14) ? 'id', 'counted again');
select ok(pg_temp.saved('T81-001', 'Arduino Uno 81', null, 14) ? 'id', 'the same number again');

-- The same code (R131).
select ok(public.item_add_to((pg_temp.it('T81-002')).id, 15, 'Two cores', '[{"name": "Volts", "value": "3.3"}]') ? 'id', 'added to the item that has the code');
select is((select total::text || ' ' || name || ' ' || description || ' ' || (fields -> 0 ->> 'name') from pg_temp.it('T81-002')), '21 ESP32 81 Two cores Volts', 'its name stays, what was empty is filled');
select ok(public.item_add_to((pg_temp.it('T81-002')).id, 1, 'Other words', '[{"name": "X", "value": "y"}]') ? 'id', 'and once more');
select is((select description || ' ' || (fields -> 0 ->> 'name') from pg_temp.it('T81-002')), 'Two cores Volts', 'what it had is kept');
select throws_ok($$ select public.item_add_to((pg_temp.it('T81-002')).id, null, null, null) $$, '22023', null, 'with how many');

-- Written off.
select throws_ok($$ select public.item_write_off((pg_temp.it('T81-001')).id, 1, '  ') $$, '22023', null, 'a reason is needed');
select throws_ok($$ select public.item_write_off((pg_temp.it('T81-001')).id, 12, 'Burnt') $$, '22023', null, 'only what is in the cabinet');
select throws_ok($$ select public.item_write_off((pg_temp.it('T81-001')).id, 0, 'Burnt') $$, '22023', null, 'one at least');
select lives_ok($$ select public.item_write_off((pg_temp.it('T81-001')).id, 1, ' Burnt at the open day ') $$, 'one is written off');
select is((pg_temp.it('T81-001')).total, 13, 'the stock follows');
select is(jsonb_path_query_array(public.item_history((pg_temp.it('T81-001')).id), '$[*].kind'), '["written_off", "counted", "added"]'::jsonb, 'the history, the latest first, the same count not in it');
select is(public.item_history((pg_temp.it('T81-001')).id) -> 0 ->> 'note', 'Burnt at the open day', 'with the reason');
select is(public.item_history((pg_temp.it('T81-001')).id) -> 1 ->> 'was', '15', 'and how many there were');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008102", "role": "authenticated"}';
select is(public.item_history((pg_temp.it('T81-001')).id) -> 0 ->> 'by', 'editor81', 'who only sees reads who did it');

-- Removed.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008101", "role": "authenticated"}';
select throws_ok($$ select public.item_remove((pg_temp.it('T81-001')).id) $$, '22023', null, 'not while some are lent');
select lives_ok($$ select public.item_remove((pg_temp.it('T81-002')).id) $$, 'nothing lent: removed');
select throws_ok($$ select public.item_remove((pg_temp.it('T81-002')).id) $$, 'P0002', null, 'once');
select ok(not jsonb_path_exists(public.logistics_inventory(), '$.items[*] ? (@.code == "T81-002")'), 'out of the inventory');
select is(pg_temp.saved(null, 'ESP32 81', 'T81-002', 1) ->> 'code', 'T81-002', 'its name and code are free again');
reset role;
select is((select count(*)::int from public.item_events e join public.items i on i.id = e.item where i.code = 'T81-002' and i.removed_at is not null), 3, 'its history stays');

-- The server, before a new item's photo.
set local role service_role;
select is(public.item_photo_place('00000000-0000-7000-8000-000000008101', null), '', 'a photo can be sent before its item is there');
select is(public.item_photo_place('00000000-0000-7000-8000-000000008102', null), null, 'by who may add it');
select lives_ok($$ select id from public.files where drive_id = 'T81-none' $$, 'the server can look whether a sent photo is a file of the club');
select throws_ok($$ select id from public.items $$, '42501', null, 'the server reads no item itself');
select throws_ok($$ update public.items set photo = null $$, '42501', null, 'nor changes one: item_photo_set does');
select throws_ok($$ select id from public.item_events $$, '42501', null, 'nor the history');
select throws_ok($$ select id from public.item_categories $$, '42501', null, 'nor the categories');
select throws_ok($$ select id from public.loans $$, '42501', null, 'nor the loans');
select throws_ok($$ select item from public.loan_items $$, '42501', null, 'nor what is lent');
reset role;

delete from auth.users where id = '00000000-0000-7000-8000-000000008101';
select is((select count(*)::int from public.item_events e join public.items i on i.id = e.item where i.code = 'T81-001'), 3, 'the history stays when the account goes');
select ok(not has_function_privilege('anon', 'public.item_save(uuid, text, uuid, text, integer, text, jsonb)', 'execute'), 'a visitor adds nothing');

select * from finish();
rollback;
