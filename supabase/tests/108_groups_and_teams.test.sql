-- pgTAP tests for the groups and teams of a workshop (P2.05).
begin;
create extension if not exists pgtap with schema extensions;

select plan(37);

-- 1 to 12 are accepted, 13 applied, 14 looks, 15 edits, 16 is a mentor.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000108' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '108@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || lpad(n::text, 2, '0'))
  from generate_series(1, 16) n;
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  ('00000000-0000-7000-8000-0000000108a1', 'Groups 108', 'groups-108', '{"see": {"mode": "accounts"}}', now(), 12),
  ('00000000-0000-7000-8000-0000000108a2', 'Other 108', 'other-108', '{"see": {"mode": "accounts"}}', now(), 12);
insert into public.workshop_groups (id, workshop, position, name, seats, room) values
  ('00000000-0000-7000-8000-0000000108b1', '00000000-0000-7000-8000-0000000108a1', 0, 'A', 6, 'A103'),
  ('00000000-0000-7000-8000-0000000108b2', '00000000-0000-7000-8000-0000000108a1', 1, 'B', 4, null),
  ('00000000-0000-7000-8000-0000000108b9', '00000000-0000-7000-8000-0000000108a2', 0, 'Elsewhere', null, null);
insert into public.workshop_applications (id, workshop, person, status)
select ('00000000-0000-7000-8000-0000001081' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-7000-8000-0000000108a1',
       ('00000000-0000-7000-8000-0000000108' || lpad(n::text, 2, '0'))::uuid, case when n = 13 then 'sent' else 'accepted' end
  from generate_series(1, 13) n;
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000010814', 'workshops', '00000000-0000-7000-8000-0000000108a1', true, false),
  ('00000000-0000-7000-8000-000000010815', 'workshops', '00000000-0000-7000-8000-0000000108a1', true, true);

create function pg_temp.people() returns table (id uuid, grp uuid, team uuid, grp_locked boolean, team_locked boolean)
language sql as $$
  select x.id, x.grp, x.team, coalesce(x.grp_locked, false), coalesce(x.team_locked, false)
    from jsonb_to_recordset(public.workshop_people('00000000-0000-7000-8000-0000000108a1') -> 'people')
      as x (id uuid, grp uuid, team uuid, grp_locked boolean, team_locked boolean) $$;
create function pg_temp.teams() returns table (id uuid, grp uuid, name text, people int, mentor jsonb)
language sql as $$
  select * from jsonb_to_recordset(public.workshop_people('00000000-0000-7000-8000-0000000108a1') -> 'teams')
      as x (id uuid, grp uuid, name text, people int, mentor jsonb) $$;

set local role anon;
select throws_ok($$select public.workshop_people('00000000-0000-7000-8000-0000000108a1')$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010801", "role": "authenticated"}';
select throws_ok($$select public.workshop_people('00000000-0000-7000-8000-0000000108a1')$$, '42501', null, 'not for who only takes part');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010814", "role": "authenticated"}';
select is((select count(*)::int from pg_temp.people()), 12, 'only accepted people');
select is(public.workshop_people('00000000-0000-7000-8000-0000000108a1') ->> 'may_edit', 'false', 'looking isn''t editing');
select is(public.workshop_people('00000000-0000-7000-8000-0000000108a1') #>> '{groups,0,room}', 'A103', 'the groups, in order, with their room');
select throws_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1', '[{"id": "00000000-0000-7000-8000-000000108101"}]')$$, '42501', null, 'looking moves nobody');
select throws_ok($$select public.shuffle_people('00000000-0000-7000-8000-0000000108a1')$$, '42501', null, 'nor shuffles');
select throws_ok($$select public.save_workshop_team('00000000-0000-7000-8000-0000000108a1')$$, '42501', null, 'nor makes teams');
select throws_ok($$select public.make_workshop_teams('00000000-0000-7000-8000-0000000108a1')$$, '42501', null, 'nor splits a group');
select throws_ok($$select public.remove_workshop_teams('00000000-0000-7000-8000-0000000108a1')$$, '42501', null, 'nor removes teams');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010815", "role": "authenticated"}';
select lives_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1',
  '[{"id": "00000000-0000-7000-8000-000000108101", "grp": "00000000-0000-7000-8000-0000000108b2", "grp_locked": true},
    {"id": "00000000-0000-7000-8000-000000108102", "grp": "00000000-0000-7000-8000-0000000108b1"}]')$$, 'two people go into their groups');
select ok((select grp_locked from pg_temp.people() where id = '00000000-0000-7000-8000-000000108101'), 'one of them locked');
select throws_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1', '[{"id": "00000000-0000-7000-8000-000000108113"}]')$$, 'P0002', null, 'who isn''t accepted has no place');
select throws_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1',
  '[{"id": "00000000-0000-7000-8000-000000108103", "grp": "00000000-0000-7000-8000-0000000108b9"}]')$$, 'P0002', null, 'nor a group of another workshop');
