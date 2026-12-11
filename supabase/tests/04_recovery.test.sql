-- pgTAP tests for Forgot password (P0.14): only the server finds the account and its
-- email; five wrong codes lock the code; old codes expire after 10 minutes.
begin;
create extension if not exists pgtap with schema extensions;

select plan(14);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000031', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
  'amina.bk@example.com', '', now(), '{"full_name": "Amina"}');
update public.profiles set username = 'amina.bk', phone = '+213550412793'
  where id = '00000000-0000-7000-8000-000000000031';

-- Visitors and members can't call any of it (the email stays on the server).
set local role anon;
select throws_ok($$select public.recovery_start('amina.bk')$$, '42501', null, 'a visitor cannot look up an account');
reset role;
set local role authenticated;
select throws_ok($$select public.recovery_check('00000000-0000-7000-8000-000000000031')$$, '42501', null,
  'a member cannot read someone''s email through a reset');
reset role;

set local role service_role;
select is(public.recovery_start('nobody.here') ->> 'status', 'unknown', 'no account: unknown');
select is(public.recovery_start('Amina.BK') ->> 'email', 'amina.bk@example.com', 'found by username, any case');
select is(public.recovery_start('0550 41 27 93') ->> 'status', 'ok', 'found by the local phone number');
select is(public.recovery_start('AMINA.BK@example.com') ->> 'id', '00000000-0000-7000-8000-000000000031', 'found by email');

select is(public.recovery_check('00000000-0000-7000-8000-000000000031') ->> 'status', 'ok', 'a fresh code can be checked');
select is(public.recovery_wrong('00000000-0000-7000-8000-000000000031') ->> 'status', 'wrong', 'first wrong code');
select public.recovery_wrong('00000000-0000-7000-8000-000000000031') from generate_series(1, 3);
select is(public.recovery_wrong('00000000-0000-7000-8000-000000000031') ->> 'status', 'locked', 'the fifth wrong code locks');
select is(public.recovery_check('00000000-0000-7000-8000-000000000031') ->> 'status', 'locked', 'a locked code is not checked (A-429)');

select public.recovery_start('amina.bk');
select is(public.recovery_check('00000000-0000-7000-8000-000000000031') ->> 'status', 'ok', 'a new code starts again');

reset role;
update app.recoveries set sent_at = now() - interval '11 minutes';
set local role service_role;
select is(public.recovery_check('00000000-0000-7000-8000-000000000031') ->> 'status', 'expired', 'after 10 minutes: expired');

select public.recovery_done('00000000-0000-7000-8000-000000000031');
select is(public.recovery_check('00000000-0000-7000-8000-000000000031') ->> 'status', 'expired', 'a used reset is gone');
select is(public.recovery_check('00000000-0000-7000-8000-000000000099') ->> 'status', 'expired', 'an unknown account reads as expired');
reset role;

select * from finish();
rollback;
