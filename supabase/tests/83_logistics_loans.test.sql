-- pgTAP tests: lending, taking back, pardoning and undoing (P9.04, P9.05), 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(70);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000083' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Lender Eightythree'), ('02', 'Viewer Eightythree'), ('03', 'Member Eightythree'), ('04', 'Ilyes Eightythree'), ('05', 'Pardoner Eightythree')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008301', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008302', 'inventory', true, false),
  ('00000000-0000-7000-8000-000000008305', 'inventory', true, false),
  ('00000000-0000-7000-8000-000000008305', 'pardon_loan', true, true);
insert into public.items (id, code, name, total) values
  ('00000000-0000-7000-8000-0000000083a1', 'T83-001', 'Uno 83', 15),
  ('00000000-0000-7000-8000-0000000083a2', 'T83-002', 'Line tracking 83', 5),
  ('00000000-0000-7000-8000-0000000083a3', 'T83-003', 'Motor 83', 2);

create function pg_temp.me(n text) returns void language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', '00000000-0000-7000-8000-0000000083' || n, 'role', 'authenticated')::text, true); $$;
create function pg_temp.lines(a int, b int default null, c int default null) returns jsonb language sql as
$$ select jsonb_agg(jsonb_build_object('item', '00000000-0000-7000-8000-0000000083a' || k, 'n', n) order by k)
     from (values (1, a), (2, b), (3, c)) x (k, n) where n is not null $$;
create function pg_temp.out(k int) returns int language sql security definer as
$$ select app.is_out(('00000000-0000-7000-8000-0000000083a' || k)::uuid) $$;
create function pg_temp.total(k int) returns int language sql security definer as
$$ select total from public.items where id = ('00000000-0000-7000-8000-0000000083a' || k)::uuid $$;
create function pg_temp.mv(k int) returns uuid language sql immutable as
$$ select ('00000000-0000-7000-8000-0000000083d' || k)::uuid $$;
create function pg_temp.loan(k int) returns uuid language sql security definer as
$$ select loan from public.item_events where move = pg_temp.mv(k) limit 1 $$;
create function pg_temp.lend(k int, who jsonb, what jsonb, what_for text default null, back date default null, said text default null) returns jsonb language sql as
$$ select public.loan_lend(pg_temp.mv(k), who, what, what_for, null, back, said) $$;

-- Who may.
select ok(not has_function_privilege('anon', 'public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text, date)', 'execute'), 'a visitor lends nothing');
select ok(not has_function_privilege('anon', 'public.loan_take_back(uuid, uuid, jsonb, text)', 'execute'), 'takes nothing back');
select ok(not has_function_privilege('anon', 'public.loan_pardon(uuid, uuid, jsonb, text)', 'execute'), 'pardons nothing');
select ok(not has_function_privilege('anon', 'public.loan_undo(uuid)', 'execute'), 'and undoes nothing');
select ok(not has_function_privilege('authenticated', 'app.loan_ends(uuid, uuid, uuid, jsonb, text)', 'execute'), 'the shared part is not for the app');
set local role service_role;
select throws_ok('select 1 from public.borrowers', '42501', null, 'the server reaches no borrower');
reset role;
set local role authenticated;
select pg_temp.me('03');
select throws_ok('select 1 from public.borrowers', '42501', null, 'nor does the app');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', pg_temp.lines(1)) $$, '42501', null, 'a member lends nothing');
select pg_temp.me('02');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', pg_temp.lines(1)) $$, '42501', null, 'nor who only sees the inventory');

-- Lending.
select pg_temp.me('01');
select throws_ok($$ select pg_temp.lend(1, '{"name": " "}', pg_temp.lines(1)) $$, '22023', null, 'to someone with a name');
select throws_ok($$ select pg_temp.lend(1, '{"person": "00000000-0000-7000-8000-00000000830f"}', pg_temp.lines(1)) $$, 'P0002', null, 'or an account that exists');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', '[]') $$, '22023', null, 'one item at least');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', pg_temp.lines(0)) $$, '22023', null, 'one of it at least');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', pg_temp.lines(1) || pg_temp.lines(2)) $$, '22023', null, 'each item once');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', '[{"item": "00000000-0000-7000-8000-0000000083af", "n": 1}]') $$, 'P0002', null, 'only what is in the inventory');
select throws_ok($$ select pg_temp.lend(1, '{"name": "Volt 83"}', pg_temp.lines(1), null, '2020-01-01') $$, '22023', null, 'not back before today');
select is(pg_temp.lend(1, '{"name": "Volt 83"}', pg_temp.lines(16, 5, 3)),
  '{"short": [{"item": "00000000-0000-7000-8000-0000000083a1", "n": 15}, {"item": "00000000-0000-7000-8000-0000000083a3", "n": 2}]}'::jsonb, 'fewer in the cabinet: how many there are');