select throws_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1', '[]')$$, '22023', null, 'nobody isn''t a move');

-- 12 people for 6 and 4 seats.
select is(public.shuffle_people('00000000-0000-7000-8000-0000000108a1'), 2, 'two people don''t fit');
select is((select count(*)::int from pg_temp.people() where grp = '00000000-0000-7000-8000-0000000108b1'), 6, 'A is filled to its seats');
select is((select count(*)::int from pg_temp.people() where grp = '00000000-0000-7000-8000-0000000108b2'), 4, 'and B to its own');
select is((select grp from pg_temp.people() where id = '00000000-0000-7000-8000-000000108101'), '00000000-0000-7000-8000-0000000108b2'::uuid, 'the locked one stayed');
select lives_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1',
  (select jsonb_agg(jsonb_build_object('id', id, 'grp', '00000000-0000-7000-8000-0000000108b1')) from pg_temp.people() where grp is null))$$, 'by hand, past the seats');
select is((select count(*)::int from pg_temp.people() where grp = '00000000-0000-7000-8000-0000000108b1'), 8, '8 of 6');

-- Teams of 3 for those 8.
select is(public.make_workshop_teams('00000000-0000-7000-8000-0000000108a1', '00000000-0000-7000-8000-0000000108b1', 3), 3, 'three teams hold eight people');
select is((select count(*)::int from pg_temp.people() where grp = '00000000-0000-7000-8000-0000000108b1' and team is not null), 8, 'everyone there has a team');
select is((select max(c) - min(c) from (select count(*)::int as c from pg_temp.people() where team is not null group by team) x), 1, 'dealt evenly');
select throws_ok($$select public.make_workshop_teams('00000000-0000-7000-8000-0000000108a1', '00000000-0000-7000-8000-0000000108b1', 3)$$, '23505', null, 'once');
select lives_ok($$select public.save_workshop_team('00000000-0000-7000-8000-0000000108a1', grp => '00000000-0000-7000-8000-0000000108b1',
  mentor => '00000000-0000-7000-8000-000000010816')$$, 'one more, with a mentor');
select is((select people from pg_temp.teams() where mentor is not null), 3, 'with the number of the team before it');
select is((select mentor ->> 'name' from pg_temp.teams() where mentor is not null), 'Person 16', 'and its mentor''s name');
select lives_ok($$select public.save_workshop_team('00000000-0000-7000-8000-0000000108a1', (select id from pg_temp.teams() where mentor is not null), name => ' Soldering ', people => 1)$$, 'renamed');
select is((select name from pg_temp.teams() where people = 1), 'Soldering', 'the name is tidy');
select throws_ok($$select public.save_workshop_team('00000000-0000-7000-8000-0000000108a1', people => 0)$$, '22023', null, 'a team of nobody is refused');
select throws_ok($$select public.place_people('00000000-0000-7000-8000-0000000108a1', (select jsonb_build_array(jsonb_build_object('id', '00000000-0000-7000-8000-000000108101',
  'grp', '00000000-0000-7000-8000-0000000108b2', 'team', (select id from pg_temp.teams() limit 1)))))$$, 'P0002', null, 'a team of another group is refused');

-- A new shuffle of the groups empties their teams of who leaves; no longer accepted, no place.
select lives_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000108a1', array['00000000-0000-7000-8000-000000108101']::uuid[], 'waiting')$$, 'one goes to the waiting list');
select lives_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000108a1', array['00000000-0000-7000-8000-000000108101']::uuid[], 'accepted')$$, 'and is accepted again');
select ok((select grp is null and not grp_locked from pg_temp.people() where id = '00000000-0000-7000-8000-000000108101'), 'without a group');
select lives_ok($$select public.remove_workshop_teams('00000000-0000-7000-8000-0000000108a1', grp => '00000000-0000-7000-8000-0000000108b1')$$, 'the teams go');
select is((select count(*)::int from pg_temp.people() where grp = '00000000-0000-7000-8000-0000000108b1'), 8, 'their people stay in the group');

select * from finish();
rollback;
