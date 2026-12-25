-- pgTAP tests for the team of a workshop (P2.13).
begin;
create extension if not exists pgtap with schema extensions;
select plan(33);

-- 1 created the workshop, 2 gives powers club-wide, 3 will lead, 4 and 5 join, 6 has nothing.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000113' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '113@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 6) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000113' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000113a1'::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, slug, published_at, created_by) values
  (pg_temp.w(), 'Python 113', 'python-113', now(), pg_temp.p(1)),
  ('00000000-0000-7000-8000-0000000113a2', 'Other 113', 'other-113', now(), null);
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000113b1', pg_temp.w(), 1, '2030-01-05'),
  ('00000000-0000-7000-8000-0000000113b2', '00000000-0000-7000-8000-0000000113a2', 1, '2030-01-05');
insert into public.workshop_groups (id, workshop, position, name) values ('00000000-0000-7000-8000-0000000113c1', pg_temp.w(), 1, 'A');
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.p(2), 'titles', true, true), (pg_temp.p(2), 'workshops', true, true);
select ok('instructors' = any (app.workshop_missing(w)), 'nobody teaches yet') from public.workshops w where w.id = pg_temp.w();

set local role authenticated;
select pg_temp.me(6);
select throws_ok($$select public.workshop_team(pg_temp.w())$$, '42501', null, 'not for everyone');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(6), 'instructor', '{}', '{}')$$, '42501', null, 'nor changed by them');
select throws_ok($$select public.workshop_team(gen_random_uuid())$$, 'P0002', null, 'no such workshop');

select pg_temp.me(1);
select is(public.workshop_team(pg_temp.w()) -> 'people', '[]'::jsonb, 'empty at first');
select is(public.workshop_team(pg_temp.w()) ->> 'may_edit', 'true', 'who created it names people');
select is(public.workshop_team(pg_temp.w()) ->> 'may_empower', 'false', 'and gives no powers');
select lives_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{00000000-0000-7000-8000-0000000113c1}', '{00000000-0000-7000-8000-0000000113b1}')$$, 'an instructor of group A');
select is((public.workshop_team(pg_temp.w()) #> '{people,0}') - 'id', '{"name": "Guest 4", "role": "instructor", "groups": ["00000000-0000-7000-8000-0000000113c1"], "sessions": ["00000000-0000-7000-8000-0000000113b1"]}'::jsonb, 'as said');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{}', '{}', true)$$, '42501', null, 'not made lead by them');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{}', '{}', null, '{"attendance": {"view": true}}')$$, '42501', null, 'nor given powers');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), null, '{}', '{00000000-0000-7000-8000-0000000113b2}')$$, '22023', null, 'not a session of another workshop');
select throws_ok($$select public.save_team_member(pg_temp.w(), gen_random_uuid(), null, '{}', '{}')$$, 'P0002', null, 'nobody there');
reset role;
select ok(not 'instructors' = any (app.workshop_missing(w)), 'someone teaches') from public.workshops w where w.id = pg_temp.w();
set local role authenticated;

select pg_temp.me(2);
select lives_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(3), null, '{}', '{}', true)$$, 'who gives powers makes a lead');
select pg_temp.me(3);
select ok(public.has_power('attendance', true, pg_temp.w()), 'the lead has every workshop power');
select ok(not public.has_power('attendance', true, '00000000-0000-7000-8000-0000000113a2'), 'there only');
select ok(not public.has_power('inventory', true, pg_temp.w()), 'and none of the club''s');
select is(public.my_powers() -> 'some' ? 'workshops', true, 'Workshop management opens');
select is(jsonb_array_length(public.workshop_management() -> 'published'), 1, 'with that workshop only');
select lives_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(5), 'Photos', '{}', '{}', null, '{"attendance": {"view": true, "edit": true}, "messages": {"view": true, "edit": false}}')$$, 'the lead gives powers');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(5), null, '{}', '{}', null, '{"inventory": {"view": true}}')$$, '22023', null, 'for the workshop only');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(3), null, '{}', '{}', false)$$, '42501', null, 'not on themselves');

select pg_temp.me(5);
select is(public.my_powers() -> 'some', '["messages", "attendance"]'::jsonb, 'theirs');
select ok(public.has_power('attendance', true, pg_temp.w()), 'held');
select is(public.workshop_manage(pg_temp.w()) ->> 'team', '3', 'Manage opens and counts the team');

select pg_temp.me(1);
select throws_ok($$select public.remove_team_member(pg_temp.w(), pg_temp.p(5))$$, '42501', null, 'taking powers away needs the right too');
select lives_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(5), 'organiser', '{}', '{}')$$, 'renaming leaves the powers');
select pg_temp.me(3);
select is(public.workshop_team(pg_temp.w()) #> '{people,2,powers}', '{"messages": {"view": true, "edit": false}, "attendance": {"view": true, "edit": true}}'::jsonb, 'still there');
select lives_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(5), 'organiser', '{}', '{}', null, '{"messages": {"view": true, "edit": true}}')$$, 'changing them');
reset role;
select is((select jsonb_agg(power) from public.person_powers where event = pg_temp.w()), '["messages"]'::jsonb, 'what is left out is taken away');
set local role authenticated;
select pg_temp.me(3);
select lives_ok($$select public.remove_team_member(pg_temp.w(), pg_temp.p(5))$$, 'removed');
reset role;
select is((select count(*)::int from public.person_powers where event = pg_temp.w()), 0, 'with their powers');
select * from finish();
rollback;
