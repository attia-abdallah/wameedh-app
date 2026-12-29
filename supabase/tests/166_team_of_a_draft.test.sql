-- pgTAP tests: the Instructors ticket of a draft lets its person name who teaches (P1.12, P2.13).
begin;
create extension if not exists pgtap with schema extensions;
select plan(13);

-- 1 made the draft, 2 gets the Instructors ticket, 3 the Seats one, 4 will teach.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000166' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '166@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 4) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000166' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000166a1'::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, created_by) values
  (pg_temp.w(), 'Draft 166', pg_temp.p(1)), ('00000000-0000-7000-8000-0000000166a2', 'Other 166', pg_temp.p(1));

set local role authenticated;
select pg_temp.me(1);
select is(public.workshop_team(pg_temp.w()) ->> 'may_edit', 'true', 'a draft has a team too');
select lives_ok($$select public.send_workshop_tickets(pg_temp.w(), jsonb_build_array(
  jsonb_build_object('part', 'instructors', 'people', jsonb_build_array(pg_temp.p(2))),
  jsonb_build_object('part', 'seats', 'people', jsonb_build_array(pg_temp.p(3)))))$$, 'two parts are sent');

select pg_temp.me(3);
select throws_ok($$select public.workshop_team(pg_temp.w())$$, '42501', null, 'the seats ticket opens no team');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{}', '{}')$$, '42501', null, 'and names nobody');

select pg_temp.me(2);
select is(public.workshop_team(pg_temp.w()) ->> 'may_edit', 'true', 'the instructors ticket does');
select is(public.workshop_team(pg_temp.w()) ->> 'may_empower', 'false', 'without giving powers');
select throws_ok($$select public.workshop_team('00000000-0000-7000-8000-0000000166a2')$$, '42501', null, 'for that workshop only');
select lives_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{}', '{}')$$, 'they name who teaches');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{}', '{}', true)$$, '42501', null, 'not who leads');
select throws_ok($$select public.save_team_member(pg_temp.w(), pg_temp.p(4), 'instructor', '{}', '{}', null, '{"attendance": {"view": true}}')$$, '42501', null, 'nor their powers');
reset role;
select ok(not 'instructors' = any (app.workshop_missing(w)), 'the part is filled') from public.workshops w where w.id = pg_temp.w();
set local role authenticated;
select pg_temp.me(2);
select lives_ok($$select public.remove_team_member(pg_temp.w(), pg_temp.p(4))$$, 'and they take them off');
select is(public.workshop_team(pg_temp.w()) -> 'people', '[]'::jsonb, 'nobody again');
select * from finish();
rollback;
