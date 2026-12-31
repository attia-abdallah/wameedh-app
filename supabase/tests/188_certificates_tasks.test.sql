-- pgTAP tests: the tasks and the sign-offs beside each certificate (P4.02).
begin;
create extension if not exists pgtap with schema extensions;
select plan(9);

-- 1 confirms, 2 and 3 were accepted, 4 mentors their team, 5 organises.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000188' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '188@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 5) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000188' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000188a1'::uuid $$;
create function pg_temp.t(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000188c' || n)::uuid $$;
create function pg_temp.c(n int) returns jsonb language sql as $$
  select jsonb_path_query_first(public.workshop_certificates(pg_temp.w()), '$.certificates[*] ? (@.person == $p)', jsonb_build_object('p', pg_temp.p(n))) $$;
insert into public.workshops (id, name, slug, published_at) values (pg_temp.w(), 'Arduino 188', 'arduino-188', now());
insert into public.workshop_sessions (workshop, position, day, starts, ends) values (pg_temp.w(), 1, '2026-02-01', '14:00', '16:00');
insert into public.workshop_applications (workshop, person, status, answered_at) values
  (pg_temp.w(), pg_temp.p(2), 'accepted', now()), (pg_temp.w(), pg_temp.p(3), 'accepted', now());
insert into public.person_powers (person, power, event, can_view, can_edit)
select pg_temp.p(1), k, pg_temp.w(), true, true from unnest(array['certificates', 'certificates_create', 'certificates_confirm']) k;

set local role authenticated;
select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(1), 'role', 'authenticated')::text, true);
select is(public.workshop_certificates(pg_temp.w()) -> 'tasks', null, 'a workshop without tasks says nothing of them');
select is(public.workshop_certificates(pg_temp.w()) -> 'signs', null, 'nor of signing off');
reset role;

insert into public.workshop_tasks (id, workshop, position, title, counts) values
  (pg_temp.t(1), pg_temp.w(), 1, 'Blink', true), (pg_temp.t(2), pg_temp.w(), 2, 'Read a sensor', true), (pg_temp.t(3), pg_temp.w(), 3, 'For fun', false);
insert into public.task_work (task, person, handed_at, done_at) values (pg_temp.t(1), pg_temp.p(2), now(), now()), (pg_temp.t(2), pg_temp.p(2), now(), null);
insert into public.workshop_teams (workshop, position, people, mentor) values (pg_temp.w(), 0, 4, pg_temp.p(4));
insert into public.workshop_sign_offs (workshop, person, by) values (pg_temp.w(), pg_temp.p(2), pg_temp.p(4)), (pg_temp.w(), pg_temp.p(3), pg_temp.p(5));

set local role authenticated;
select is((select jsonb_agg(x -> 'title') from jsonb_array_elements(public.workshop_certificates(pg_temp.w()) -> 'tasks') x),
  '["Blink", "Read a sensor"]'::jsonb, 'the tasks that count, in their order');
select is(public.workshop_certificates(pg_temp.w()) -> 'signs', 'true'::jsonb, 'somebody signs off');
select is((select jsonb_object_agg(k, v -> 'state') from jsonb_each(pg_temp.c(2) -> 'tasks') e (k, v)),
  jsonb_build_object(pg_temp.t(1), 'done', pg_temp.t(2), 'handed'), 'how each of theirs stands');
select ok((select bool_and(v ->> 'state' not in ('done', 'handed')) from jsonb_each(pg_temp.c(3) -> 'tasks') e (k, v)), 'nothing handed in');
select is(pg_temp.c(2) -> 'signed', '{"by": "Guest 4", "mentor": true}'::jsonb, 'signed off by the mentor');
select is(pg_temp.c(3) -> 'signed', '{"by": "Guest 5"}'::jsonb, 'or by an organiser');
select is(pg_temp.c(4) -> 'tasks', null, 'who ran it has none');
reset role;
select * from finish();
rollback;
