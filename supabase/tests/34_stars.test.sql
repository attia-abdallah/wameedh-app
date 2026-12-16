-- pgTAP tests for the stars migration (P0.49 Give a star).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000034' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'nour', 'Nour Hamidi'), ('02', 'amina', 'Amina Belkacem'), ('03', 'sami', 'Sami Member')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000003401', 'badges', true, true);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003403", "role": "authenticated"}';
select throws_ok($$select public.give_star('00000000-0000-7000-8000-000000003402', 'Ran the photo booth')$$, '42501', null,
  'giving a star needs the stars and badges power');
select throws_ok($$select public.person_stars('00000000-0000-7000-8000-000000003402')$$, '42501', null,
  'and so does reading them');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003401", "role": "authenticated"}';
select throws_ok($$select public.give_star('00000000-0000-7000-8000-000000003401', 'Me')$$, '42501', null,
  'nobody gives themselves a star');
select throws_ok($$select public.give_star('00000000-0000-7000-8000-000000003402', '  ')$$, '22023', null,
  'a star says what it''s for');
select public.give_star('00000000-0000-7000-8000-000000003402', 'Ran the photo booth alone at the open day');
select public.give_star('00000000-0000-7000-8000-000000003402', 'Taught the soldering session');
select is(jsonb_array_length(public.person_stars('00000000-0000-7000-8000-000000003402') -> 'stars'), 2,
  'the admin side lists both, with their reasons');
select is(public.person_stars('00000000-0000-7000-8000-000000003402') -> 'stars' -> 0 ->> 'by', 'Nour Hamidi',
  'and who gave each');

select is(jsonb_array_length(public.public_profile('00000000-0000-7000-8000-000000003402') -> 'stars'), 2,
  'the public profile shows each star''s day');
select ok(position('photo booth' in public.public_profile('00000000-0000-7000-8000-000000003402')::text) = 0,
  'and never what they were for');

select public.take_back_star((public.person_stars('00000000-0000-7000-8000-000000003402') -> 'stars' -> 0 ->> 'id')::uuid);
select is(jsonb_array_length(public.person_stars('00000000-0000-7000-8000-000000003402') -> 'stars'), 1,
  'a star taken back leaves the list');

reset role;
select is((select count(*)::int from public.inbox_notes where person = '00000000-0000-7000-8000-000000003402'
  and kind = 'star_given' and not data ? 'reason'), 2, 'Amina got a note for each, without the reason');

select * from finish();
rollback;
