-- pgTAP tests for the past_boards migration (P0.38 Past boards).
begin;
create extension if not exists pgtap with schema extensions;

select plan(5);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000401', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'member4@example.com', '', now(), '{"full_name": "A Member"}');
insert into public.past_mandates (start_year, full_name, title, sort) values
  (2024, 'Karim Ait Ali', 'President', 20), (2024, 'Rania Saidi', 'Vice president', 30),
  (2025, 'Mahdi Haddad', 'Vice president', 30), (2025, 'Rania Saidi', 'President', 20);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000401", "role": "authenticated"}';
select is(jsonb_array_length(public.past_boards()), 2, 'two mandates');
select is((public.past_boards() -> 0 ->> 'start_year')::int, 2025, 'the newest first');
select is(public.past_boards() -> 0 -> 'people' -> 0 ->> 'full_name', 'Rania Saidi', 'the president first');
select throws_ok($$insert into public.past_mandates (start_year, full_name, title) values (2023, 'x', 'y')$$,
  '42501', null, 'nobody writes a snapshot by hand');
reset role;
set local role anon;
select throws_ok($$select public.past_boards()$$, '42501', null, 'not before signing in');
reset role;

select * from finish();
rollback;
