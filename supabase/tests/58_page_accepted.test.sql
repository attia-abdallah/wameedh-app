-- pgTAP tests for "You're in" on the workshop page (P1.03, 22 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(2);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005801', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one58@example.com', '', now(), '{"full_name": "Member 58"}');
insert into public.workshops (id, name, slug, published_at) values
  ('00000000-0000-7000-8000-0000000058a1', 'In 58', 'in-58', now());
insert into public.workshop_applications (workshop, person, status) values
  ('00000000-0000-7000-8000-0000000058a1', '00000000-0000-7000-8000-000000005801', 'accepted');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005801", "role": "authenticated"}';
select is(public.workshop_page('in-58') ->> 'applied', 'sent', 'before the answer is sent it reads as applied');

reset role;
update public.workshop_applications set answered_at = now()
 where workshop = '00000000-0000-7000-8000-0000000058a1';
set local role authenticated;
select is(public.workshop_page('in-58') ->> 'applied', 'accepted', 'then they are in');

select * from finish();
rollback;
