-- pgTAP tests for whether applicants came to earlier workshops (P2.02, P2.03).
begin;
create extension if not exists pgtap with schema extensions;
select plan(6);
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000117' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '117@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 5) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000117' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000117a' || n)::uuid $$;
create function pg_temp.s(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000117b' || n)::uuid $$;
-- 1 is open now; 2 took place in March (two sessions, a third nobody marked); 3 in February, never marked.
insert into public.workshops (id, name, slug, audience, published_at) values
  (pg_temp.w(1), 'Now', 'now-117', '{"see": {"mode": "accounts"}}', now()),
  (pg_temp.w(2), 'Arduino', 'arduino-117', '{"see": {"mode": "accounts"}}', '2026-02-01'),
  (pg_temp.w(3), 'KiCad', 'kicad-117', '{"see": {"mode": "accounts"}}', '2026-01-01');
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  (pg_temp.s(1), pg_temp.w(2), 1, '2026-03-01', '14:00'), (pg_temp.s(2), pg_temp.w(2), 2, '2026-03-02', '14:00'),
  (pg_temp.s(3), pg_temp.w(2), 3, '2026-03-03', '14:00'), (pg_temp.s(4), pg_temp.w(3), 1, '2026-02-01', '14:00');
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.p(1), 'workshops', true, true);
insert into public.workshop_applications (workshop, person, status, sent_at) select pg_temp.w(1), pg_temp.p(n), 'sent', now() from generate_series(2, 5) n;
insert into public.workshop_applications (workshop, person, status, sent_at, decided_at, answered_at) values
  (pg_temp.w(2), pg_temp.p(2), 'accepted', '2026-02-10', '2026-02-12', '2026-02-12'),
  (pg_temp.w(2), pg_temp.p(3), 'accepted', '2026-02-10', '2026-02-12', '2026-02-12'),
  (pg_temp.w(2), pg_temp.p(4), 'accepted', '2026-02-10', '2026-02-12', null),
  (pg_temp.w(3), pg_temp.p(2), 'accepted', '2026-01-10', '2026-01-12', '2026-01-12'),
  (pg_temp.w(2), pg_temp.p(5), 'declined', '2026-02-10', '2026-02-12', '2026-02-12');
insert into public.workshop_attendance (session, person, status) values
  (pg_temp.s(1), pg_temp.p(2), 'present'), (pg_temp.s(2), pg_temp.p(2), 'justified');
create function pg_temp.past(n int) returns jsonb language sql as $$
  select x -> 'past' from jsonb_array_elements(public.workshop_applications_list(pg_temp.w(1)) -> 'people') x where x ->> 'person' = pg_temp.p(n)::text $$;
select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(1), 'role', 'authenticated')::text, true);
set local role authenticated;
select is(pg_temp.past(2), '[{"name": "Arduino", "year": 2026, "held": 2, "came": 1, "justified": 1}, {"name": "KiCad", "year": 2026, "held": 0, "came": 0, "justified": 0}]'::jsonb, 'latest first, only sessions where attendance was taken');
select is(pg_temp.past(3), '[{"name": "Arduino", "year": 2026, "held": 2, "came": 0, "justified": 0}]'::jsonb, 'not marked where others were: absent');
select is(pg_temp.past(4), null, 'never told they were in');
select is(pg_temp.past(5), null, 'not accepted');
select throws_ok($$select app.came_before(pg_temp.p(2), pg_temp.w(1))$$, '42501', null, 'only through the applications');
reset role;
-- Two groups, and attendance taken in the first only.
insert into public.workshop_groups (id, workshop, name, position) values (pg_temp.s(8), pg_temp.w(2), 'A', 1), (pg_temp.s(9), pg_temp.w(2), 'B', 2);
insert into public.workshop_places (application, grp)
  select a.id, case when a.person = pg_temp.p(2) then pg_temp.s(8) else pg_temp.s(9) end
    from public.workshop_applications a where a.workshop = pg_temp.w(2) and a.status = 'accepted' and a.answered_at is not null;
select is((app.came_before(pg_temp.p(3), pg_temp.w(1)) -> 0 ->> 'held')::int, 0, 'another group''s attendance says nothing of them');
select * from finish();
rollback;
