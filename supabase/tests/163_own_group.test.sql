-- pgTAP tests for a person's own group and team (vision 7.3; P1.03, P1.05, P1.07).
begin;
create extension if not exists pgtap with schema extensions;

select plan(18);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001630' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '163@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 5) n;
insert into public.workshops (id, name, slug, audience, published_at, closes, default_room) values
  ('00000000-0000-7000-8000-0000000163a1', 'Own 163', 'own-163', '{"see": {"mode": "anyone"}, "apply": {"mode": "members"}}', now(), 'last', 'Hall');
insert into public.workshop_groups (id, workshop, position, name, room) values
  ('00000000-0000-7000-8000-0000000163b1', '00000000-0000-7000-8000-0000000163a1', 1, 'A', null),
  ('00000000-0000-7000-8000-0000000163b2', '00000000-0000-7000-8000-0000000163a1', 2, 'B', 'B12');
insert into public.workshop_sessions (id, workshop, position, day, ends_day, starts, room) values
  ('00000000-0000-7000-8000-0000000163c1', '00000000-0000-7000-8000-0000000163a1', 1, '2027-02-01', '2027-02-02', '14:00', 'A103'),
  ('00000000-0000-7000-8000-0000000163c2', '00000000-0000-7000-8000-0000000163a1', 2, '2027-02-08', null, '14:00', null);
insert into public.workshop_group_times (grp, session, day, starts, room) values
  ('00000000-0000-7000-8000-0000000163b2', '00000000-0000-7000-8000-0000000163c1', '2027-02-04', '16:00', 'Lab 1');
-- 3 teaches group B, 4 mentors its second team, which has no name.
insert into public.workshop_team (workshop, person, lead, role) values
  ('00000000-0000-7000-8000-0000000163a1', '00000000-0000-7000-8000-000000016303', false, 'instructor');
insert into public.workshop_team_groups (workshop, person, grp) values
  ('00000000-0000-7000-8000-0000000163a1', '00000000-0000-7000-8000-000000016303', '00000000-0000-7000-8000-0000000163b2');
insert into public.workshop_teams (id, workshop, grp, position, name, mentor) values
  ('00000000-0000-7000-8000-0000000163d1', '00000000-0000-7000-8000-0000000163a1', '00000000-0000-7000-8000-0000000163b2', 0, 'Volt', null),
  ('00000000-0000-7000-8000-0000000163d2', '00000000-0000-7000-8000-0000000163a1', '00000000-0000-7000-8000-0000000163b2', 3, null, '00000000-0000-7000-8000-000000016304');
-- 1 is in group B and its second team, 2 has no group yet.
insert into public.workshop_applications (id, workshop, person, status) values
  ('00000000-0000-7000-8000-0000000163e1', '00000000-0000-7000-8000-0000000163a1', '00000000-0000-7000-8000-000000016301', 'accepted'),
  ('00000000-0000-7000-8000-0000000163e2', '00000000-0000-7000-8000-0000000163a1', '00000000-0000-7000-8000-000000016302', 'accepted');
insert into public.workshop_places (application, grp, team) values
  ('00000000-0000-7000-8000-0000000163e1', '00000000-0000-7000-8000-0000000163b2', '00000000-0000-7000-8000-0000000163d2')
  on conflict (application) do update set grp = excluded.grp, team = excluded.team;
update public.workshop_applications set answered_at = null, decided_at = now();

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000016301", "role": "authenticated"}';
select ok(not public.my_application('00000000-0000-7000-8000-0000000163a1') ? 'place_in', 'nothing before the answer is sent');
select is(public.workshop_page('own-163') #>> '{sessions,0,day}', '2027-02-01', 'nor on the page');
select throws_ok($$select app.own_place('00000000-0000-7000-8000-0000000163e1')$$, '42501', null, 'not asked directly');

reset role;
update public.workshop_applications set answered_at = now();
set local role authenticated;
select is(public.my_application('00000000-0000-7000-8000-0000000163a1') -> 'place_in',
  '{"group": {"name": "B", "room": "B12", "instructors": ["Person 3"]}, "team": {"n": 2, "mentor": "Person 4"}}'::jsonb,
  'then the group, who teaches it, the team by its number and its mentor');
select is(public.my_tickets() #> '{0,place}', public.my_application('00000000-0000-7000-8000-0000000163a1') -> 'place_in', 'the same on the ticket');
select is(public.my_tickets() #>> '{0,sessions,0,day}', '2027-02-04', 'the group''s own day');
select is(public.my_tickets() #>> '{0,sessions,0,ends_day}', '2027-02-05', 'lasting as long');
select is(public.my_tickets() #>> '{0,sessions,0,starts}', '16:00', 'its own time');
select is(public.my_tickets() #>> '{0,sessions,0,room}', 'Lab 1', 'its own room that day');
select is(public.my_tickets() #>> '{0,sessions,1,room}', 'B12', 'or the group''s room');
select is(public.my_tickets() #>> '{0,sessions,1,day}', '2027-02-08', 'the workshop''s day when it has none of its own');
select is(public.workshop_page('own-163') #> '{sessions,0}',
  '{"day": "2027-02-04", "ends_day": "2027-02-05", "starts": "16:00", "room": "Lab 1"}'::jsonb, 'the workshop''s page says the same');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000016302", "role": "authenticated"}';
select ok(not public.my_application('00000000-0000-7000-8000-0000000163a1') ? 'place_in', 'no group yet: nothing said');
select is(public.my_tickets() #>> '{0,sessions,0,room}', 'A103', 'and the workshop''s own room');

reset role;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000016305", "role": "authenticated"}';
set local role authenticated;
select is(public.workshop_page('own-163') #>> '{sessions,0,room}', 'A103', 'somebody else reads the workshop''s own times');

reset role;
insert into public.workshop_attendance (session, person, status, at, how) values
  ('00000000-0000-7000-8000-0000000163c1', '00000000-0000-7000-8000-000000016301', 'present', '2027-02-04 14:56+00', 'scan'),
  ('00000000-0000-7000-8000-0000000163c2', '00000000-0000-7000-8000-000000016301', 'absent', null, 'hand');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000016301", "role": "authenticated"}';
select is(public.my_tickets() #>> '{0,sessions,0,checked_in}', '15:56', 'when they came in, in Algiers'' time');
select ok(not (public.my_tickets() #> '{0,sessions,1}') ? 'checked_in', 'absent isn''t checked in');

reset role;
update public.workshop_teams set name = 'Ohm', mentor = null where id = '00000000-0000-7000-8000-0000000163d2';
set local role authenticated;
select is(public.my_application('00000000-0000-7000-8000-0000000163a1') #> '{place_in,team}', '{"n": 2, "name": "Ohm"}'::jsonb, 'a named team, no mentor');

select * from finish();
rollback;
