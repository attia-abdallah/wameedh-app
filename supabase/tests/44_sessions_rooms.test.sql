-- pgTAP tests for sessions and rooms (P1.15, 16 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004401', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'boss44@example.com', '', now(), '{"full_name": "Boss"}');
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004401', id from public.titles where builtin = 'app_admin';

insert into public.workshops (id, name, default_room) values
  ('00000000-0000-7000-8000-0000000044a1', 'Robotics team meeting 44', 'A103'),
  ('00000000-0000-7000-8000-0000000044a2', 'Embedded Systems 44', 'A103');
insert into public.workshop_sessions (workshop, position, day, starts, ends) values
  ('00000000-0000-7000-8000-0000000044a1', 1, '2026-12-13', '14:00', '16:00');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004401", "role": "authenticated"}';

select is(public.room_taken('00000000-0000-7000-8000-0000000044a2', null, 'a103 ', '2026-12-13', '15:00', '17:00') ->> 'name',
  'Robotics team meeting 44', 'an overlapping session in the same room names who has it');
select is(public.room_taken('00000000-0000-7000-8000-0000000044a2', null, 'A103', '2026-12-13', '16:00', '17:00'),
  null, 'starting when the other ends is free');
select is(public.room_taken('00000000-0000-7000-8000-0000000044a2', null, 'Lab B12', '2026-12-13', '14:00', '17:00'),
  null, 'another room is free');
select throws_ok($$ select public.save_workshop_sessions('00000000-0000-7000-8000-0000000044a2', 'A103',
  '[{"title": "Project", "day": "2026-12-13", "starts": "14:00", "ends": "17:00"}]') $$,
  '23P01', null, 'saving a session in a taken room is refused');
select lives_ok($$ select public.save_workshop_sessions('00000000-0000-7000-8000-0000000044a2', 'A103',
  '[{"title": "Project", "day": "2026-12-13", "starts": "14:00", "ends": "17:00", "room": "Lab B12"}]') $$,
  'in its own room it saves');
select ok('A103' = any (public.known_rooms()) and 'Lab B12' = any (public.known_rooms()), 'rooms already used are offered');

-- Groups: each its own room by default, the sessions' times.
select lives_ok($$ select public.save_workshop_groups('00000000-0000-7000-8000-0000000044a2',
  '[{"name": "Group A", "room": "Lab B12"}, {"name": "Group B", "room": "Lab C04"}]') $$,
  'two groups in two rooms at the same time save');
select throws_ok($$ select public.save_workshop_groups('00000000-0000-7000-8000-0000000044a2',
  '[{"name": "Group A", "room": "Lab B12"}, {"name": "Group B", "room": "Lab B12"}]') $$,
  '23P01', null, 'two groups of one workshop in one room at the same time are refused');
select is(public.room_taken('00000000-0000-7000-8000-0000000044a1', null, 'Lab C04', '2026-12-13', '15:00', '16:00') ->> 'group',
  'Group B', 'another workshop sees which group has the room');
select lives_ok($$ select public.save_workshop_groups('00000000-0000-7000-8000-0000000044a2',
  ('[{"name": "Group A", "room": "Lab B12"}, {"name": "Group B", "room": "Lab B12", "times":
    [{"session": "' || (select id from public.workshop_sessions where workshop = '00000000-0000-7000-8000-0000000044a2')
    || '", "starts": "16:00", "ends": "19:00", "room": "A104"}]}]')::jsonb) $$,
  'a group whose session has its own time and room saves');
select ok((public.workshop_editor('00000000-0000-7000-8000-0000000044a2') -> 'groups' -> 1 -> 'times' -> 0 ->> 'room') = 'A104'
  and 'A104' = any (public.known_rooms()), 'the editor shows a group session''s own room, and it is offered');

select * from finish();
rollback;
