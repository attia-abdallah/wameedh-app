-- pgTAP tests for the public_profile migration (P0.45 Public profile).
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000030' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'amina', 'Amina Belkacem'), ('03', 'sara', 'Sara Meziane'),
             ('04', 'gone', 'Gone Away')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003001', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003002', id from public.titles where builtin = 'media_team';
update public.profiles set phone = '+213661085217' where id = '00000000-0000-7000-8000-000000003002';
insert into public.contacts (person, kind, value, public) values
  ('00000000-0000-7000-8000-000000003002', 'linkedin', 'linkedin.com/in/amina-belkacem', true),
  ('00000000-0000-7000-8000-000000003002', 'phone', null, false),
  ('00000000-0000-7000-8000-000000003002', 'email', null, true);
update public.profiles set closed_at = now() where id = '00000000-0000-7000-8000-000000003004';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003003", "role": "authenticated"}';
create temp table pp as select public.public_profile('00000000-0000-7000-8000-000000003002') as v;
select is((select v ->> 'full_name' from pp), 'Amina Belkacem', 'a member opens someone''s public profile');
select is((select v -> 'titles' -> 0 ->> 'builtin' from pp), 'media_team', 'with her titles');
select is((select jsonb_array_length(v -> 'contacts') from pp), 2, 'only the contacts she made public');
select is((select v -> 'contacts' -> 0 ->> 'value' from pp), 'amina@example.com', 'the email comes from the account');
select ok((select not (v ? 'phone') from pp), 'her private phone isn''t there');
select is((select (v ->> 'admin_view')::boolean from pp), false, 'a member has no admin view');
select throws_ok($$select public.public_profile('00000000-0000-7000-8000-000000003004')$$, 'P0002', null,
  'a closed account isn''t shown');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003001", "role": "authenticated"}';
select is((public.public_profile('00000000-0000-7000-8000-000000003002') ->> 'admin_view')::boolean, true,
  'the people power opens the admin view from it');

reset role;
select ok(public.sees_photo('00000000-0000-7000-8000-000000003003', '00000000-0000-7000-8000-000000003002'),
  'everyone signed in sees the photo of an open account');

select * from finish();
rollback;
