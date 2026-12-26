-- pgTAP tests for whether applicants are free at the sessions (P2.02).
begin;
create extension if not exists pgtap with schema extensions;
select plan(8);
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000164' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '164@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 5) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000164' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000164a1'::uuid $$;
create function pg_temp.d(n int) returns date language sql as $$ select (now() at time zone 'Africa/Algiers')::date + n $$;
insert into public.workshops (id, name, slug, audience, published_at) values (pg_temp.w(), 'Free', 'free-164', '{"see": {"mode": "accounts"}}', now());
-- One is over; one has its end, one doesn't, one has no hour yet.
insert into public.workshop_sessions (workshop, position, day, starts, ends) values
  (pg_temp.w(), 1, pg_temp.d(-3), '14:00', '16:00'), (pg_temp.w(), 2, pg_temp.d(3), '14:00', '15:00'),
  (pg_temp.w(), 3, pg_temp.d(4), '14:00', null), (pg_temp.w(), 4, pg_temp.d(5), null, null);
-- 1 reviews and sees availability; 2 only reviews.
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.p(1), 'workshops', true, true), (pg_temp.p(1), 'schedules', true, false), (pg_temp.p(2), 'workshops', true, true);
insert into public.workshop_applications (workshop, person, status, sent_at) select pg_temp.w(), pg_temp.p(n), 'sent', now() from generate_series(3, 5) n;
-- 3 is away one day until 16:00; 4 only wrote they are free; 5 wrote nothing and has no timetable.
insert into public.own_times (person, day, starts, ends, kind) values
  (pg_temp.p(3), pg_temp.d(4) - app.saturday(pg_temp.d(4)), '15:30', '16:00', 'away'),
  (pg_temp.p(4), pg_temp.d(3) - app.saturday(pg_temp.d(3)), '13:00', '17:00', 'free');
create function pg_temp.free(n int) returns jsonb language sql as $$
  select x -> 'free' from jsonb_array_elements(public.workshop_applications_list(pg_temp.w()) -> 'people') x where x ->> 'person' = pg_temp.p(n)::text $$;
select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(1), 'role', 'authenticated')::text, true);
set local role authenticated;
select is(jsonb_array_length(pg_temp.free(3)), 2, 'only the sessions still to come that have an hour');
select is(pg_temp.free(3) -> 0, jsonb_build_object('day', to_char(pg_temp.d(3), 'YYYY-MM-DD'), 'starts', '14:00'), 'free at the first');
select is(pg_temp.free(3) -> 1, jsonb_build_object('day', to_char(pg_temp.d(4), 'YYYY-MM-DD'), 'starts', '14:00', 'busy', 'away', 'until', '16:00'), 'away during the second, which lasts two hours when no end is written');
select ok(not (pg_temp.free(4) -> 0) ? 'busy' and not (pg_temp.free(4) -> 1) ? 'busy', 'free at both');
select is(pg_temp.free(5), null, 'no timetable and nothing written: nothing said');
select throws_ok($$select * from app.applicants_free(pg_temp.w(), pg_temp.p(1))$$, '42501', null, 'only through the applications');
select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(2), 'role', 'authenticated')::text, true);
select is(pg_temp.free(3), null, 'a reviewer who doesn''t see availability reads nothing about it');
select is(jsonb_array_length(public.workshop_applications_list(pg_temp.w()) -> 'people'), 3, 'and the applications as before');
select * from finish();
rollback;
