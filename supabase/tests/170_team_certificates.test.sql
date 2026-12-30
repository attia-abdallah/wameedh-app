-- pgTAP tests for one certificate for a whole team (P4.04, P4.10).
begin;
create extension if not exists pgtap with schema extensions;
select plan(32);

-- 1 confirms for the club, 2 for the workshop, 3 and 4 are a team, 5 is in none, 6 is the app admin.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000170' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '170@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || (array['One','Two','Three','Four','Five','Six'])[n])
  from generate_series(1, 6) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000170' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.i(x text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000170' || x)::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, slug, published_at) values (pg_temp.i('a1'), 'Robotics 170', 'robotics-170', now());
insert into public.workshop_sessions (workshop, position, day, starts, ends) values (pg_temp.i('a1'), 1, '2026-03-01', '14:00', '16:00');
insert into public.workshop_applications (id, workshop, person, status, answered_at) values
  (pg_temp.i('b3'), pg_temp.i('a1'), pg_temp.p(3), 'accepted', now()), (pg_temp.i('b4'), pg_temp.i('a1'), pg_temp.p(4), 'accepted', now()),
  (pg_temp.i('b5'), pg_temp.i('a1'), pg_temp.p(5), 'accepted', now());
insert into public.workshop_teams (id, workshop, position, people, name) values
  (pg_temp.i('c1'), pg_temp.i('a1'), 0, 4, 'Team Ohm'), (pg_temp.i('c2'), pg_temp.i('a1'), 1, 4, 'Nobody yet');
insert into public.workshop_places (application, team) values (pg_temp.i('b3'), pg_temp.i('c1')), (pg_temp.i('b4'), pg_temp.i('c1'));
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'certificates', null, true, true), (pg_temp.p(2), 'certificates', pg_temp.i('a1'), true, true);
-- Whoever holds them all (R46: four powers since 20270129090000).
insert into public.person_powers (person, power, event, can_view, can_edit)
select pp.person, k.key, pp.event, true, true from public.person_powers pp, (values ('certificates_create'), ('certificates_confirm')) k (key)
 where pp.power = 'certificates' and pp.can_edit;
insert into public.title_holders (person, title) select pg_temp.p(6), t.id from public.titles t where t.builtin = 'app_admin';
insert into public.profile_answers (person, question, value) select pg_temp.p(3), q.id, '"202331204410"' from public.profile_questions q where q.key = 'student_id';
create function pg_temp.team(who text) returns jsonb language sql as $$
  select jsonb_path_query_first(public.workshop_certificates(pg_temp.i('a1')), '$.certificates[*] ? (@.now.name == $n)', jsonb_build_object('n', who)) $$;

set local role authenticated;
select pg_temp.me(5);
select throws_ok($$select public.add_team_certificates(pg_temp.i('a1'))$$, '42501', null, 'it needs the certificates power');
select pg_temp.me(2);
select is(public.workshop_certificates(pg_temp.i('a1')) -> 'teams', '1'::jsonb, 'a team with people in it can have one');
select is(public.add_team_certificates(pg_temp.i('a1')), 1, 'one for each team with people');
select is(public.add_team_certificates(pg_temp.i('a1')), 0, 'never twice');
select is(public.workshop_certificates(pg_temp.i('a1')) -> 'teams', '0'::jsonb, 'then there is none left to make');
select is(pg_temp.team('Team Ohm') #> '{now,members}', '[{"name": "Guest Four"}, {"name": "Guest Three", "student_id": "202331204410"}]'::jsonb,
  'its members, with the student ID of whoever gave one');
