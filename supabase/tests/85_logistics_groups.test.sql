-- pgTAP tests: groups that borrow, written in Lend or teams of the app (P9.04, P9.07, P9.09), 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(45);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000085' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Lender Eightyfive'), ('02', 'Viewer Eightyfive'), ('03', 'Lead Eightyfive'), ('04', 'Mate Eightyfive'), ('05', 'Other Eightyfive')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000008501', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000008502', 'inventory', true, false);
insert into public.items (id, code, name, total) values ('00000000-0000-7000-8000-0000000085a1', 'T85-001', 'Uno 85', 15);

create function pg_temp.me(n text) returns void language sql as
$$ select set_config('request.jwt.claims', jsonb_build_object('sub', '00000000-0000-7000-8000-0000000085' || n, 'role', 'authenticated')::text, true); $$;
create function pg_temp.lend(k int, who jsonb, n int default 1) returns jsonb language sql as
$$ select public.loan_lend(('00000000-0000-7000-8000-0000000085d' || k)::uuid, who, jsonb_build_array(jsonb_build_object('item', '00000000-0000-7000-8000-0000000085a1', 'n', n)), 'A demo', null, null, null) $$;
create function pg_temp.named(called text) returns uuid language sql security definer as
$$ select id from public.borrowers where name = called and grouped $$;
create function pg_temp.names(who jsonb) returns jsonb language sql as
$$ select jsonb_path_query_array(who, '$.members[*].name') $$;
create function pg_temp.group85(extra jsonb default '[]') returns jsonb language sql as
$$ select '{"name": " Line  follower 85 ", "members": [{"name": "Samir  Hadj"}, {"person": "00000000-0000-7000-8000-000000008503", "lead": true}, {"person": "00000000-0000-7000-8000-000000008504"}]}'::jsonb
     || case when extra = '[]' then '{}' else jsonb_build_object('members', extra) end $$;

select ok(not has_function_privilege('anon', 'public.borrower_group_save(uuid, text, jsonb)', 'execute'), 'a visitor changes no group');
select ok(not has_function_privilege('authenticated', 'app.set_members(uuid, jsonb)', 'execute'), 'nor the app by itself');
set local role service_role;
select throws_ok('select 1 from public.borrower_members', '42501', null, 'the server reads no members');
reset role;
set local role authenticated;
select pg_temp.me('03');
select throws_ok('select 1 from public.borrower_members', '42501', null, 'nor does the app');
select throws_ok($$ select pg_temp.lend(1, pg_temp.group85()) $$, '42501', null, 'a member lends to no group');

-- Written in Lend.
select pg_temp.me('01');
select throws_ok($$ select pg_temp.lend(1, pg_temp.group85('[{"name": " "}]')) $$, '22023', null, 'each member has a name');
select throws_ok($$ select pg_temp.lend(1, pg_temp.group85('[{"person": "00000000-0000-7000-8000-000000008503"}, {"person": "00000000-0000-7000-8000-000000008503"}]')) $$, '22023', null, 'and is there once');
select throws_ok($$ select pg_temp.lend(1, pg_temp.group85('[{"name": "A", "lead": true}, {"name": "B", "lead": true}]')) $$, '22023', null, 'one lead');
select throws_ok($$ select pg_temp.lend(1, pg_temp.group85('[{"person": "00000000-0000-7000-8000-00000000850f"}]')) $$, 'P0002', null, 'an account that exists');
select ok(pg_temp.named('Line follower 85') is null, 'and nothing is written');
select ok(pg_temp.lend(1, pg_temp.group85(), 2) ? 'loan', 'lent to a new group');
select ok(pg_temp.lend(1, pg_temp.group85(), 2) ? 'loan', 'the same press again');
select is((select count(*)::int from jsonb_array_elements(public.borrowers_find('follower 85'))), 1, 'makes one group');
select is(pg_temp.names(public.borrowers_find('follower 85') -> 0), '["Lead Eightyfive", "Samir Hadj", "Mate Eightyfive"]'::jsonb, 'found with who is in it, the lead first');
select ok(pg_temp.lend(2, '{"name": "Only a name 85", "members": []}') ? 'loan', 'a name is enough');
select ok(pg_temp.lend(3, jsonb_build_object('borrower', pg_temp.named('Line follower 85'))) ? 'loan', 'and again to the same one');
select is((select o.n from (select (i ->> 'lent')::int as n from jsonb_array_elements(public.logistics_inventory() -> 'items') i where i ->> 'code' = 'T85-001') o), 4, 'counted once, not for each member');
select is(public.borrower_page(pg_temp.named('Line follower 85')) -> 'grouped', 'true'::jsonb, 'its page says it is a group');
select is(public.borrower_page(pg_temp.named('Line follower 85')) -> 'fixed', 'false'::jsonb, 'changed here');
select throws_ok($$ select public.borrower_link(pg_temp.named('Line follower 85'), '00000000-0000-7000-8000-000000008505') $$, '22023', null, 'a group isn''t linked to an account');

-- Everyone in it sees the loan, and nobody else.
select pg_temp.me('04');
select is(jsonb_path_query_array(public.my_loans(), '$.loans[*].team'), '["Line follower 85", "Line follower 85"]'::jsonb, 'a member sees what the group has');
select ok((public.my_loans() -> 'held')::boolean, 'My loans is there for them');
select pg_temp.me('05');
select is(public.my_loans(), '{"held": false, "loans": []}'::jsonb, 'someone else doesn''t');