reset role;
select is((select count(*)::int from public.borrowers where name = 'Volt 83'), 0, 'and nothing is written');
set local role authenticated;
select ok(pg_temp.lend(1, '{"name": " Volt   83 ", "phone": "0555 12 34 56"}', pg_temp.lines(3, 2), ' Hack  It 83 ', '2099-01-23', ' Careful ') ? 'loan', 'lent');
select is(pg_temp.out(1), 3, 'three are out');
select is(pg_temp.lend(1, '{"name": "Volt 83", "phone": "0555 12 34 56"}', pg_temp.lines(3, 2)) ->> 'loan', pg_temp.loan(1)::text, 'the same press again answers the same loan');
select is(pg_temp.out(1), 3, 'and lends nothing more');
reset role;
select is((select array[l.name, l.purpose, l.note, b.phone] from public.loans l join public.borrowers b on b.id = l.borrower where l.id = pg_temp.loan(1)),
  array['Volt 83', 'Hack It 83', 'Careful', '0555 12 34 56'], 'tidied');
select is((select jsonb_agg(jsonb_build_array(kind, n, who, note) order by n desc) from public.item_events where move = pg_temp.mv(1)),
  '[["lent", 3, "Volt 83", "Hack It 83"], ["lent", 2, "Volt 83", "Hack It 83"]]'::jsonb, 'one line for each item in the history');
select is((select count(*)::int from app.audit_log where old::text like '%0555 12 34 56%' or new::text like '%0555 12 34 56%'), 0, 'the number is not in the audit log');
set local role authenticated;
select ok(pg_temp.lend(2, '{"name": "volt 83", "phone": "0555123456"}', pg_temp.lines(1)) ? 'loan', 'the same name and number');
select ok(pg_temp.lend(3, '{"person": "00000000-0000-7000-8000-000000008304"}', pg_temp.lines(2)) ? 'loan', 'to an account');
select ok(pg_temp.lend(4, '{"person": "00000000-0000-7000-8000-000000008304"}', pg_temp.lines(1)) ? 'loan', 'twice');
reset role;
select is((select count(*)::int from public.borrowers where app.plain(name) = 'volt 83'), 1, 'is the same borrower');
select is((select count(*)::int from public.borrowers where person = '00000000-0000-7000-8000-000000008304'), 1, 'one row for an account');
set local role authenticated;

-- Taking back.
select pg_temp.me('02');
select throws_ok($$ select public.loan_take_back(pg_temp.mv(5), pg_temp.loan(1), pg_temp.lines(1), null) $$, '42501', null, 'who only sees takes nothing back');
select pg_temp.me('01');
select throws_ok($$ select public.loan_take_back(pg_temp.mv(5), '00000000-0000-7000-8000-00000000830f', pg_temp.lines(1), null) $$, 'P0002', null, 'a loan that exists');
select is(public.loan_take_back(pg_temp.mv(5), pg_temp.loan(1), pg_temp.lines(4, 1, 1), null),
  '{"short": [{"item": "00000000-0000-7000-8000-0000000083a1", "n": 3}, {"item": "00000000-0000-7000-8000-0000000083a3", "n": 0}]}'::jsonb, 'no more than they hold');
select is(public.loan_take_back(pg_temp.mv(5), pg_temp.loan(1), pg_temp.lines(2, 2), ' One is scratched ') ->> 'loan', pg_temp.loan(1)::text, 'a part comes back');
select is(pg_temp.out(1), 5, 'the rest stays lent');
select is(public.loan_take_back(pg_temp.mv(5), pg_temp.loan(1), pg_temp.lines(2, 2), null) ->> 'loan', pg_temp.loan(1)::text, 'the same press again');
select is(pg_temp.out(1), 5, 'takes nothing more');
select is(pg_temp.total(1), 15, 'the stock is as it was');

-- Undo of a take back.
select pg_temp.me('02');
select throws_ok($$ select public.loan_undo(pg_temp.mv(5)) $$, 'P0002', null, 'only who did it undoes it');
select pg_temp.me('01');
select lives_ok($$ select public.loan_undo(pg_temp.mv(5)) $$, 'undone');
select is(pg_temp.out(1), 7, 'they are lent again');
select throws_ok($$ select public.loan_undo(pg_temp.mv(5)) $$, 'P0002', null, 'once');
select ok(public.loan_take_back(pg_temp.mv(5), pg_temp.loan(1), pg_temp.lines(2, 2), 'One is scratched') ? 'loan', 'taken back again');
select ok(pg_temp.lend(6, '{"name": "Quick 83"}', pg_temp.lines(null, 4)) ? 'loan', 'and lent to someone else');
select throws_ok($$ select public.loan_undo(pg_temp.mv(5)) $$, '22023', null, 'too late to undo: they left the cabinet');
select is(pg_temp.out(2), 4, 'nothing half done');

