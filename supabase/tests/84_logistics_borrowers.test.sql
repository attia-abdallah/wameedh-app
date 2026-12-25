-- pgTAP tests: the loans, their history, a borrower and one's own loans (P9.06, P9.07, P9.09), 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(52);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000084' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Lender Eightyfour'), ('02', 'Viewer Eightyfour'), ('03', 'Member Eightyfour'), ('04', 'Ilyès Eightyfour')) as u (n, name);
update public.profiles set username = 'ilyes84' where id = '00000000-0000-7000-8000-000000008404';
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008401', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008402', 'inventory', true, false);
insert into public.items (id, code, name, total) values
  ('00000000-0000-7000-8000-0000000084a1', 'T84-001', 'Uno 84', 15),
  ('00000000-0000-7000-8000-0000000084a2', 'T84-002', 'Motor 84', 5);
-- Three loans: one late, one older, one just made; and one that is over.
insert into public.borrowers (id, person, name, phone) values
  ('00000000-0000-7000-8000-0000000084c1', null, 'Volt 84', '0555 84 84 84'),
  ('00000000-0000-7000-8000-0000000084c2', '00000000-0000-7000-8000-000000008404', 'An old name', null);
insert into public.loans (id, borrower, name, purpose, back_by, note, lent_by, lent_at) values
  ('00000000-0000-7000-8000-0000000084b1', '00000000-0000-7000-8000-0000000084c1', 'Volt 84', 'Hack It 84', null, 'Between us', '00000000-0000-7000-8000-000000008401', now() - interval '20 days'),
  ('00000000-0000-7000-8000-0000000084b2', '00000000-0000-7000-8000-0000000084c2', 'An old name', null, current_date - 2, null, '00000000-0000-7000-8000-000000008401', now() - interval '10 days'),
  ('00000000-0000-7000-8000-0000000084b3', '00000000-0000-7000-8000-0000000084c2', 'An old name', 'A demo', current_date + 9, 'Between us', '00000000-0000-7000-8000-000000008401', now() - interval '1 day'),
  ('00000000-0000-7000-8000-0000000084b4', '00000000-0000-7000-8000-0000000084c1', 'Volt 84', 'Robotics', null, null, '00000000-0000-7000-8000-000000008401', now() - interval '40 days');
insert into public.loan_items (loan, item, lent, back, pos) values
  ('00000000-0000-7000-8000-0000000084b1', '00000000-0000-7000-8000-0000000084a1', 3, 1, 2),
  ('00000000-0000-7000-8000-0000000084b1', '00000000-0000-7000-8000-0000000084a2', 1, 0, 1),
  ('00000000-0000-7000-8000-0000000084b2', '00000000-0000-7000-8000-0000000084a1', 1, 0, 1),
  ('00000000-0000-7000-8000-0000000084b3', '00000000-0000-7000-8000-0000000084a1', 2, 0, 1),
  ('00000000-0000-7000-8000-0000000084b4', '00000000-0000-7000-8000-0000000084a1', 2, 2, 1);
insert into public.item_events (item, kind, n, who, note, by, at, move, loan) values
  ('00000000-0000-7000-8000-0000000084a1', 'lent', 3, 'Volt 84', 'Hack It 84', '00000000-0000-7000-8000-000000008401', now() - interval '20 days', '00000000-0000-7000-8000-0000000084d1', '00000000-0000-7000-8000-0000000084b1'),
  ('00000000-0000-7000-8000-0000000084a2', 'lent', 1, 'Volt 84', 'Hack It 84', '00000000-0000-7000-8000-000000008401', now() - interval '20 days', '00000000-0000-7000-8000-0000000084d1', '00000000-0000-7000-8000-0000000084b1'),
  ('00000000-0000-7000-8000-0000000084a1', 'back', 1, 'Volt 84', 'Scratched', '00000000-0000-7000-8000-000000008401', now() - interval '5 days', '00000000-0000-7000-8000-0000000084d2', '00000000-0000-7000-8000-0000000084b1'),
  ('00000000-0000-7000-8000-0000000084a1', 'back', 1, 'Volt 84', null, '00000000-0000-7000-8000-000000008401', now() - interval '30 days', '00000000-0000-7000-8000-0000000084d3', '00000000-0000-7000-8000-0000000084b4'),
  ('00000000-0000-7000-8000-0000000084a1', 'pardoned', 1, 'Volt 84', 'burned', '00000000-0000-7000-8000-000000008401', now() - interval '29 days', '00000000-0000-7000-8000-0000000084d4', '00000000-0000-7000-8000-0000000084b4'),
  ('00000000-0000-7000-8000-0000000084a2', 'written_off', 1, null, 'cracked', '00000000-0000-7000-8000-000000008401', now() - interval '2 days', '00000000-0000-7000-8000-0000000084d5', null),
  ('00000000-0000-7000-8000-0000000084a2', 'counted', 6, null, null, '00000000-0000-7000-8000-000000008401', now() - interval '60 days', '00000000-0000-7000-8000-0000000084d6', null);

