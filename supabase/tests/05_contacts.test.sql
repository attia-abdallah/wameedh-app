-- pgTAP tests for the contacts migration (P0.19 Edit profile, R70).
begin;
create extension if not exists pgtap with schema extensions;

select plan(13);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000000031', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'amina@example.com', '', now(), '{"full_name": "Amina Belkacem"}'),
  ('00000000-0000-7000-8000-000000000032', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'yacine@example.com', '', now(), '{"full_name": "Yacine Haddad"}');

insert into auth.identities (id, user_id, provider_id, provider, identity_data, last_sign_in_at, created_at, updated_at)
values (gen_random_uuid(), '00000000-0000-7000-8000-000000000031', '12345', 'github',
  '{"sub": "12345", "user_name": "aminabk"}', now(), now(), now());

-- Amina, signed in.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000031", "role": "authenticated"}';

select lives_ok($$insert into public.contacts (kind, value, public) values ('linkedin', 'linkedin.com/in/amina-belkacem', true)$$,
  'a member adds their LinkedIn, public');
select lives_ok($$insert into public.contacts (kind, public) values ('phone', false)$$, 'a member keeps their phone private');
select throws_ok($$insert into public.contacts (kind, value) values ('linkedin', 'amina belkacem')$$, '23514', null,
  'a LinkedIn that is not a profile link is refused');
select throws_ok($$insert into public.contacts (kind, value) values ('email', 'someone@else.com')$$, '23514', null,
  'the email row holds no address of its own');
select throws_ok($$insert into public.contacts (kind, value) values ('github', 'torvalds')$$, '42501', null,
  'a GitHub username cannot be typed');
select throws_ok($$insert into public.contacts (kind, value) values ('telegram', 'someone_else')$$, '42501', null,
  'a Telegram username cannot be typed');
select is(public.sync_github(), 'aminabk', 'linking GitHub copies the GitHub username');
select is((select value from public.contacts where kind = 'github'), 'aminabk', 'and keeps it in contacts');
select lives_ok($$update public.contacts set public = true where kind = 'github'$$, 'the GitHub row can be made public');
select is(public.save_profile('{"full_name": "  Amina Belkacem Benali "}') ->> 'status', 'ok', 'Edit profile saves the full name');
select is((select full_name from public.profiles), 'Amina Belkacem Benali', 'trimmed');
select is(public.save_profile('{"full_name": " "}') ->> 'status', 'invalid', 'an empty full name is refused');
reset role;

-- Yacine sees only what Amina made public.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000032", "role": "authenticated"}';
select is((select array_agg(kind order by kind) from public.contacts), array['github', 'linkedin'],
  'another member reads only the public contacts');
reset role;

select * from finish();
rollback;
