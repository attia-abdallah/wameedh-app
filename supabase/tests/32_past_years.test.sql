-- pgTAP tests for the past_years migration (P0.47 Past years).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000032' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'walid', 'Walid Mekki'), ('03', 'sara', 'Sara Bouaziz')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003201', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003203", "role": "authenticated"}';
select throws_ok($$select public.past_year(2022)$$, '42501', null, 'only the app admin opens past years');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003201", "role": "authenticated"}';
select public.save_past_someone(2022, null, null, '', '00000000-0000-7000-8000-000000003202',
  array[(select id from public.titles where builtin = 'president')]);
select public.save_past_someone(2022, null, null, 'Sara Bouaziz', null,
  array[(select id from public.titles where builtin = 'vice_president'), (select id from public.titles where builtin = 'member')]);
select is(jsonb_array_length(public.past_year(2022)), 2, 'two people in 2022–2023');
select is(public.past_year(2022) -> 0 ->> 'full_name', 'Walid Mekki', 'the account''s name when none is written, President first');
select is(jsonb_array_length(public.past_year(2022) -> 1 -> 'titles'), 2, 'Sara, without an account, with two titles');
select is((select count(*)::int from jsonb_array_elements(public.past_boards() -> 0 -> 'people')), 2,
  'Past boards shows the board titles only, not Member');

-- Sara signs up later: her history is linked to the account.
select public.save_past_someone(2022, null, 'sara bouaziz', 'Sara Bouaziz', '00000000-0000-7000-8000-000000003203',
  array[(select id from public.titles where builtin = 'vice_president')]);
select is((select count(*)::int from public.past_mandates where person = '00000000-0000-7000-8000-000000003203'), 1,
  'linked to her account, with the titles kept');
select is((select count(*)::int from public.past_mandates where person is null), 0, 'and no nameless copy left');

select public.save_past_someone(2022, '00000000-0000-7000-8000-000000003202', null, 'Walid Mekki', '00000000-0000-7000-8000-000000003202', '{}');
select is(jsonb_array_length(public.past_year(2022)), 1, 'no titles removes someone from the year');

select throws_ok($$select public.save_past_someone(app.mandate_now(), null, null, 'Someone', null, '{}')$$, '22023', null,
  'the mandate running now isn''t a past year');
select throws_ok($$select public.save_past_someone(2021, null, null, '  ', null, '{}')$$, '22023', null, 'a name is needed');

select * from finish();
rollback;
