-- pgTAP tests for my sessions at the club in My schedule (P7.10).
begin;
create extension if not exists pgtap with schema extensions;
select plan(5);

-- 1 is accepted, in a group with its own time; 2 is the app admin; 3 waits for an answer.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000182' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '182@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 3) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000182' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.x(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000182' || n)::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.title_holders (person, title) select pg_temp.p(2), id from public.titles where builtin = 'app_admin';
insert into public.workshops (id, name, slug, published_at, default_room) values (pg_temp.x('a1'), 'Robots 182', 'robots-182', now(), 'A103');
insert into public.workshop_sessions (id, workshop, position, day, starts, ends) values
  (pg_temp.x('b1'), pg_temp.x('a1'), 1, '2030-01-05', '18:00', '20:00'),
  (pg_temp.x('b2'), pg_temp.x('a1'), 2, '2030-01-07', '18:00', null),
  (pg_temp.x('b3'), pg_temp.x('a1'), 3, '2030-01-14', '18:00', '20:00');
insert into public.workshop_groups (id, workshop, position, name) values (pg_temp.x('c1'), pg_temp.x('a1'), 1, 'A');
insert into public.workshop_group_times (grp, session, day, starts, ends, room) values (pg_temp.x('c1'), pg_temp.x('b1'), '2030-01-06', '16:00', '18:00', 'Lab B12');
insert into public.workshop_applications (id, workshop, person, status, answered_at) values
  (pg_temp.x('d1'), pg_temp.x('a1'), pg_temp.p(1), 'accepted', now()),
  (pg_temp.x('d3'), pg_temp.x('a1'), pg_temp.p(3), 'accepted', null);
insert into public.workshop_places (application, grp) values (pg_temp.x('d1'), pg_temp.x('c1'));

set local role authenticated;
select pg_temp.me(1);
select is(public.schedule_week('2030-01-05') -> 'club',
  '[{"day": 1, "from": "16:00", "to": "18:00", "name": "Robots 182", "room": "Lab B12"}, {"day": 2, "from": "18:00", "name": "Robots 182", "room": "A103"}]'::jsonb,
  'my group''s own time, then the session''s');
select is(jsonb_array_length(public.schedule_week('2030-01-12') -> 'club'), 1, 'each week its own');
select ok(not public.schedule_week('2030-01-19') ? 'club', 'none that week');
select pg_temp.me(3);
select ok(not public.schedule_week('2030-01-05') ? 'club', 'not before the answer is sent');
select pg_temp.me(2);
select ok(not public.schedule_week('2030-01-05', pg_temp.p(1)) ? 'club', 'not in somebody else''s week');
select * from finish();
rollback;
