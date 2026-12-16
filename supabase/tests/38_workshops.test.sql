-- pgTAP tests for the workshops migration (P1.11 to P1.18).
begin;
create extension if not exists pgtap with schema extensions;

select plan(16);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000038' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss38', 'Boss'), ('02', 'amina38', 'Amina'), ('03', 'lina38', 'Lina')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003801', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003802", "role": "authenticated"}';
select throws_ok($$select public.create_workshop('Embedded Systems')$$, '42501', null,
  'creating a workshop needs the workshops power');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003801", "role": "authenticated"}';
select throws_ok($$select public.create_workshop('  ')$$, '22023', null, 'only the name is needed, but it is');
select isnt(set_config('t.w', public.create_workshop('Embedded Systems')::text, true), null, 'a draft from its name');
select throws_ok($$select public.create_workshop('embedded systems ')$$, '23505', null, 'the name is taken');
select is(public.workshop_editor(current_setting('t.w')::uuid) ->> 'published', 'false', 'it starts as a draft');
select is(public.workshop_editor(current_setting('t.w')::uuid) -> 'filled' ->> 'basics', 'false', 'basics are missing');

select lives_ok(format($$select public.save_workshop_basics(%L, 'Embedded Systems',
  'Program an STM32 from blinking an LED to reading sensors over I2C.', 'Three sessions in A103.')$$, current_setting('t.w')::uuid),
  'basics saved');
select is(public.workshop_editor(current_setting('t.w')::uuid) -> 'filled' ->> 'basics', 'true', 'basics are filled');

select throws_ok(format($$select public.save_workshop_sessions(%L, 'A103',
  '[{"title": "Blink", "day": "2026-12-12", "starts": "14:00", "ends": "13:00"}]')$$, current_setting('t.w')::uuid),
  '22007', null, 'a session ends after it starts');
select lives_ok(format($$select public.save_workshop_sessions(%L, 'A103',
  '[{"title": "Blink", "day": "2026-12-12", "starts": "14:00", "ends": "17:00"},
    {"title": "Sensors", "day": "2026-12-13", "starts": "14:00", "ends": "17:00", "room": "Lab B12"}]')$$, current_setting('t.w')::uuid),
  'two sessions, the second in its own room');
select is(jsonb_array_length(public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions'), 2, 'both are kept');
select lives_ok(format($$select public.save_workshop_sessions(%L, 'A103', %L::jsonb)$$, current_setting('t.w')::uuid,
  jsonb_build_array(public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions' -> 0)), 'one session left out');
select is(jsonb_array_length(public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions'), 1, 'is deleted');

select throws_ok(format($$select public.save_workshop_seats(%L, 0, false, 'never', null, null)$$, current_setting('t.w')::uuid),
  '22023', null, 'a workshop needs a seat');
select throws_ok(format($$select public.save_workshop_seats(%L, 24, false, 'date', null, null)$$, current_setting('t.w')::uuid),
  '22023', null, 'closing on a date needs the date');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003803", "role": "authenticated"}';
select throws_ok(format($$select public.workshop_editor(%L)$$, current_setting('t.w')::uuid), '42501', null,
  'someone without the power doesn''t see the draft');
reset role;

select * from finish();
rollback;
