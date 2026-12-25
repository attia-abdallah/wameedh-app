-- pgTAP tests: a loan from an earlier day, what happened to an item, and a take back corrected (P9.04 to P9.06), 25 Dec.
begin;
create extension if not exists pgtap with schema extensions;
select plan(77);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000120' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'onetwenty' || n || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Editor Onetwenty'), ('02', 'Viewer Onetwenty'), ('03', 'Member Onetwenty'), ('04', 'Both Onetwenty')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000012001', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000012002', 'inventory', true, false),
  ('00000000-0000-7000-8000-000000012002', 'pardon_loan', true, true),
  ('00000000-0000-7000-8000-000000012004', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000012004', 'pardon_loan', true, true);
insert into public.items (id, code, name, total) values
  ('00000000-0000-7000-8000-0000000120a1', 'T120-001', 'Uno 120', 10),
  ('00000000-0000-7000-8000-0000000120a2', 'T120-002', 'Tracker 120', 8),
  ('00000000-0000-7000-8000-0000000120a3', 'T120-003', 'Motor 120', 4);

create function pg_temp.me(n text) returns void language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', '00000000-0000-7000-8000-0000000120' || n, 'role', 'authenticated')::text, true); $$;
create function pg_temp.i(k int) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000120a' || k)::uuid $$;
create function pg_temp.mv(k int) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000121' || lpad(k::text, 2, '0'))::uuid $$;
create function pg_temp.line(k int, n int, broken int default null, gone int default null, why text default null) returns jsonb language sql as
$$ select jsonb_build_array(jsonb_strip_nulls(jsonb_build_object('item', pg_temp.i(k), 'n', n, 'broken', broken, 'gone', gone, 'why', why))) $$;
create function pg_temp.loan(k int) returns uuid language sql security definer as $$ select loan from public.item_events where move = pg_temp.mv(k) limit 1 $$;
-- [in all, out now] of an item.
create function pg_temp.now(k int) returns int[] language sql security definer as
$$ select array[i.total, app.is_out(i.id)] from public.items i where i.id = pg_temp.i(k) $$;
create function pg_temp.today() returns date language sql as $$ select (now() at time zone 'Africa/Algiers')::date $$;
create function pg_temp.lend(k int, lines jsonb, day date default null, back date default null, who text default 'Volt 120') returns jsonb language sql as
$$ select public.loan_lend(pg_temp.mv(k), jsonb_build_object('name', who), lines, null, null, back, null, day) $$;
create function pg_temp.back(k int, of_loan int, lines jsonb, note text default null) returns jsonb language sql as
$$ select public.loan_take_back(pg_temp.mv(k), pg_temp.loan(of_loan), lines, note) $$;
create function pg_temp.correct(k int, of_move int, lines jsonb) returns jsonb language sql as
$$ select public.loan_correct(pg_temp.mv(k), pg_temp.mv(of_move), lines) $$;
-- As if a press was made some minutes ago.
create function pg_temp.older(k int) returns void language sql security definer as
$$ update public.item_events set made = made - interval '5 minutes' where move = pg_temp.mv(k) $$;
create function pg_temp.kinds(k int) returns jsonb language sql security definer as
$$ select jsonb_agg(jsonb_build_array(kind, n, note) order by kind) from public.item_events where move = pg_temp.mv(k) $$;
create function pg_temp.row(k int) returns jsonb language sql as
$$ select h from jsonb_array_elements(public.loans_history()) h where h ->> 'move' = pg_temp.mv(k)::text $$;

-- Who may.
select ok(not has_function_privilege('anon', 'public.loan_correct(uuid, uuid, jsonb)', 'execute'), 'a visitor corrects nothing');
select ok(not has_function_privilege('anon', 'public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text, date)', 'execute'), 'and lends nothing');
select ok(not has_function_privilege('authenticated', 'app.back_lines(jsonb)', 'execute')
      and not has_function_privilege('authenticated', 'app.back_counts(uuid)', 'execute')
      and not has_function_privilege('authenticated', 'app.loan_ends(uuid, uuid, uuid, jsonb, text)', 'execute'), 'the shared parts are not for the app');

-- Lent on an earlier day.
set local role authenticated;
select pg_temp.me('01');
select throws_ok($$ select pg_temp.lend(1, pg_temp.line(1, 1), pg_temp.today() + 1) $$, '22023', null, 'not lent tomorrow');
select throws_ok($$ select pg_temp.lend(1, pg_temp.line(1, 1), '1999-12-31') $$, '22023', null, 'nor in another century');
select throws_ok($$ select pg_temp.lend(1, pg_temp.line(1, 1), pg_temp.today() - 5, pg_temp.today() - 6) $$, '22023', null, 'not back before the day it was lent');
select ok(pg_temp.lend(1, pg_temp.line(1, 1), pg_temp.today() - 5, pg_temp.today() - 5) ? 'loan', 'back the same day is fine, even when that day is over');
select ok(pg_temp.lend(2, pg_temp.line(1, 2)) ? 'loan', 'lent today');
select ok(pg_temp.lend(3, pg_temp.line(2, 3), pg_temp.today() - 5) ? 'loan', 'then another, on the same earlier day');
select ok(pg_temp.lend(4, pg_temp.line(3, 1), pg_temp.today() - 9, null, 'Older 120') ? 'loan', 'and one before both');
select is((select jsonb_agg(l ->> 'since' order by l ->> 'since') from jsonb_array_elements(public.logistics_loans() -> 'loans') l where l ->> 'name' like '%120'),
  jsonb_build_array(pg_temp.today() - 9, pg_temp.today() - 5, pg_temp.today() - 5, pg_temp.today()), 'since is the day it was lent');
select is((select jsonb_agg(h -> 'items' -> 0 ->> 'n' order by at) from jsonb_array_elements(public.loans_history()) with ordinality x (h, at) where h ->> 'who' like '%120'),
  '["2", "3", "1", "1"]'::jsonb, 'the history goes by the day; on one day, the last written is first');
select is((select h ->> 'on' from jsonb_array_elements(public.item_history(pg_temp.i(2))) h where h ->> 'kind' = 'lent'), (pg_temp.today() - 5)::text, 'the item says that day too');
select lives_ok($$ select public.loan_undo(pg_temp.mv(4)) $$, 'one entered for an earlier day can be undone right after');
reset role;
select is((select count(*)::int from public.borrowers where name = 'Older 120'), 0, 'and leaves nothing');
set local role authenticated;
select is(public.loan_lend(pg_temp.mv(5), '{"name": "Volt 120"}', pg_temp.line(3, 1), null, null, null, null) ? 'loan', true, 'without a day, as the app asked before');
select is((select l ->> 'since' from jsonb_array_elements(public.logistics_loans() -> 'loans') l where l ->> 'id' = pg_temp.loan(5)::text), pg_temp.today()::text, 'it is today');

-- What happened to an item.
select ok(pg_temp.lend(10, pg_temp.line(1, 4) || pg_temp.line(2, 5)) ? 'loan', 'four and five lent');
select throws_ok($$ select pg_temp.back(11, 10, pg_temp.line(1, 1, 2)) $$, '22023', null, 'no more broken than came back');
select throws_ok($$ select pg_temp.back(11, 10, pg_temp.line(1, 0)) $$, '22023', null, 'something happened at least');
select throws_ok($$ select pg_temp.back(11, 10, pg_temp.line(1, -1, 0, 3)) $$, '22023', null, 'nothing below zero');
select throws_ok($$ select pg_temp.back(11, 10, pg_temp.line(1, 1) || pg_temp.line(1, 1)) $$, '22023', null, 'each item once');
select throws_ok($$ select pg_temp.back(11, 10, pg_temp.line(1, 1, 0, 1)) $$, '42501', null, 'without the power, nothing is pardoned');
select is(pg_temp.now(1), array[10, 7], 'and nothing of it is saved');
select is(pg_temp.back(11, 10, pg_temp.line(1, 2) || pg_temp.line(2, 5, 1, null, ' Burned ')) ? 'loan', true, 'two back; five back, one of them broken');
select is(pg_temp.now(1), array[10, 5], 'two are in the cabinet again');
select is(pg_temp.now(2), array[7, 3], 'the broken one left the stock, the others are back');
select is(pg_temp.kinds(11), '[["back", 2, null], ["back", 5, null], ["written_off", 1, "Burned"]]'::jsonb, 'the reason goes with what broke');
select is(pg_temp.back(11, 10, pg_temp.line(1, 2)) ? 'loan', true, 'the same press again');
select is(pg_temp.now(1), array[10, 5], 'does nothing more');
select is((select h -> 'who' from jsonb_array_elements(public.loans_history()) h where h ->> 'kind' = 'written_off' and h ->> 'note' = 'Burned'), '"Volt 120"'::jsonb, 'the history says from whom it broke');
select lives_ok($$ select public.loan_undo(pg_temp.mv(11)) $$, 'one Undo');
select is(array[pg_temp.now(1), pg_temp.now(2)], array[array[10, 7], array[8, 8]], 'takes all of it back');
select pg_temp.me('04');
select is(pg_temp.back(12, 10, pg_temp.line(1, 1, 1, 2, 'Lost') || pg_temp.line(2, 3, null, null, 'Scratched')) ? 'loan', true, 'with the power: broken and gone at once');
select is(array[pg_temp.now(1), pg_temp.now(2)], array[array[7, 4], array[8, 5]], 'three left the stock and the loan; three came back');
select is(pg_temp.kinds(12), '[["back", 1, null], ["back", 3, "Scratched"], ["pardoned", 2, "Lost"], ["written_off", 1, "Lost"]]'::jsonb, 'each with its own words');
select is(pg_temp.back(13, 10, pg_temp.line(1, 1, 0, 1)), jsonb_build_object('short', jsonb_build_array(jsonb_build_object('item', pg_temp.i(1), 'n', 1))), 'back and gone together, no more than is out');
select lives_ok($$ select public.loan_undo(pg_temp.mv(12)) $$, 'undone');
select is(array[pg_temp.now(1), pg_temp.now(2)], array[array[10, 7], array[8, 8]], 'as before');
select pg_temp.me('02');
select throws_ok($$ select pg_temp.back(13, 10, pg_temp.line(1, 1)) $$, '42501', null, 'who only sees takes nothing back');
select is(public.loan_pardon(pg_temp.mv(14), pg_temp.loan(10), pg_temp.line(1, 1), 'Lost at the event') ? 'loan', true, 'but pardons, on its own as before');
select is(pg_temp.kinds(14), '[["pardoned", 1, "Lost at the event"]]'::jsonb, 'with the reason');
select lives_ok($$ select public.loan_undo(pg_temp.mv(14)) $$, 'and undoes it');

-- A take back corrected: marked 2, 1 came back.
select pg_temp.me('01');
select ok(pg_temp.lend(20, pg_temp.line(3, 3), null, null, 'Amina 120') ? 'loan', 'three lent, none left');
select ok(pg_temp.back(21, 20, pg_temp.line(3, 3)) ? 'loan', 'all marked as back');
select pg_temp.older(20), pg_temp.older(21);
select is((select l from jsonb_array_elements(public.logistics_loans() -> 'loans') l where l ->> 'name' = 'Amina 120'), null, 'the loan is over');
select is(pg_temp.row(21) -> 'items' -> 0, jsonb_build_object('item', pg_temp.i(3), 'name', 'Motor 120', 'n', 3, 'now', 3, 'can', 3), 'its line says how many can be corrected');
select pg_temp.me('02');
select throws_ok($$ select pg_temp.correct(22, 21, pg_temp.line(3, 1)) $$, '42501', null, 'who only sees corrects nothing');
select pg_temp.me('04');
select throws_ok($$ select pg_temp.correct(22, 21, pg_temp.line(3, 3)) $$, '22023', null, 'the same number is no correction');
select throws_ok($$ select pg_temp.correct(22, 21, pg_temp.line(3, 4)) $$, '22023', null, 'nor a higher one');
select throws_ok($$ select pg_temp.correct(22, 21, pg_temp.line(3, -1)) $$, '22023', null, 'nor below zero');
select throws_ok($$ select pg_temp.correct(22, 21, pg_temp.line(1, 0)) $$, '22023', null, 'nor an item it did not have');
select throws_ok($$ select pg_temp.correct(22, 20, pg_temp.line(3, 1)) $$, 'P0002', null, 'only a take back');
select ok(pg_temp.correct(22, 21, pg_temp.line(3, 1)) ? 'loan', 'someone else corrects it, any time later');
select is(pg_temp.now(3), array[4, 3], 'two are out again');
select is((select l -> 'items' -> 0 ->> 'n' from jsonb_array_elements(public.logistics_loans() -> 'loans') l where l ->> 'name' = 'Amina 120'), '2', 'the loan is open again');
select ok(pg_temp.correct(22, 21, pg_temp.line(3, 1)) ? 'loan', 'the same press again');
select is(pg_temp.now(3), array[4, 3], 'does nothing more');
select is(pg_temp.row(21) -> 'items' -> 0, jsonb_build_object('item', pg_temp.i(3), 'name', 'Motor 120', 'n', 3, 'now', 1, 'can', 1), 'the first line stays as it was written');
select is((select jsonb_build_array(h -> 'by', h -> 'of', h -> 'items' -> 0 -> 'n', h -> 'who') from jsonb_array_elements(public.loans_history()) h where h ->> 'kind' = 'corrected'),
  jsonb_build_array('Both Onetwenty', pg_temp.today(), 2, 'Amina 120'), 'and the correction has its own, with who and when');
select is((select jsonb_agg(h -> 'items' -> 0 -> 'n') from jsonb_array_elements(public.borrower_page((select (l ->> 'borrower')::uuid from jsonb_array_elements(public.logistics_loans() -> 'loans') l where l ->> 'name' = 'Amina 120')) -> 'back') h), '[1]'::jsonb, 'the borrower''s page says what really came back');
select is((select jsonb_build_array(h -> 'n', h -> 'of') from jsonb_array_elements(public.item_history(pg_temp.i(3))) h where h ->> 'kind' = 'corrected'), jsonb_build_array(2, pg_temp.today()), 'the item''s history too');
select pg_temp.me('01');
select throws_ok($$ select public.loan_undo(pg_temp.mv(22)) $$, 'P0002', null, 'someone else''s is not mine to undo');
select pg_temp.me('04');
select lives_ok($$ select public.loan_undo(pg_temp.mv(22)) $$, 'a correction is undone right after');
select is(pg_temp.now(3), array[4, 1], 'all three are back');
select ok(pg_temp.correct(23, 21, pg_temp.line(3, 2)) ? 'loan', 'one corrected');
select ok(pg_temp.back(24, 20, pg_temp.line(3, 1)) ? 'loan', 'then it came back after all');
select throws_ok($$ select public.loan_undo(pg_temp.mv(23)) $$, '22023', null, 'the correction can not be undone any more');

-- Not in the cabinet any more.
select ok(pg_temp.lend(25, pg_temp.line(3, 2), null, null, 'Next 120') ? 'loan', 'two of the three are lent again');
select is(pg_temp.correct(26, 21, pg_temp.line(3, 0)), jsonb_build_object('short', jsonb_build_array(jsonb_build_object('item', pg_temp.i(3), 'n', 1))), 'only one can be corrected');
select is(pg_temp.now(3), array[4, 3], 'and nothing changed');

-- An account since: the loan is theirs, and so is what is corrected.
select isnt(public.borrower_link((select (l ->> 'borrower')::uuid from jsonb_array_elements(public.logistics_loans() -> 'loans') l where l ->> 'name' = 'Next 120'), '00000000-0000-7000-8000-000000012003'), null, 'linked');
select ok(pg_temp.back(27, 25, pg_temp.line(3, 2, 1)) ? 'loan', 'two back, one broken');
select is(pg_temp.correct(28, 27, pg_temp.line(3, 0)), jsonb_build_object('short', jsonb_build_array(jsonb_build_object('item', pg_temp.i(3), 'n', 1))), 'what was written off stays so');
select ok(pg_temp.correct(28, 27, pg_temp.line(3, 1)) ? 'loan', 'the other one is with them still');
select throws_ok($$ select public.loan_undo(pg_temp.mv(27)) $$, '22023', null, 'the take back is not undone under its correction');
select pg_temp.me('03');
select is((select l -> 'items' -> 0 ->> 'n' from jsonb_array_elements(public.my_loans() -> 'loans') l), '1', 'their account shows it');

select * from finish();
rollback;