create function pg_temp.me(n text) returns void language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', '00000000-0000-7000-8000-0000000084' || n, 'role', 'authenticated')::text, true); $$;

select ok(not has_function_privilege('anon', f, 'execute'), 'not for a visitor: ' || f)
  from unnest(array['public.logistics_loans()', 'public.loans_history()', 'public.borrower_page(uuid)', 'public.borrowers_find(text)',
                    'public.borrower_link(uuid, uuid)', 'public.loan_purposes()', 'public.my_loans()']) f;

set local role authenticated;
select pg_temp.me('03');
select throws_ok('select public.logistics_loans()', '42501', null, 'a member doesn''t see the loans');
select throws_ok('select public.loans_history()', '42501', null, 'nor the history');
select throws_ok($$ select public.borrower_page('00000000-0000-7000-8000-0000000084c1') $$, '42501', null, 'nor a borrower');
select throws_ok($$ select public.borrowers_find('volt') $$, '42501', null, 'nor who borrows');
select throws_ok('select public.loan_purposes()', '42501', null, 'nor what for');
select throws_ok($$ select public.borrower_link('00000000-0000-7000-8000-0000000084c1', '00000000-0000-7000-8000-000000008403') $$, '42501', null, 'and links nothing');

-- P9.06.
select pg_temp.me('02');
select is(jsonb_path_query_array(public.logistics_loans(), '$.loans[*].name'), '["Ilyès Eightyfour", "Volt 84", "Ilyès Eightyfour"]'::jsonb, 'late first, then the oldest, an account by its name of today');
select is(array[public.logistics_loans() ->> 'edits', public.logistics_loans() ->> 'pardons'], array['false', 'false'], 'who only sees may do nothing');
select is(jsonb_path_query_array(public.logistics_loans(), '$.loans[1].items[*].n'), '[1, 2]'::jsonb, 'what is still out, in the order it was lent');
select is(jsonb_path_query_first(public.logistics_loans(), '$.loans[1].lent_by'), '"Lender Eightyfour"'::jsonb, 'and who lent it');
select ok(public.logistics_loans()::text not like '%0555%', 'no phone number in the list');
select ok(public.loans_history()::text not like '%0555%', 'nor in the history');
select is(jsonb_path_query_array(public.loans_history(), '$[*] ? (@.by == "Lender Eightyfour").kind'), '["written_off", "back", "lent", "pardoned", "back"]'::jsonb, 'the latest first, without the counting');
select is(jsonb_path_query_array(public.loans_history(), '$[*] ? (@.kind == "lent" && @.who == "Volt 84").items[*].name'), '["Motor 84", "Uno 84"]'::jsonb, 'one row for what was done at once');
select is(jsonb_path_query_first(public.loans_history(), '$[*] ? (@.kind == "lent" && @.who == "Volt 84").note'), '"Between us"'::jsonb, 'with its note');
select is(jsonb_path_query_first(public.loans_history(), '$[*] ? (@.kind == "written_off" && @.by == "Lender Eightyfour").note'), '"cracked"'::jsonb, 'and why it was written off');

