-- pgTAP tests for the standing migration (P0.22: suspended, account closed).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data, banned_until)
values
  ('00000000-0000-7000-8000-000000000041', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'amina@example.com', extensions.crypt('right horse', extensions.gen_salt('bf')), now(), '{"full_name": "Amina Belkacem"}', null),
  ('00000000-0000-7000-8000-000000000042', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'rayan@example.com', extensions.crypt('right horse', extensions.gen_salt('bf')), now(), '{"full_name": "Rayan B"}', now() + interval '100 years'),
  ('00000000-0000-7000-8000-000000000043', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'rayan.b@example.com', '', now(), '{"full_name": "Rayan B"}', null);

update public.profiles set username = 'rayan2005', closed_at = '2026-12-09 10:00+00',
  closed_other = '00000000-0000-7000-8000-000000000043'
  where id = '00000000-0000-7000-8000-000000000042';

insert into public.suspensions (person, since, until, message, from_name, from_title, reason)
values ('00000000-0000-7000-8000-000000000041', '2026-12-03', '2999-01-03',
  'You missed three workshops in a row after being accepted.', 'Yacine Ouali', 'president', 'three no-shows');

-- Closed account: the right password learns which account and since when.
select is(public.check_login('rayan2005', 'right horse'),
  '{"status": "closed", "username": "rayan2005", "email": "rayan@example.com", "closed_on": "2026-12-09", "other": true}'::jsonb,
  'a closed account with the right password says which one and since when');
select is(public.check_login('rayan2005', 'wrong'), '{"status": "closed"}'::jsonb,
  'with a wrong password it only says closed');

-- Amina, signed in.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000041", "role": "authenticated"}';
select is(public.my_suspension() ->> 'message', 'You missed three workshops in a row after being accepted.',
  'the person reads the message');
select is(public.my_suspension() ->> 'from_title', 'president', 'and who wrote it');
select ok(not (public.my_suspension() ? 'reason'), 'but never the reason for the log');
select throws_ok($$select * from public.suspensions$$, '42501', null, 'the table itself is closed to members');
select lives_ok($$select public.suspension_seen((public.my_suspension() ->> 'id')::uuid)$$, 'Understood');
select is(public.my_suspension(), null, 'after Understood it never shows again');
reset role;

-- Rayan B (the other account) has nothing to read and cannot mark Amina's.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000043", "role": "authenticated"}';
select is(public.my_suspension(), null, 'someone else sees no suspension');
select throws_ok($$update public.profiles set closed_at = null$$, '42501', null,
  'a member cannot reopen or close an account');
reset role;

select * from finish();
rollback;
