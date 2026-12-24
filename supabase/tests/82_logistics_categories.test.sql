-- pgTAP tests: the inventory's categories (P9.08), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(23);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000082' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'editor82'), ('02', 'viewer82')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008201', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008202', 'inventory', true, false);
insert into public.item_categories (id, code, name) values
  ('00000000-0000-7000-8000-0000000082c1', 'A82', 'First 82'), ('00000000-0000-7000-8000-0000000082c2', 'B82', 'Second 82');
insert into public.items (id, code, name, category, total) values
  ('00000000-0000-7000-8000-0000000082a1', 'A82-001', 'One 82', '00000000-0000-7000-8000-0000000082c1', 2),
  ('00000000-0000-7000-8000-0000000082a2', 'B82-001', 'Two 82', '00000000-0000-7000-8000-0000000082c2', 2);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008202", "role": "authenticated"}';
select throws_ok($$ select public.item_category_save(null, 'X', 'XX') $$, '42501', null, 'seeing isn''t adding');
select throws_ok($$ select public.item_category_merge('00000000-0000-7000-8000-0000000082c1', '00000000-0000-7000-8000-0000000082c2') $$, '42501', null, 'nor merging');
select throws_ok($$ select public.item_category_remove('00000000-0000-7000-8000-0000000082c1') $$, '42501', null, 'nor removing');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000008201", "role": "authenticated"}';
select ok(public.item_category_save(null, ' 3D  printing 82 ', '3dp') ? 'id', 'a new one');
reset role;
select is((select name from public.item_categories where code = '3DP'), '3D printing 82', 'cut clean, its letters in capitals');
set local role authenticated;
select is(public.item_category_save(null, 'first 82', 'ZZ') - 'id', '{"taken": "name", "name": "First 82", "code": "A82"}'::jsonb, 'a name already there is said');
select is(public.item_category_save(null, 'New 82', 'a82') - 'id', '{"taken": "code", "name": "First 82", "code": "A82"}'::jsonb, 'and letters already there');
select throws_ok($$ select public.item_category_save(null, ' ', 'ZZ') $$, '22023', null, 'a name is needed');
select throws_ok($$ select public.item_category_save(null, 'New 82', 'Z') $$, '22023', null, 'two letters at least');
select throws_ok($$ select public.item_category_save(null, 'New 82', '12') $$, '22023', null, 'not only digits');
select throws_ok($$ select public.item_category_save(gen_random_uuid(), 'New 82', 'ZZ') $$, 'P0002', null, 'one that isn''t there can''t change');
select ok(public.item_category_save('00000000-0000-7000-8000-0000000082c1', 'FIRST 82', 'F82') ? 'id', 'renamed, to its own name too');
select is(public.item_save(null, 'After 82', '00000000-0000-7000-8000-0000000082c1', null, 1, null, null) ->> 'code', 'F82-001', 'the next item starts with the new letters');
reset role;
select is((select code from public.items where name = 'One 82'), 'A82-001', 'the one there keeps its code');
set local role authenticated;

select throws_ok($$ select public.item_category_remove('00000000-0000-7000-8000-0000000082c1') $$, '23503', null, 'one with items stays');
select throws_ok($$ select public.item_category_merge('00000000-0000-7000-8000-0000000082c1', '00000000-0000-7000-8000-0000000082c1') $$, '22023', null, 'not into itself');
select throws_ok($$ select public.item_category_merge('00000000-0000-7000-8000-0000000082c1', gen_random_uuid()) $$, 'P0002', null, 'nor into nothing');
select lives_ok($$ select public.item_category_merge('00000000-0000-7000-8000-0000000082c1', '00000000-0000-7000-8000-0000000082c2') $$, 'merged');
reset role;
select is((select count(*)::int || ' ' || min(code) from public.items where category = '00000000-0000-7000-8000-0000000082c2'), '3 A82-001', 'its items moved, with their codes');
select is((select count(*)::int from public.item_categories where id = '00000000-0000-7000-8000-0000000082c1'), 0, 'and it is gone');
set local role authenticated;
select public.item_remove(i) from unnest(array['00000000-0000-7000-8000-0000000082a1', '00000000-0000-7000-8000-0000000082a2']::uuid[]) i;
select throws_ok($$ select public.item_category_remove('00000000-0000-7000-8000-0000000082c2') $$, '23503', null, 'one item is still there');
reset role;
update public.items set removed_at = now() where name = 'After 82';
set local role authenticated;
select lives_ok($$ select public.item_category_remove('00000000-0000-7000-8000-0000000082c2') $$, 'an empty one goes, whatever was removed from it');
select throws_ok($$ select public.item_category_remove('00000000-0000-7000-8000-0000000082c2') $$, 'P0002', null, 'once');
reset role;

select * from finish();
rollback;
