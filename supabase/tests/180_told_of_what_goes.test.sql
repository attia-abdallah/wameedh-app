-- pgTAP tests: who is told when a session or a group is deleted, and where they go (30 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(19);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001800' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '180@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('1', 'boss'), ('2', 'a'), ('3', 'b'), ('4', 'nottold'), ('5', 'waiting')) as u (n, name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000018001', id from public.titles where builtin = 'app_admin';
create function pg_temp.p(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-00000001800' || n)::uuid $$;
create function pg_temp.x(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000180' || n)::uuid $$;
grant execute on function pg_temp.p(text), pg_temp.x(text) to authenticated;
insert into public.workshops (id, name, slug, published_at, default_room) values
  (pg_temp.x('a1'), 'Embedded 180', 'embedded-180', now(), 'A103'), (pg_temp.x('a2'), 'Draft 180', 'draft-180', null, 'A104');
insert into public.workshop_sessions (id, workshop, position, title, day, starts) values
  (pg_temp.x('b1'), pg_temp.x('a1'), 1, 'Past', current_date - 5, '14:00'),
  (pg_temp.x('b2'), pg_temp.x('a1'), 2, 'Next', '2030-01-10', '14:00'),
  (pg_temp.x('b3'), pg_temp.x('a1'), 3, 'Last', '2030-01-13', '14:00'),
  (pg_temp.x('b4'), pg_temp.x('a2'), 1, 'Draft', '2030-01-10', '14:00');
insert into public.workshop_groups (id, workshop, position, name, seats, room) values
  (pg_temp.x('c1'), pg_temp.x('a1'), 1, 'Group A', 2, null), (pg_temp.x('c2'), pg_temp.x('a1'), 2, 'Group B', 12, 'B12'),
  (pg_temp.x('c3'), pg_temp.x('a1'), 3, 'Group C', 12, 'C04');
insert into public.workshop_group_times (grp, session, day, starts) values (pg_temp.x('c2'), pg_temp.x('b3'), '2030-01-15', '16:00');
insert into public.workshop_teams (id, workshop, grp, position, people) values (pg_temp.x('d1'), pg_temp.x('a1'), pg_temp.x('c2'), 1, 5);
insert into public.workshop_applications (id, workshop, person, status, answered_at) values
  (pg_temp.x('e2'), pg_temp.x('a1'), pg_temp.p('2'), 'accepted', now()), (pg_temp.x('e3'), pg_temp.x('a1'), pg_temp.p('3'), 'accepted', now()),
  (pg_temp.x('e4'), pg_temp.x('a1'), pg_temp.p('4'), 'accepted', null), (pg_temp.x('e5'), pg_temp.x('a1'), pg_temp.p('5'), 'waiting', now()),
  (pg_temp.x('e6'), pg_temp.x('a2'), pg_temp.p('2'), 'accepted', now());
insert into public.workshop_places (application, grp, team) values
  (pg_temp.x('e2'), pg_temp.x('c1'), null), (pg_temp.x('e3'), pg_temp.x('c2'), pg_temp.x('d1')), (pg_temp.x('e4'), pg_temp.x('c2'), null)
on conflict (application) do update set grp = excluded.grp, team = excluded.team;
create function pg_temp.notes(of text) returns bigint language sql stable security definer as $$
  select count(*) from public.inbox_notes i where i.kind = of and i.data ->> 'title' in ('Embedded 180', 'Draft 180') $$;
create function pg_temp.note(of text, who text) returns jsonb language sql stable security definer as $$
  select i.data from public.inbox_notes i where i.kind = of and i.person = pg_temp.p(who) order by i.id desc limit 1 $$;
create function pg_temp.seat(a text) returns public.workshop_places language sql stable security definer as $$
  select p from public.workshop_places p where p.application = pg_temp.x(a) $$;
grant execute on function pg_temp.notes(text), pg_temp.note(text, text), pg_temp.seat(text) to authenticated;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000018001", "role": "authenticated"}';

select is(public.workshop_editor(pg_temp.x('a1')) ->> 'told', '2', 'the editor knows how many would be told');
select is(public.workshop_editor(pg_temp.x('a2')) ->> 'told', '0', 'nobody of a draft');
select is(public.workshop_editor(pg_temp.x('a1')) -> 'groups' -> 1 ->> 'people', '2', 'who is in group B');
select is(public.workshop_editor(pg_temp.x('a1')) -> 'groups' -> 1 ->> 'goes_to', 'Group C', 'they would go where the most seats are left');

-- A session to come, then the past one, then a draft's.
select lives_ok($$ select public.save_workshop_sessions(pg_temp.x('a1'), 'A103', jsonb_build_array(
  jsonb_build_object('id', pg_temp.x('b1'), 'title', 'Past', 'day', current_date - 5, 'starts', '14:00'),
  jsonb_build_object('id', pg_temp.x('b2'), 'title', 'Next', 'day', '2030-01-10', 'starts', '14:00'))) $$, 'session 3 goes');
select is(pg_temp.notes('session_gone'), 2::bigint, 'the two who know they are in are told, nobody else');
select is(pg_temp.note('session_gone', '2') ->> 'n', '3', 'which one it was');
select is(pg_temp.note('session_gone', '2') ->> 'day', '2030-01-13', 'and its day');
select is(pg_temp.note('session_gone', '3') ->> 'day', '2030-01-15', 'their own group''s day');
select lives_ok($$ select public.save_workshop_sessions(pg_temp.x('a1'), 'A103', jsonb_build_array(
  jsonb_build_object('id', pg_temp.x('b2'), 'title', 'Next', 'day', '2030-01-10', 'starts', '14:00'))) $$, 'the past one goes');
select lives_ok($$ select public.save_workshop_sessions(pg_temp.x('a2'), 'A104', '[]') $$, 'a draft''s goes');
select is(pg_temp.notes('session_gone'), 2::bigint, 'nobody is told of those');

-- Group B goes: C has the most room.
select lives_ok($$ select public.save_workshop_groups(pg_temp.x('a1'), jsonb_build_array(
  jsonb_build_object('id', pg_temp.x('c1'), 'name', 'Group A', 'seats', 2),
  jsonb_build_object('id', pg_temp.x('c3'), 'name', 'Group C', 'seats', 12, 'room', 'C04'))) $$, 'group B goes');
select is((pg_temp.seat('e4')).grp, pg_temp.x('c3'), 'its people move, told or not');
select is((pg_temp.seat('e3')).team, null, 'out of a team that went with it');
select is(pg_temp.note('group_gone', '3') - 'workshop', '{"title": "Embedded 180", "group": "Group C", "room": "C04"}'::jsonb, 'who knows is told, with the room');
select is(pg_temp.note('group_gone', '4'), null, 'who doesn''t know yet isn''t');

-- All of them go.
select lives_ok($$ select public.save_workshop_groups(pg_temp.x('a1'), '[]') $$, 'no more groups');
select is(pg_temp.note('group_gone', '2') - 'workshop', '{"title": "Embedded 180", "room": "A103"}'::jsonb, 'told there is no group anymore');

select * from finish();
rollback;
