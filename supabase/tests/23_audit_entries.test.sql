-- pgTAP tests for the audit_entries migration (P0.39 Audit log).
begin;
create extension if not exists pgtap with schema extensions;

select plan(5);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000005' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss5', 'Boss'), ('02', 'amina5', 'Amina Belkacem'), ('03', 'reader5', 'Lina Kaci')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000501', id from public.titles where builtin = 'app_admin';

-- The app admin gives Amina a title: the trigger writes it with the app admin as actor.
-- auth.uid() reads the claims, so the trigger sees the app admin as the actor.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000501", "role": "authenticated"}';
insert into public.title_holders (person, title, granted_by)
select '00000000-0000-7000-8000-000000000502', id, '00000000-0000-7000-8000-000000000501'
from public.titles where builtin = 'media_team';
set local role authenticated;
select is(public.audit_entries() -> 0 ->> 'kind', 'title_given', 'giving a title is in the log');
select is(public.audit_entries() -> 0 ->> 'person', 'Amina Belkacem', 'for whom');
select is(public.audit_entries() -> 0 ->> 'by', 'Boss', 'by whom');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000503", "role": "authenticated"}';
select throws_ok($$select public.audit_entries()$$, '42501', null, 'a member without the power cannot read it');
reset role;
insert into public.person_powers (person, power, can_view) values ('00000000-0000-7000-8000-000000000503', 'audit_log', true);
set local role authenticated;
select ok(jsonb_array_length(public.audit_entries()) >= 2, 'with the view power they can');
reset role;

select * from finish();
rollback;