-- Edit the group.
select pg_temp.me('02');
select throws_ok($$ select public.borrower_group_save(pg_temp.named('Line follower 85'), 'X', '[]') $$, '42501', null, 'who only sees changes no group');
select pg_temp.me('01');
select throws_ok($$ select public.borrower_group_save(pg_temp.named('Line follower 85'), ' ', '[]') $$, '22023', null, 'it keeps a name');
select throws_ok($$ select public.borrower_group_save('00000000-0000-7000-8000-00000000850f', 'X', '[]') $$, 'P0002', null, 'a group that exists');
select lives_ok($$ select public.borrower_group_save(pg_temp.named('Line follower 85'), 'Follower 85', '[{"person": "00000000-0000-7000-8000-000000008505", "lead": true}]') $$, 'a new name and other people');
select ok(public.logistics_loans()::text like '%"Follower 85"%', 'the loans say its new name');
select pg_temp.me('04');
select is(public.my_loans(), '{"held": false, "loans": []}'::jsonb, 'who left doesn''t see it any more');
select pg_temp.me('05');
select is(jsonb_array_length(public.my_loans() -> 'loans'), 2, 'who joined does');
select pg_temp.me('01');
select is(jsonb_path_query_array(public.borrowers_find('other eightyfive'), '$[*].name'), '["Other Eightyfive"]'::jsonb, 'a member is found as themselves');

-- A number to call for whoever has no account; an account has its own profile.
select lives_ok($$ select public.borrower_group_save(pg_temp.named('Follower 85'), 'Follower 85',
  '[{"name": "Samir Hadj", "phone": " 0555 12 34 56 ", "lead": true}, {"person": "00000000-0000-7000-8000-000000008505", "phone": "0555"}]') $$, 'the lead has a number');
select is(jsonb_path_query_array(public.borrower_page(pg_temp.named('Follower 85')), '$.members[*].phone'), '["0555 12 34 56"]'::jsonb, 'kept for who has no account only');
select throws_ok($$ select public.borrower_group_save(pg_temp.named('Follower 85'), 'Follower 85', jsonb_build_array(jsonb_build_object('name', 'A', 'phone', repeat('5', 41)))) $$, '22023', null, 'not a story');
select pg_temp.me('05');
select ok(public.my_loans()::text not like '%0555%', 'who is in the group doesn''t read it');
select pg_temp.me('01');

-- What phases 2 and 6 will do: their teams and projects in app.loan_groups, and nothing else.
reset role;
create temporary table teams85 (id uuid, name text, members jsonb);
grant select on teams85 to public;
insert into teams85 values ('00000000-0000-7000-8000-0000000085e1', 'Team Volt 85',
  '[{"person": "00000000-0000-7000-8000-000000008504", "name": "Mate Eightyfive"}, {"person": "00000000-0000-7000-8000-000000008503", "name": "Lead Eightyfive", "lead": true}]');
create or replace function app.loan_groups() returns table (source text, id uuid, name text, about text, members jsonb)
language sql stable security definer set search_path = '' as
$$ select 'team', t.id, t.name, 'Hack It 85', t.members from pg_temp.teams85 t $$;
set local role authenticated;
select pg_temp.me('01');
select is(public.borrowers_find('volt 85') -> 0 ->> 'event', 'Hack It 85', 'a team of the app is found by itself');
select ok(pg_temp.lend(4, '{"source": "team", "id": "00000000-0000-7000-8000-0000000085e1"}') ? 'loan', 'and lent to');
select throws_ok($$ select pg_temp.lend(5, '{"source": "team", "id": "00000000-0000-7000-8000-0000000085e9"}') $$, 'P0002', null, 'one that is there');
select is(pg_temp.names(public.borrower_page(pg_temp.named('Team Volt 85'))), '["Lead Eightyfive", "Mate Eightyfive"]'::jsonb, 'its page has its people, the lead first');
select is(jsonb_array_length(public.borrowers_find('volt 85')), 1, 'found once though it borrowed');
select throws_ok($$ select public.borrower_group_save(pg_temp.named('Team Volt 85'), 'X', '[]') $$, '22023', null, 'changed where it is, not here');
select pg_temp.me('04');
select is(public.my_loans() -> 'loans' -> 0 ->> 'team', 'Team Volt 85', 'its members see the loan');
reset role;
update teams85 set name = 'Team Ampere 85', members = '[{"name": "Someone new"}]';
set local role authenticated;
select pg_temp.me('01');
select is(pg_temp.names(public.borrower_page(pg_temp.named('Team Volt 85'))), '["Someone new"]'::jsonb, 'as the team is now');
select ok(public.logistics_loans()::text like '%"Team Ampere 85"%', 'under its name of now');
reset role;
delete from teams85;
set local role authenticated;
select is(pg_temp.names(public.borrower_page(pg_temp.named('Team Volt 85'))), '["Lead Eightyfive", "Mate Eightyfive"]'::jsonb, 'and when it is gone, who borrowed is still known');

select * from finish();
rollback;
