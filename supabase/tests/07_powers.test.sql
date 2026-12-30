-- pgTAP tests for the powers migration (docs/decisions/2026-12-12-powers-model.md).
begin;
create extension if not exists pgtap with schema extensions;

select plan(22);

-- abdallah (app admin), Mahdi (holds the right to grant), Amina, Lina, Ayoub.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000000' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('51', 'abdallah'), ('52', 'mahdi'), ('53', 'amina'), ('54', 'lina'), ('55', 'ayoub')) as u (n, name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000051', id from public.titles where builtin = 'app_admin';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000052', 'titles', true, true),
       ('00000000-0000-7000-8000-000000000055', 'inventory', false, true);
insert into public.person_powers (person, power, event, can_view)
values ('00000000-0000-7000-8000-000000000054', 'attendance', '00000000-0000-7000-8000-0000000000e1', true);

select is((select count(*)::int from public.powers), 32, 'the catalogue holds the nine powers Figma draws, the thirteen added 12 Dec, Send notifications and Handover (16 Dec), Media settings (22 Dec), Search pictures by person (23 Dec), Public components (24 Dec), Message participants (25 Dec), Who opens tickets to whom (25 Dec), Create and Confirm certificates (30 Dec), Meetings (30 Dec)');

-- Ayoub: edit without view.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000055", "role": "authenticated"}';
select ok(public.has_power('inventory', true), 'edit was given');
select ok(not public.has_power('inventory'), 'edit does not bring view');
select ok(not public.has_power('people'), 'a power never given is not held');
reset role;

-- Lina: attendance for one event only.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000054", "role": "authenticated"}';
select ok(public.has_power('attendance', false, '00000000-0000-7000-8000-0000000000e1'), 'a per-event power holds for that event');
select ok(not public.has_power('attendance'), 'but not club-wide');
select throws_ok($$insert into public.title_holders (person, title)
  select '00000000-0000-7000-8000-000000000054', id from public.titles where builtin = 'media_team'$$,
  '42501', null, 'a member cannot give themselves a title');
select is((select count(*)::int from public.person_powers), 1, 'a member sees only their own extra powers');
reset role;

-- Mahdi holds the right to grant.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000052", "role": "authenticated"}';
select lives_ok($$insert into public.title_holders (person, title)
  select '00000000-0000-7000-8000-000000000053', id from public.titles where builtin = 'media_team'$$,
  'the right to grant gives Amina the Media team title');
select throws_ok($$insert into public.title_holders (person, title)
  select '00000000-0000-7000-8000-000000000053', id from public.titles where builtin = 'president'$$,
  '42501', null, 'but not a title with all powers');
select throws_ok($$insert into public.person_powers (person, power, can_view, can_edit)
  values ('00000000-0000-7000-8000-000000000053', 'titles', true, true)$$,
  '42501', null, 'nor the right to grant, which only the app admin gives');
select is((select count(*)::int from public.person_powers), 3,
  'seeing titles and powers shows everyone''s extra powers');
select throws_ok($$insert into public.person_powers (person, power, can_view)
  values ('00000000-0000-7000-8000-000000000051', 'points', true)$$,
  '42501', null, 'nor change the app admin''s powers');
-- An update the policies refuse changes no row (it raises nothing).
with changed as (update public.titles set on_board = true where builtin = 'media_team' returning 1)
select is((select count(*)::int from changed), 0, 'titles themselves are the app admin''s');
reset role;

-- Amina, now Media team (R73: the title brings its powers).
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000053", "role": "authenticated"}';
select ok(public.has_power('pictures', true), 'Media team edits pictures');
select ok(public.has_power('workshops'), 'and sees workshops');
select ok(not public.has_power('workshops', true), 'but does not edit them');
select is(public.my_powers() -> 'powers' -> 'club_posts', '{"view": true, "edit": true}'::jsonb, 'my_powers says so');
reset role;

-- abdallah, app admin.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000051", "role": "authenticated"}';
select ok(public.has_power('points', true), 'the app admin holds every power');
select ok((public.my_powers() ->> 'app_admin')::boolean, 'and my_powers says app admin');
reset role;

-- The log.
select ok(exists (select 1 from app.audit_log where subject = 'title_holders' and action = 'insert'
  and person = '00000000-0000-7000-8000-000000000053' and actor = '00000000-0000-7000-8000-000000000052'),
  'giving a title is written to the log with who did it');
select throws_ok($$delete from app.audit_log$$, '42501', null, 'nobody deletes from the log');

select * from finish();
rollback;
