-- pgTAP tests: a reminder to whoever has a loan (P9.07), 31 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000001860' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'p186' || n || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Lender'), ('02', 'Viewer'), ('03', 'Borrower'), ('04', 'Teammate')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000186001', 'inventory', true, true),
  ('00000000-0000-7000-8000-000000186002', 'inventory', true, false);
insert into public.items (id, code, name, total) values ('00000000-0000-7000-8000-0000001860a1', 'T186-001', 'Uno 186', 15);
insert into public.borrowers (id, person, name, phone, grouped) values
  ('00000000-0000-7000-8000-0000001860c1', '00000000-0000-7000-8000-000000186003', 'Borrower', null, false),
  ('00000000-0000-7000-8000-0000001860c2', null, 'Team 186', null, true),
  ('00000000-0000-7000-8000-0000001860c3', null, 'No account', '0555 18 60 00', false);
insert into public.borrower_members (borrower, person, name, phone, lead, pos) values
  ('00000000-0000-7000-8000-0000001860c2', null, 'Somebody', '0555 18 60 01', true, 1),
  ('00000000-0000-7000-8000-0000001860c2', '00000000-0000-7000-8000-000000186003', 'Borrower', null, false, 2),
  ('00000000-0000-7000-8000-0000001860c2', '00000000-0000-7000-8000-000000186004', 'Teammate', null, false, 3);
insert into public.loans (id, borrower, name, back_by, lent_by, lent_at)
select ('00000000-0000-7000-8000-0000001860b' || n)::uuid, ('00000000-0000-7000-8000-0000001860c' || c)::uuid, 'x',
  current_date - 2, '00000000-0000-7000-8000-000000186001', now() - interval '10 days'
from (values (1, 1), (2, 2), (3, 3), (4, 1)) as l (n, c);
insert into public.loan_items (loan, item, lent, back, pos)
select ('00000000-0000-7000-8000-0000001860b' || n)::uuid, '00000000-0000-7000-8000-0000001860a1', 2, back, 1
from (values (1, 0), (2, 1), (3, 0), (4, 2)) as l (n, back);

create function pg_temp.remind(n int, title text default 'Due back', tone text default 'note') returns jsonb language sql as $$
  select public.loan_remind(('00000000-0000-7000-8000-0000001860b' || n)::uuid, tone, title, '[{"t": "Uno 186 2"}]');
$$;

set local role authenticated;
select set_config('request.jwt.claims', '{"sub": "00000000-0000-7000-8000-000000186001", "role": "authenticated"}', true);
select is(pg_temp.remind(1) ->> 'sent', '1', 'a person with a loan is written to');
select is(pg_temp.remind(2) ->> 'sent', '2', 'and everyone of a group who has an account');
select throws_ok('select pg_temp.remind(3)', 'P0002', null, 'someone without an account can''t be');
select throws_ok('select pg_temp.remind(4)', 'P0002', null, 'nor for a loan that came back');
select is(pg_temp.remind(1, 'Late', 'warning') ->> 'sent', '1', 'it can be a warning');
select throws_ok($$select pg_temp.remind(1, 'Late', 'shout')$$, '22023', null, 'and nothing else');
select throws_ok($$select pg_temp.remind(1, ' ')$$, '22023', null, 'it has a title');
select set_config('request.jwt.claims', '{"sub": "00000000-0000-7000-8000-000000186002", "role": "authenticated"}', true);
select throws_ok('select pg_temp.remind(1)', '42501', null, 'seeing the inventory isn''t enough');
reset role;

select results_eq($$select person::text, data ->> 'title', data ->> 'tone' from public.inbox_notes where kind = 'message' and data ->> 'from_name' = 'Lender' order by 1, 3$$,
  $$values ('00000000-0000-7000-8000-000000186003', 'Due back', 'note'), ('00000000-0000-7000-8000-000000186003', 'Due back', 'note'), ('00000000-0000-7000-8000-000000186003', 'Late', 'warning'), ('00000000-0000-7000-8000-000000186004', 'Due back', 'note')$$,
  'it is in their Inbox');
select is((select bool_and((data ->> 'by_email')::boolean) from public.inbox_notes where data ->> 'from_name' = 'Lender'), true,
  'and goes by email to whoever has no device');
select is(has_function_privilege('anon', 'public.loan_remind(uuid, text, text, jsonb)', 'execute'), false, 'nobody without an account calls it');
select * from finish();
rollback;