-- Undo of a lend.
select throws_ok($$ select public.loan_undo(pg_temp.mv(1)) $$, '22023', null, 'a loan something came back of stays');
select lives_ok($$ select public.loan_undo(pg_temp.mv(6)) $$, 'a lend undone');
select is(pg_temp.out(2), 0, 'back in the cabinet');
reset role;
select is((select count(*)::int from public.borrowers where name = 'Quick 83'), 0, 'who borrowed nothing isn''t kept');
select is((select count(*)::int from public.item_events where move = pg_temp.mv(6)), 0, 'nor in the history');
update public.item_events set made = made - interval '3 minutes' where move = pg_temp.mv(2);
set local role authenticated;
select throws_ok($$ select public.loan_undo(pg_temp.mv(2)) $$, 'P0002', null, 'two minutes after, it stays');

-- Pardoning.
select throws_ok($$ select public.loan_pardon(pg_temp.mv(7), pg_temp.loan(1), pg_temp.lines(1), null) $$, '42501', null, 'lending isn''t pardoning');
select pg_temp.me('05');
select throws_ok($$ select public.loan_take_back(pg_temp.mv(8), pg_temp.loan(1), pg_temp.lines(1), null) $$, '42501', null, 'nor pardoning taking back');
select is(public.loan_pardon(pg_temp.mv(7), pg_temp.loan(1), pg_temp.lines(2), null),
  '{"short": [{"item": "00000000-0000-7000-8000-0000000083a1", "n": 1}]}'::jsonb, 'no more than they hold');
select ok(public.loan_pardon(pg_temp.mv(7), pg_temp.loan(1), pg_temp.lines(1), ' burned ') ? 'loan', 'pardoned');
select is(array[pg_temp.total(1), pg_temp.out(1)], array[14, 4], 'it leaves the stock and the borrower');
select lives_ok($$ select public.loan_undo(pg_temp.mv(7)) $$, 'undone');
select is(array[pg_temp.total(1), pg_temp.out(1)], array[15, 5], 'as if it never was');
select ok(public.loan_pardon(pg_temp.mv(7), pg_temp.loan(1), pg_temp.lines(1), 'burned') ? 'loan', 'and again');
reset role;
select is((select array[kind, n::text, who, note] from public.item_events where move = pg_temp.mv(7)), array['pardoned', '1', 'Volt 83', 'burned'], 'the reason is in the history');
delete from public.person_powers where person = '00000000-0000-7000-8000-000000008305' and power = 'pardon_loan';
set local role authenticated;
select throws_ok($$ select public.loan_undo(pg_temp.mv(7)) $$, '42501', null, 'without the power any more, no undo');

-- What the inventory's own forms count.
select pg_temp.me('01');
reset role;
select is((public.item_photo_file('00000000-0000-7000-8000-000000008304', '00000000-0000-7000-8000-0000000083a1')), null, 'no photo, no file');
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000083f1', 'f83', 'T83-001.jpg', 'image/jpeg', 5, 'item_photo', '00000000-0000-7000-8000-000000008301');
update public.items set photo = '00000000-0000-7000-8000-0000000083f1' where code = 'T83-001';
set local role service_role;
select is(public.item_photo_file('00000000-0000-7000-8000-000000008304', '00000000-0000-7000-8000-0000000083a1') ->> 'file', 'f83', 'who holds an item sees its photo');
-- The public list shows it to everyone with an account, so here it is hidden there (P9.11).
reset role;
insert into public.components (item, hidden) values ('00000000-0000-7000-8000-0000000083a1', true);
set local role service_role;
select is(public.item_photo_file('00000000-0000-7000-8000-000000008303', '00000000-0000-7000-8000-0000000083a1'), null, 'who doesn''t, no');
reset role;
select is((select jsonb_agg(w -> 'borrower' is not null) from jsonb_path_query((select public.logistics_inventory()), '$.items[*] ? (@.code == "T83-001").who[*]') w), '[true, true, true]'::jsonb, 'each holder leads to their page');

-- Merging categories moves the items of a loan too.
insert into public.item_categories (id, code, name) values
  ('00000000-0000-7000-8000-0000000083e1', 'TEA', 'First 83'), ('00000000-0000-7000-8000-0000000083e2', 'TEB', 'Second 83');
update public.items set category = '00000000-0000-7000-8000-0000000083e1' where code like 'T83-%';
set local role authenticated;
select lives_ok($$ select public.item_category_merge('00000000-0000-7000-8000-0000000083e1', '00000000-0000-7000-8000-0000000083e2') $$, 'two categories become one');
reset role;
select is((select count(*)::int from public.items where category = '00000000-0000-7000-8000-0000000083e2'), 3, 'with all its items');
select is((select count(*)::int from public.item_categories where id = '00000000-0000-7000-8000-0000000083e1'), 0, 'and the first goes');
select is((select count(*)::int from public.items where total < app.is_out(id)), 0, 'never more out than there are');

select * from finish();
rollback;