-- P9.07.
select throws_ok($$ select public.borrower_page('00000000-0000-7000-8000-0000000084cf') $$, 'P0002', null, 'a borrower who exists');
select is(public.borrower_page('00000000-0000-7000-8000-0000000084c1') ->> 'phone', '0555 84 84 84', 'the number of someone without an account');
select is((public.borrower_page('00000000-0000-7000-8000-0000000084c1') ->> 'account')::boolean, false, 'who has none');
select is(jsonb_array_length(public.borrower_page('00000000-0000-7000-8000-0000000084c1') -> 'loans'), 1, 'what they hold');
select is(jsonb_path_query_array(public.borrower_page('00000000-0000-7000-8000-0000000084c1'), '$.closed[*].purpose'), '["Robotics"]'::jsonb, 'what is over');
select is(jsonb_path_query_array(public.borrower_page('00000000-0000-7000-8000-0000000084c1'), '$.back[*].kind'), '["back", "pardoned", "back"]'::jsonb, 'and what came back or won''t');
select is(jsonb_array_length(public.borrower_page('00000000-0000-7000-8000-0000000084c2') -> 'loans'), 2, 'all of an account''s loans');
select ok(not public.borrower_page('00000000-0000-7000-8000-0000000084c2') ? 'phone', 'an account''s number is on its own page');

-- Choosing who.
select throws_ok($$ select public.borrowers_find('volt') $$, '42501', null, 'only who lends searches');
select pg_temp.me('01');
select is(public.borrowers_find('i'), '[]'::jsonb, 'from two letters');
select is(jsonb_path_query_array(public.borrowers_find('ilyes'), '$[*] ? (@.username == "ilyes84").name'), '["Ilyès Eightyfour"]'::jsonb, 'whatever the accents');
select is(jsonb_path_query_array(public.borrowers_find('@ilyes84'), '$[*].name'), '["Ilyès Eightyfour"]'::jsonb, 'or by username');
select is(jsonb_path_query_array(public.borrowers_find('volt 84'), '$[*].phone'), '["0555 84 84 84"]'::jsonb, 'or who borrowed before without an account');
select is((public.logistics_loans() ->> 'edits')::boolean, true, 'who edits may lend');
select is(jsonb_typeof(public.loan_purposes()), 'array', 'what for');

-- One's own.
select is(public.my_loans(), '{"held": false, "loans": []}'::jsonb, 'who never borrowed');
select pg_temp.me('04');
select is(jsonb_path_query_array(public.my_loans(), '$.loans[*].items[*].n'), '[1, 2]'::jsonb, 'mine, late first');
select ok(public.my_loans()::text not like '%Between us%', 'without logistics'' note');
select throws_ok($$ select public.borrower_page('00000000-0000-7000-8000-0000000084c2') $$, '42501', null, 'my page in logistics isn''t mine to see');
select pg_temp.me('03');
select is(public.my_loans(), '{"held": false, "loans": []}'::jsonb, 'nobody sees another''s');

-- The account came later.
select pg_temp.me('02');
select throws_ok($$ select public.borrower_link('00000000-0000-7000-8000-0000000084c1', '00000000-0000-7000-8000-000000008403') $$, '42501', null, 'who only sees links nothing');
select pg_temp.me('01');
select throws_ok($$ select public.borrower_link('00000000-0000-7000-8000-0000000084c2', '00000000-0000-7000-8000-000000008403') $$, '22023', null, 'an account isn''t linked again');
select throws_ok($$ select public.borrower_link('00000000-0000-7000-8000-0000000084c1', '00000000-0000-7000-8000-00000000840f') $$, 'P0002', null, 'to an account that exists');
select is(public.borrower_link('00000000-0000-7000-8000-0000000084c1', '00000000-0000-7000-8000-000000008403'), '00000000-0000-7000-8000-0000000084c1'::uuid, 'linked');
select ok(not public.borrower_page('00000000-0000-7000-8000-0000000084c1') ? 'phone', 'the number written down goes');
select pg_temp.me('03');
select is(jsonb_array_length(public.my_loans() -> 'loans'), 1, 'and the loans are theirs');
reset role;
insert into public.borrowers (id, name, phone) values ('00000000-0000-7000-8000-0000000084c3', 'Ilyes', '0666');
update public.loans set borrower = '00000000-0000-7000-8000-0000000084c3' where id = '00000000-0000-7000-8000-0000000084b3';
set local role authenticated;
select pg_temp.me('01');
select is(public.borrower_link('00000000-0000-7000-8000-0000000084c3', '00000000-0000-7000-8000-000000008404'), '00000000-0000-7000-8000-0000000084c2'::uuid, 'someone who already borrows with their account');
select is(jsonb_array_length(public.borrower_page('00000000-0000-7000-8000-0000000084c2') -> 'loans'), 2, 'has it all in one place');
reset role;
select is((select count(*)::int from public.borrowers where id = '00000000-0000-7000-8000-0000000084c3'), 0, 'and the other row goes');

select * from finish();
rollback;
