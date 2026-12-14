-- pgTAP tests for the suspend migration (P0.36 Suspend or ban).
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000002' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'amina', 'Amina Belkacem'), ('03', 'yacine', 'Yacine Ouali')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000201', id from public.titles where builtin = 'app_admin';
-- Yacine gives titles, but suspending is the president's or the app admin's.
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000203', 'titles', true, true);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000203", "role": "authenticated"}';
select throws_ok($$select public.suspend_person('00000000-0000-7000-8000-000000000202', current_date + 30, 'No-shows')$$,
  '42501', null, 'a delegate cannot suspend');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000201", "role": "authenticated"}';
select throws_ok($$select public.suspend_person('00000000-0000-7000-8000-000000000202', current_date + 30, ' ')$$,
  '22023', null, 'a reason is needed');
select throws_ok($$select public.suspend_person('00000000-0000-7000-8000-000000000201', current_date + 30, 'x')$$,
  '42501', null, 'nobody suspends the app admin');
select lives_ok($$select public.suspend_person('00000000-0000-7000-8000-000000000202', current_date + 30,
  'Repeated no-shows at workshops she applied to.')$$, 'the admin suspends Amina');
select is((public.standing_of('00000000-0000-7000-8000-000000000202') ->> 'until')::date, current_date + 30, 'until the date');
reset role;
select is((select banned_until from auth.users where id = '00000000-0000-7000-8000-000000000202'), null,
  'a suspension doesn''t stop signing in');
set local role authenticated;
select lives_ok($$select public.suspend_person('00000000-0000-7000-8000-000000000202', null, 'Banned.')$$, 'then bans her');
reset role;
select ok((select banned_until > now() from auth.users where id = '00000000-0000-7000-8000-000000000202'), 'a ban stops signing in');
set local role authenticated;
select lives_ok($$select public.end_suspension('00000000-0000-7000-8000-000000000202')$$, 'and ends it');
select is(public.standing_of('00000000-0000-7000-8000-000000000202'), '{"may": true}'::jsonb, 'nothing is running');
reset role;
select ok((select banned_until is null from auth.users where id = '00000000-0000-7000-8000-000000000202'), 'she can sign in again');

select * from finish();
rollback;
