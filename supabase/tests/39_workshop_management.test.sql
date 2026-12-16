-- pgTAP tests for Workshop management's list (P1.22).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000039' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss39', 'Boss'), ('02', 'lina39', 'Lina')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003901', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003901", "role": "authenticated"}';
select is(public.workshop_management() ->> 'can_create', 'true', 'the workshops power may create');
select isnt(set_config('t.w', public.create_workshop('Git and the terminal')::text, true), null, 'a draft');
select is(public.workshop_management() -> 'drafts' -> 0 ->> 'name', 'Git and the terminal', 'the draft is listed');
select is(jsonb_array_length(public.workshop_management() -> 'drafts' -> 0 -> 'missing'), 8,
  'a new draft misses all 8 parts');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003902", "role": "authenticated"}';
select is(public.workshop_management() ->> 'can_create', 'false', 'without the power, no New workshop');
select is(jsonb_array_length(public.workshop_management() -> 'drafts'), 0, 'and no one else''s drafts');
reset role;

select * from finish();
rollback;
