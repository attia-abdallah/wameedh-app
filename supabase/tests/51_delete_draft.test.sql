-- pgTAP tests for deleting a draft (21 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005101', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'maker51@example.com', '', now(), '{"full_name": "Maker"}'),
  ('00000000-0000-7000-8000-000000005102', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'other51@example.com', '', now(), '{"full_name": "Other"}');
insert into public.workshops (id, name, slug, created_by, published_at) values
  ('00000000-0000-7000-8000-0000000051a1', 'Draft 51', null, '00000000-0000-7000-8000-000000005101', null),
  ('00000000-0000-7000-8000-0000000051a2', 'Live 51', 'live-51', '00000000-0000-7000-8000-000000005101', now());
insert into public.workshop_sessions (workshop, position, day) values
  ('00000000-0000-7000-8000-0000000051a1', 1, '2030-01-08');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005102", "role": "authenticated"}';
select throws_ok($$select public.delete_draft('00000000-0000-7000-8000-0000000051a1')$$, '42501', null,
  'without the power, nobody deletes a draft');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005101", "role": "authenticated"}';
select throws_ok($$select public.delete_draft('00000000-0000-7000-8000-0000000051a2')$$, 'P0002', null,
  'a published workshop stays');
select lives_ok($$select public.delete_draft('00000000-0000-7000-8000-0000000051a1')$$, 'its editor deletes a draft');
reset role;
select is((select count(*)::int from public.workshops where id = '00000000-0000-7000-8000-0000000051a1'), 0, 'it is gone');
select is((select count(*)::int from public.workshop_sessions where workshop = '00000000-0000-7000-8000-0000000051a1'), 0,
  'and its sessions');
select is((select count(*)::int from public.workshops where id = '00000000-0000-7000-8000-0000000051a2'), 1,
  'the published one is still there');

select * from finish();
rollback;
