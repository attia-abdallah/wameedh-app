-- pgTAP tests for unticking a title's powers for one person (P0.32, 16 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000041' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss41', 'Boss'), ('02', 'sliman41', 'Sliman Haddad')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004101', id from public.titles where builtin = 'app_admin';

select ok(exists (select 1 from public.title_powers tp join public.titles t on t.id = tp.title
  where t.builtin = 'vice_president' and tp.power = 'workshops' and tp.can_edit),
  'Vice president comes with workshops (edit) by default');
select ok(not exists (select 1 from public.title_powers tp join public.titles t on t.id = tp.title
  where t.builtin = 'member'), 'Member comes with nothing');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004101", "role": "authenticated"}';
-- Sliman becomes Vice president without workshops (edit) and without the audit log, plus
-- Stars and badges on top.
select public.give_titles('00000000-0000-7000-8000-000000004102',
  array[(select id from public.titles where builtin = 'vice_president')],
  '[{"key": "badges", "view": true, "edit": true}]', null, 'mandate',
  '[{"key": "workshops", "view": false, "edit": true}, {"key": "audit_log", "view": true, "edit": false}]');
reset role;

select ok(app.holds('00000000-0000-7000-8000-000000004102', 'workshops', false, null), 'he still views workshops');
select ok(not app.holds('00000000-0000-7000-8000-000000004102', 'workshops', true, null), 'but doesn''t edit them');
select ok(not app.holds('00000000-0000-7000-8000-000000004102', 'audit_log', false, null), 'the audit log was unticked');
select ok(app.holds('00000000-0000-7000-8000-000000004102', 'badges', true, null), 'the extra power holds');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004101", "role": "authenticated"}';
select is((select p ->> 'edit' from jsonb_array_elements(public.person_card('00000000-0000-7000-8000-000000004102') -> 'powers') p
  where p ->> 'key' = 'workshops'), 'false', 'his card shows workshops without edit');
reset role;

select * from finish();
rollback;
