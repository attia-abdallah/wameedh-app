-- pgTAP tests for the accounts migration (P0.10 Log in). Run on GitHub Actions with
-- `supabase test db` against a fresh local database.
begin;
create extension if not exists pgtap with schema extensions;

select plan(23);

-- Two accounts: Amina (verified, with a username and a phone) and Yacine (not verified).
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000000001', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'amina.bk@example.com', extensions.crypt('right-password', extensions.gen_salt('bf')), now(), '{"full_name": "Amina Belkacem"}'),
  ('00000000-0000-7000-8000-000000000002', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'yacine@example.com', extensions.crypt('his-password', extensions.gen_salt('bf')), null, '{"full_name": "Yacine"}');

select is((select full_name from public.profiles where id = '00000000-0000-7000-8000-000000000001'),
  'Amina Belkacem', 'a new account gets its profile with the name from sign-up');

update public.profiles set username = 'amina.bk', phone = app.normalize_phone('0555 12 34 56')
  where id = '00000000-0000-7000-8000-000000000001';

select is(app.normalize_phone('0555 12 34 56'), '+213555123456', 'a local Algerian number gets +213');
select is(app.normalize_phone('+213 555 12 34 56'), '+213555123456', 'an international number keeps its code');
select is(app.normalize_phone('00213555123456'), '+213555123456', '00 becomes +');

-- Finding the account.
select is(public.check_login('amina.bk@example.com', 'right-password') ->> 'status', 'ok', 'logs in with the email');
select is(public.check_login('AMINA.BK@example.com', 'right-password') ->> 'email', 'amina.bk@example.com', 'the email ignores case and comes back');
select is(public.check_login('Amina.BK', 'right-password') ->> 'status', 'ok', 'logs in with the username, any case');
select is(public.check_login('0555123456', 'right-password') ->> 'status', 'ok', 'logs in with the local phone number');
select is(public.check_login('+213 555 12 34 56', 'right-password') ->> 'status', 'ok', 'logs in with the international phone number');
select is(public.check_login('nobody', 'x') ->> 'status', 'unknown', 'an unknown username says so');
select is(public.check_login('', 'x') ->> 'status', 'unknown', 'an empty field finds nothing');
select is(public.check_login('yacine@example.com', 'his-password') ->> 'status', 'unverified', 'an account not yet verified goes to P0.12');

-- Wrong passwords: counted, and the email never comes back.
select is(public.check_login('amina.bk', 'wrong') ->> 'tries', '1', 'the first wrong password is try 1 of 5');
select ok(public.check_login('amina.bk', 'wrong') ->> 'email' is null, 'a wrong password never reveals the email');
select is(public.check_login('amina.bk', 'right-password') ->> 'status', 'ok', 'the right password still works after 2 wrong ones');
select is((select count(*) from app.login_failures where user_id = '00000000-0000-7000-8000-000000000001')::int, 0,
  'the right password clears the count');

do $$ begin for i in 1..4 loop perform public.check_login('amina.bk', 'wrong'); end loop; end $$;
select is(public.check_login('amina.bk', 'wrong') ->> 'status', 'locked', 'the fifth wrong password locks the account (A-429)');
select is(public.check_login('amina.bk', 'right-password') ->> 'status', 'locked', 'while locked, even the right password waits');

update app.login_failures set failed_at = now() - interval '16 minutes';
select is(public.check_login('amina.bk', 'right-password') ->> 'status', 'ok', 'after 15 minutes the lock is gone');

-- A closed account (R138).
update auth.users set banned_until = now() + interval '100 years' where id = '00000000-0000-7000-8000-000000000002';
select is(public.check_login('yacine@example.com', 'his-password') ->> 'status', 'closed', 'a closed account says A-410');

-- Who can see what.
set local role anon;
select throws_ok('select * from public.profiles', '42501', null, 'a visitor cannot read profiles');
select throws_ok('select * from app.login_failures', '42501', null, 'the failure count is not reachable through the API');
reset role;
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000001", "role": "authenticated"}';
select is((select array_agg(full_name) from public.profiles), array['Amina Belkacem'], 'a signed-in person sees only their own profile');
reset role;

select * from finish();
rollback;
