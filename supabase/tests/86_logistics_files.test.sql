-- pgTAP tests: a sheet added to the inventory and taken back (P9.10), 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(51);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000086' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Editor Eightysix'), ('02', 'Viewer Eightysix'), ('03', 'Member Eightysix'), ('04', 'Other Eightysix')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008601', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008602', 'inventory', true, false),
  ('00000000-0000-7000-8000-000000008604', 'inventory', true, true);
insert into public.items (id, code, name, total, description) values
  ('00000000-0000-7000-8000-0000000086a1', 'T86-001', 'Uno 86', 5, 'Its own words'),
  ('00000000-0000-7000-8000-0000000086a2', 'T86-002', 'Batteries 86', 2, null),
  ('00000000-0000-7000-8000-0000000086a3', 'T86-003', 'Gone 86', 1, null);
update public.items set removed_at = now() where id = '00000000-0000-7000-8000-0000000086a3';

create function pg_temp.me(n text) returns void language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', '00000000-0000-7000-8000-0000000086' || n, 'role', 'authenticated')::text, true); $$;
create function pg_temp.f(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000086f' || n)::uuid $$;
create function pg_temp.i(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000086a' || n)::uuid $$;
create function pg_temp.of(c text) returns public.items language sql security definer as $$ select * from public.items where code = c and removed_at is null $$;
create function pg_temp.cat(i public.items) returns public.item_categories language sql security definer as $$ select * from public.item_categories c where c.id = i.category $$;
create function pg_temp.named(n text) returns bigint language sql security definer as $$ select count(*) from public.item_categories where name = n $$;

select ok(not has_function_privilege('anon', f, 'execute'), 'not for a visitor: ' || f)
  from unnest(array['public.stock_file_add(uuid, text, jsonb, jsonb, integer)', 'public.stock_file(uuid)', 'public.stock_file_undo(uuid)']) f;
select ok(not has_table_privilege(r, t, 'select, insert, update, delete'), t || ' is closed to ' || r)
  from unnest(array['anon', 'authenticated', 'service_role']) r, unnest(array['public.stock_files', 'public.stock_file_items']) t;

set local role authenticated;
select pg_temp.me('03');
select throws_ok($$ select public.stock_file_add(pg_temp.f('1'), 'a.csv', '[{"item":"00000000-0000-7000-8000-0000000086a1","n":1}]', '[]', 0) $$, '42501', null, 'a member adds nothing');
select throws_ok($$ select public.stock_file(pg_temp.f('1')) $$, '42501', null, 'and sees no file');
select throws_ok($$ select public.stock_file_undo(pg_temp.f('1')) $$, '42501', null, 'and undoes none');
select pg_temp.me('02');
select throws_ok($$ select public.stock_file_add(pg_temp.f('1'), 'a.csv', '[{"item":"00000000-0000-7000-8000-0000000086a1","n":1}]', '[]', 0) $$, '42501', null, 'who only looks adds nothing');

select pg_temp.me('01');
-- What isn't a sheet.
select throws_ok(format('select public.stock_file_add(pg_temp.f(''1''), ''a.csv'', %L, %L, 0)', r, c), '22023', null, why)
  from (values
    ('[]', '[]', 'no rows'),
    ('[{"item":"00000000-0000-7000-8000-0000000086a1"}]', '[]', 'a row without a number'),
    ('[{"item":"00000000-0000-7000-8000-0000000086a1","n":-1}]', '[]', 'fewer than none'),
    ('[{"item":"00000000-0000-7000-8000-0000000086a1","n":1},{"item":"00000000-0000-7000-8000-0000000086a1","n":1}]', '[]', 'the same item twice'),
    ('[{"code":"X86-1","n":1}]', '[]', 'a new one without a name'),
    ('[{"code":"X86-1","name":"X","n":1}]', '[{"code":"X","name":"Ex"}]', 'a category with one letter')) t (r, c, why);
-- The inventory isn't what the check saw.
select is(public.stock_file_add(pg_temp.f('1'), 'a.csv', r::jsonb, c::jsonb, 0), '{"changed": true}'::jsonb, why)
  from (values
    ('[{"item":"00000000-0000-7000-8000-0000000086a3","n":1}]', '[]', 'the item is gone'),
    ('[{"code":"t86-001","name":"Another","n":1}]', '[]', 'the code is taken'),
    ('[{"code":"X86-1","name":"X","n":1}]', '[{"code":"X86","name":"sensors"}]', 'the category''s name is taken'),
    ('[{"code":"X86-1","name":"X","n":1}]', '[{"code":"SEN","name":"X86"}]', 'the category''s letters are taken'),
    ('[{"code":"X86-1","name":"X","n":1,"category":"Q86"}]', '[]', 'the category is gone'),
    ('[{"item":"00000000-0000-7000-8000-0000000086a1","n":999999}]', '[]', 'more than an item holds')) t (r, c, why);
select throws_ok($$ select public.stock_file(pg_temp.f('1')) $$, 'P0002', null, 'and nothing was added');

-- A real one.
create temp table got as select public.stock_file_add(pg_temp.f('1'), ' stock 86.xlsx ', $j$[
  {"item":"00000000-0000-7000-8000-0000000086a1","n":10,"description":"From the file"},
  {"code":"P86-001","name":" PLA   filament ","category":"P86","n":4},
  {"item":"00000000-0000-7000-8000-0000000086a2","n":0,"description":"18650"},
  {"code":"SEN-860","name":"Flame","category":"sen","n":8,"description":"KY-026"}]$j$,
  '[{"code":"P86","name":"Printing 86"}]', 2) as x;
select is(jsonb_array_length(x -> 'items'), 4, 'answers each row''s item') from got;
select is(x -> 'items' ->> 0, pg_temp.i('1')::text, 'in the order of the sheet') from got;
select is((pg_temp.of('T86-001')).total, 15, 'its count goes to the item');
select is((pg_temp.of('T86-001')).description, 'Its own words', 'which keeps its description');
select is((pg_temp.of('T86-002')).description, '18650', 'an empty one is filled');
select is((pg_temp.of('P86-001')).name, 'PLA filament', 'a new item, cut clean');
select is((pg_temp.cat(pg_temp.of('P86-001'))).name, 'Printing 86', 'in its new category');
select is((pg_temp.cat(pg_temp.of('SEN-860'))).code, 'SEN', 'or in one there was');
select is(public.item_history(pg_temp.i('1')) -> 0 ->> 'note', 'stock 86.xlsx', 'the history names the file');
select is(public.item_history(pg_temp.i('1')) -> 0 ->> 'file', pg_temp.f('1')::text, 'and leads to it');
select is(public.item_history(pg_temp.i('2')), '[]'::jsonb, 'nothing added is nothing told');
select is(public.stock_file_add(pg_temp.f('1'), 'stock 86.xlsx', '[{"item":"00000000-0000-7000-8000-0000000086a1","n":10}]', '[]', 0) -> 'items', x -> 'items', 'asked again, it is added once') from got;
select pg_temp.me('02');
select is(public.stock_file(pg_temp.f('1')), '{"id":"00000000-0000-7000-8000-0000000086f1","name":"stock 86.xlsx","categories":["Printing 86"],"left_out":2,"undone":false,"made":2,"added_to":2}'::jsonb, 'who may look sees what it added');

-- Undo.
reset role;
insert into public.borrowers (id, name) values ('00000000-0000-7000-8000-0000000086c1', 'Volt 86');
insert into public.loans (id, borrower, name) values ('00000000-0000-7000-8000-0000000086b1', '00000000-0000-7000-8000-0000000086c1', 'Volt 86');
insert into public.loan_items (loan, item, lent, back) select '00000000-0000-7000-8000-0000000086b1', (pg_temp.of('SEN-860')).id, 3, 1;
set local role authenticated;
select pg_temp.me('04');
select is(public.stock_file_undo(pg_temp.f('1')), '{"missing":[{"name":"Flame","n":2}],"lent":true}'::jsonb, 'what is lent holds it back');
reset role;
update public.loan_items set back = 3 where loan = '00000000-0000-7000-8000-0000000086b1';
set local role authenticated;
select lives_ok($$ select public.item_write_off((pg_temp.of('SEN-860')).id, 1, 'burned') $$, 'one is written off');
select is(public.stock_file_undo(pg_temp.f('1')) -> 'lent', 'false'::jsonb, 'what was written off holds it back too');
select lives_ok($$ select public.item_add_to((pg_temp.of('SEN-860')).id, 3, null, null) $$, 'more came since');
select is(public.stock_file_undo(pg_temp.f('1')), '{}'::jsonb, 'then it is taken back');
select is((pg_temp.of('T86-001')).total, 5, 'the counts as before');
select is((pg_temp.of('SEN-860')).total, 2, 'what was added since stays');
select ok((pg_temp.of('P86-001')).id is null, 'its new item goes');
select is(pg_temp.named('Printing 86'), 0::bigint, 'with its empty category');
select is(public.item_history(pg_temp.i('1')) -> 0 ->> 'kind', 'undone', 'the history says so');
select is(public.stock_file(pg_temp.f('1')) -> 'undone', 'true'::jsonb, 'and so does the file');
select is(public.stock_file_undo(pg_temp.f('1')), '{}'::jsonb, 'twice is once');

select * from finish();
rollback;
