-- pgTAP tests for seats and closing (P1.18, 16 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004501', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'boss45@example.com', '', now(), '{"full_name": "Boss"}'),
  ('00000000-0000-7000-8000-000000004502', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'nobody45@example.com', '', now(), '{"full_name": "Nobody"}');
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004501', id from public.titles where builtin = 'app_admin';
insert into public.workshops (id, name) values ('00000000-0000-7000-8000-0000000045a1', 'Embedded Systems 45');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004501", "role": "authenticated"}';

select lives_ok($$ select public.save_workshop_seats('00000000-0000-7000-8000-0000000045a1', 24, false, 'last', null, null) $$,
  'applications can close when the last session starts');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000045a1') ->> 'closes', 'last', 'the editor shows it');
select throws_ok($$ select public.save_workshop_seats('00000000-0000-7000-8000-0000000045a1', 24, false, 'never', null, null) $$,
  '22023', null, '"never" is no longer a way to close');
select throws_ok($$ select public.save_workshop_seats('00000000-0000-7000-8000-0000000045a1', 0, false, 'by_hand', null, null) $$,
  '22023', null, 'no seats is refused');
select lives_ok($$ select public.save_workshop_seats('00000000-0000-7000-8000-0000000045a1', 24, true, 'before_first', null, 48) $$,
  'a set time before session 1 saves with its hours');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004502", "role": "authenticated"}';
select throws_ok($$ select public.save_workshop_seats('00000000-0000-7000-8000-0000000045a1', 30, false, 'seats', null, null) $$,
  '42501', null, 'someone without the power cannot change them');

select * from finish();
rollback;
