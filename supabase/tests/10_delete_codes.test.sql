-- pgTAP tests for the delete_codes migration (P0.21 with an email code).
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000081', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'del@example.com', '', now(), '{"full_name": "Del"}');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000081", "role": "authenticated"}';
select throws_ok($$select public.delete_code_new('00000000-0000-7000-8000-000000000081')$$, '42501', null,
  'a member cannot make their own code');
reset role;

create temp table c as select public.delete_code_new('00000000-0000-7000-8000-000000000081') as code;
select ok((select code ~ '^[0-9]{6}$' from c), 'a code is six digits');
select is(public.delete_code_new('00000000-0000-7000-8000-000000000081'), null, 'no second code within a minute');
select is(public.delete_code_check('00000000-0000-7000-8000-000000000081',
  case when (select code from c) = '000000' then '111111' else '000000' end), 'wrong', 'a wrong code is wrong');
select is(public.delete_code_check('00000000-0000-7000-8000-000000000081', (select code from c)), 'ok', 'the right code works');
select is(public.delete_code_check('00000000-0000-7000-8000-000000000081', (select code from c)), 'expired', 'and only once');

insert into app.delete_codes (person, code_hash, sent_at) values ('00000000-0000-7000-8000-000000000081', 'x', now() - interval '11 minutes')
  on conflict (person) do update set code_hash = 'x', sent_at = now() - interval '11 minutes', tries = 0;
select is(public.delete_code_check('00000000-0000-7000-8000-000000000081', '123456'), 'expired', 'after 10 minutes it is expired');
update app.delete_codes set sent_at = now(), tries = 4;
select is(public.delete_code_check('00000000-0000-7000-8000-000000000081', '123456'), 'too_many', 'the fifth wrong try locks it');

select * from finish();
rollback;