select is(pg_temp.team('Team Ohm') ->> 'state', 'to_confirm', 'it waits like the others');
select is(pg_temp.team('Team Ohm') #>> '{now,line}', null, 'it says what the design says');
select pg_temp.me(3);
select is(jsonb_array_length(public.my_certificates()), 0, 'nobody has it before it is confirmed');
select pg_temp.me(2);
select is(public.decide_certificates(array[(pg_temp.team('Team Ohm') ->> 'id')::uuid], 'confirmed'), 1, 'confirmed');
select pg_temp.me(3);
select is(public.my_certificates() #>> '{0,now,name}', 'Team Ohm', 'a member has it');
select is(public.my_certificates() #> '{0,new}', 'true'::jsonb, 'to be revealed');
select public.open_certificate((public.my_certificates() #>> '{0,id}')::uuid);
select is(public.my_certificates() #> '{0,new}', null, 'once');
select pg_temp.me(4);
select is(public.my_certificates() #> '{0,new}', 'true'::jsonb, 'and once for each member');
select pg_temp.me(5);
select is(jsonb_array_length(public.my_certificates()), 0, 'nobody else has it');
reset role;
select is((select count(*)::int from public.inbox_notes n where n.kind = 'certificate' and n.person in (pg_temp.p(3), pg_temp.p(4))), 2, 'each member is told');
create temporary table ohm on commit drop as select id, code from public.certificates where team = pg_temp.i('c1');
grant select on ohm to anon, service_role, authenticated;
set local role anon;
select is((select public.check_certificate(code) from ohm) -> 'members', '[{"name": "Guest Four"}, {"name": "Guest Three", "student_id": "202331204410"}]'::jsonb,
  'the check page lists them');
select ok((select public.check_certificate(code) from ohm)::text !~ '00000000170|example', 'without their accounts');
set local role service_role;
select ok((select public.certificate_to_draw(pg_temp.p(4), id) from ohm) is not null, 'a member downloads it');
select ok((select public.certificate_to_draw(pg_temp.p(5), id) from ohm) is null, 'nobody else does');

-- By hand, for no event, with what its check page shows.
create temporary table podium on commit drop as
  select public.check_page_file_add(pg_temp.p(1), null, '{"drive_id": "drive-170", "name": "podium.jpg", "mime": "image/jpeg", "size": 500}') as id;
grant select on podium to authenticated;
set local role authenticated;
select pg_temp.me(2);
select throws_ok($$select public.create_certificate('won', 'Oran', name => 'Team Volta', members => '[{"name": "Sofiane"}]')$$, '42501', null, 'by hand it needs the whole club''s power');
select pg_temp.me(1);
select throws_ok($$select public.create_certificate('won', 'Oran', name => 'Team Volta', members => '[]')$$, '22023', null, 'a team has someone in it');
select throws_ok($$select public.create_certificate('won', 'Oran', name => 'Team Volta', members => '[{"name": "Sofiane", "student_id": "12"}]')$$, '22023', null, 'not a student ID');
select throws_ok($$select public.create_certificate('won', 'Oran', name => 'Team Volta', members => '[{"name": "x", "person": "00000000-0000-7000-8000-000000999999"}]')$$,
  'P0002', null, 'not an account');
select lives_ok($$select public.create_certificate('placed second at the Arduino Challenge', 'Oran', name => 'Team Volta',
  members => jsonb_build_array(jsonb_build_object('person', pg_temp.p(5), 'name', 'somebody else'), '{"name": "Sofiane Kaci", "student_id": "202331201935"}'::jsonb),
  page => jsonb_build_object('text', 'A line follower', 'files', jsonb_build_array(jsonb_build_object('file', (select id from podium)),
    '{"link": "https://github.com/wameedh-volta/line-follower"}'::jsonb)))$$, 'a team by hand');
select is(public.my_certificates() , '[]'::jsonb, 'not the creator''s');
select pg_temp.me(5);
select is(public.my_certificates() #> '{0,now,members}', '[{"name": "Guest Five"}, {"name": "Sofiane Kaci", "student_id": "202331201935"}]'::jsonb,
  'given at once, an account under its own name');
select is(jsonb_path_query_array(public.check_certificate(public.my_certificates() #>> '{0,code}') -> 'page', '$.project.files[*].name'), '["podium.jpg"]'::jsonb,
  'its check page has the file');
select is(public.check_certificate(public.my_certificates() #>> '{0,code}') #>> '{page,project,text}', 'A line follower', 'and the text');
select pg_temp.me(1);
select lives_ok($$select public.create_certificate('won', 'Oran', person => pg_temp.p(4), page => '{"text": "Alone"}')$$, 'one person can have a page too');
select pg_temp.me(6);
select lives_ok($$select public.withdraw_certificate((select id from ohm), 'Wrong team', true)$$, 'withdrawn');
reset role;
select is((select count(*)::int from public.inbox_notes n where n.kind = 'certificate_withdrawn' and n.person in (pg_temp.p(3), pg_temp.p(4))), 2, 'each member is told of it');
select * from finish();
rollback;
