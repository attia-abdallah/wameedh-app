-- pgTAP tests: Our members' projects (P6.20, P6.21), 1 Jan 2027.
begin;
create extension if not exists pgtap with schema extensions;
select plan(27);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000201' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'writer201'), ('02', 'member201')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000201' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000201%s", "role": "authenticated"}', n), true) $$;
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.id('01'), 'club_posts', true, true);
create function pg_temp.entry(n text, more jsonb default '{}') returns jsonb language sql as $$
  select jsonb_build_object('id', pg_temp.id(n), 'event', 'Work ' || n, 'work', 'bachelor', 'publish', true,
    'audience', '{"see": {"mode": "anyone", "groups": []}}'::jsonb) || more $$;
create function pg_temp.works() returns text language sql as $$
  select string_agg(right(x ->> 'id', 2), ' ' order by n) from jsonb_array_elements(public.achievements_home() -> 'works') with ordinality w (x, n)
   where x ->> 'id' like '%-0000000201%' $$;
create function pg_temp.said(n text) returns text language sql security definer as $$
  select string_agg(e ->> 'kind', ' ' order by (e ->> 'id')::bigint) from jsonb_array_elements(app.audit_json(null)) e
   where e ->> 'place' = 'Work ' || n $$;
grant execute on all functions in schema pg_temp to authenticated, anon;

set local role authenticated;
select pg_temp.as_who('02');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1')) $$, '42501', null, 'a member adds no project');
select throws_ok($$ select public.show_member_work(pg_temp.id('c1'), true) $$, '42501', null, 'nor shows one');
select throws_ok($$ select public.order_member_works(array[pg_temp.id('c1')]) $$, '42501', null, 'nor orders them');

select pg_temp.as_who('01');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c1', jsonb_build_object('day', '2026-01-01',
  'team', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02')), jsonb_build_object('name', 'Lina H'))))) $$, 'a project');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c9', jsonb_build_object('work', repeat('x', 61)))) $$, '22023', null, 'its kind is short');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c2', '{"work": ""}')) $$, 'one without a kind');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c3')) $$, 'a third');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c4') - 'work') $$, 'and a result');
select is(pg_temp.works(), 'c3 c2 c1', 'the newest first, without the result');
select is((select count(*) from jsonb_array_elements(public.achievements_home() -> 'results') x where x ->> 'id' like '%-0000000201%'), 1::bigint, 'the results without them');
select lives_ok($$ select public.order_member_works(array[pg_temp.id('c1'), pg_temp.id('c2')]) $$, 'put in order');
select is(pg_temp.works(), 'c3 c1 c2', 'one it didn''t name stays above');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c1', jsonb_build_object('event', 'Inverter', 'work', 'My kind', 'publish', false,
  'team', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02')))))) $$, 'changed');
select is(pg_temp.works(), 'c3 c1 c2', 'it keeps its place');
select is(public.achievement_page(pg_temp.id('c1')) ->> 'work', 'My kind', 'a kind of their own');
select is(public.achievement_page(pg_temp.id('c1')) ? 'draft', false, 'and still shown');

select lives_ok($$ select public.show_member_work(pg_temp.id('c3'), false) $$, 'hidden');
select throws_ok($$ select public.show_member_work(pg_temp.id('c4'), false) $$, 'P0002', null, 'a result isn''t hidden this way');
select is(pg_temp.works(), 'c3 c1 c2', 'who writes sees it still');
set local role anon;
select set_config('request.jwt.claims', '{"role": "anon"}', true);
select is(pg_temp.works(), 'c1 c2', 'a visitor doesn''t');
select throws_ok($$ select public.achievement_page(pg_temp.id('c3')) $$, 'P0002', null, 'nor by its address');
select throws_ok($$ select public.show_member_work(pg_temp.id('c3'), true) $$, '42501', null, 'and shows nothing');
set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.show_member_work(pg_temp.id('c3'), true) $$, 'shown again');
select is(public.achievement_page(pg_temp.id('c4')) ? 'others', false, 'a project isn''t a result of the club');
select pg_temp.as_who('02');
select is(public.public_profile(pg_temp.id('02')) #>> '{results,0,work}', 'My kind', 'the profile has the project');
reset role;
select is(pg_temp.said('c3'), 'work_added work_hidden work_shown', 'the log says each, and not its place');
select is(pg_temp.said('c4'), 'result_published', 'a result stays a result');
select * from finish();
rollback;
