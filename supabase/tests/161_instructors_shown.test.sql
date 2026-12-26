-- pgTAP tests for instructors on the workshop's page and under each group (P1.03, P2.05).
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001610' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '161@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 6) n;
insert into public.workshops (id, name, slug, audience, published_at, closes) values
  ('00000000-0000-7000-8000-0000000161a1', 'Shown 161', 'shown-161', '{"see": {"mode": "anyone"}, "apply": {"mode": "members"}}', now(), 'last'),
  ('00000000-0000-7000-8000-0000000161a2', 'Nobody 161', 'nobody-161', '{"see": {"mode": "anyone"}, "apply": {"mode": "members"}}', now(), 'last');
insert into public.workshop_groups (id, workshop, position, name) values
  ('00000000-0000-7000-8000-0000000161b1', '00000000-0000-7000-8000-0000000161a1', 1, 'A'),
  ('00000000-0000-7000-8000-0000000161b2', '00000000-0000-7000-8000-0000000161a1', 2, 'B');
-- 1 runs it; 2 takes group A, 3 every group and leads, 4 teaches a session, 5 only organises.
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000016101', 'workshops', '00000000-0000-7000-8000-0000000161a1', true, true);
insert into public.workshop_team (workshop, person, lead, role, added_at) values
  ('00000000-0000-7000-8000-0000000161a1', '00000000-0000-7000-8000-000000016102', false, 'instructor', now() - interval '4 days'),
  ('00000000-0000-7000-8000-0000000161a1', '00000000-0000-7000-8000-000000016103', true, 'instructor', now() - interval '3 days'),
  ('00000000-0000-7000-8000-0000000161a1', '00000000-0000-7000-8000-000000016104', false, 'teacher', now() - interval '2 days'),
  ('00000000-0000-7000-8000-0000000161a1', '00000000-0000-7000-8000-000000016105', false, 'organiser', now() - interval '1 day');
insert into public.workshop_team_groups (workshop, person, grp) values
  ('00000000-0000-7000-8000-0000000161a1', '00000000-0000-7000-8000-000000016102', '00000000-0000-7000-8000-0000000161b1');

set local role anon;
select is(public.workshop_page('shown-161') -> 'instructors', '["Person 3", "Person 2", "Person 4"]'::jsonb, 'the page names who teaches, the lead first, organisers aside');
select ok(not public.workshop_page('nobody-161') ? 'instructors', 'nobody teaches: nothing said');
select throws_ok($$select app.instructor_names('00000000-0000-7000-8000-0000000161a1')$$, '42501', null, 'not asked directly');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000016101", "role": "authenticated"}';
select is(public.workshop_people('00000000-0000-7000-8000-0000000161a1') #> '{groups,0,instructors}', '["Person 3", "Person 2"]'::jsonb, 'group A: its own, and who takes every group');
select is(public.workshop_people('00000000-0000-7000-8000-0000000161a1') #> '{groups,1,instructors}', '["Person 3"]'::jsonb, 'group B: only who takes every group');
select is(public.workshop_people('00000000-0000-7000-8000-0000000161a1') #>> '{groups,1,name}', 'B', 'the rest of a group is as before');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000161a1') - array(select k from jsonb_object_keys(public.workshop_manage('00000000-0000-7000-8000-0000000161a1')) k where k not in ('groups', 'instructors')),
  '{"groups": 2, "instructors": 3}'::jsonb, 'its management counts the groups and who teaches');

reset role;
update public.profiles set closed_at = now() where id = '00000000-0000-7000-8000-000000016103';
select is(public.workshop_page('shown-161') -> 'instructors', '["Person 2", "Person 4"]'::jsonb, 'a closed account isn''t named');
delete from public.workshop_team where workshop = '00000000-0000-7000-8000-0000000161a1';
select ok(not (public.workshop_people('00000000-0000-7000-8000-0000000161a1') -> 'groups' -> 0) ? 'instructors', 'no team: no line');

select * from finish();
rollback;
