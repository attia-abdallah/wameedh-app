-- pgTAP tests for a title given for one workshop (P0.32 step 4).
begin;
create extension if not exists pgtap with schema extensions;
select plan(24);

-- 1 is the app admin, 2 gets a title for one workshop, 3 only a power, 4 has nothing.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000181' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '181@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 4) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000181' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000181a' || n)::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
create function pg_temp.t(b text) returns uuid language sql as $$ select id from public.titles where builtin = b $$;
insert into public.title_holders (person, title) values (pg_temp.p(1), pg_temp.t('app_admin'));
insert into public.workshops (id, name, slug, published_at) values
  (pg_temp.w(1), 'Robots 181', 'robots-181', now()), (pg_temp.w(2), 'Over 181', 'over-181', now()), (pg_temp.w(3), 'No days 181', 'no-days-181', null);
insert into public.workshop_sessions (workshop, position, day) values (pg_temp.w(1), 1, '2030-01-05'), (pg_temp.w(2), 1, '2020-01-05');

set local role authenticated;
select pg_temp.me(4);
select throws_ok($$select public.workshops_to_give_in()$$, '42501', null, 'the list is for who gives titles');
select pg_temp.me(1);
select ok(public.workshops_to_give_in() @> jsonb_build_array(jsonb_build_object('id', pg_temp.w(1), 'name', 'Robots 181')), 'a workshop to come is there');
select ok(public.workshops_to_give_in() @> jsonb_build_array(jsonb_build_object('id', pg_temp.w(3))), 'so is one whose days are not said');
select ok(not public.workshops_to_give_in() @> jsonb_build_array(jsonb_build_object('id', pg_temp.w(2))), 'one that is over is not');

select throws_ok($$select public.give_titles(pg_temp.p(2), array[pg_temp.t('media_team')], '[]', null, 'event')$$, '22023', null, 'ending with a workshop needs one');
select throws_ok($$select public.give_titles(pg_temp.p(2), array[pg_temp.t('media_team')], '[]', pg_temp.w(1), 'mandate')$$, '22023', null, 'one workshop has nothing to do with the mandate');
select throws_ok($$select public.give_titles(pg_temp.p(2), array[pg_temp.t('media_team')], '[]', gen_random_uuid(), 'event')$$, 'P0002', null, 'no such workshop');
select throws_ok($$select public.give_titles(pg_temp.p(2), '{}', '[{"key": "people", "view": true}]', pg_temp.w(1), 'event')$$, '22023', null, 'a power of the whole club is not given for one workshop');
select lives_ok($$select public.give_titles(pg_temp.p(2), array[pg_temp.t('media_team')], '[{"key": "attendance", "view": true, "edit": true}]', pg_temp.w(1), 'event')$$, 'given for one workshop');
select lives_ok($$select public.give_titles(pg_temp.p(3), '{}', '[{"key": "attendance", "view": true}]', pg_temp.w(1), 'always')$$, 'a power alone, with no end');
reset role;
select ok(app.holds(pg_temp.p(2), 'pictures', true, pg_temp.w(1)), 'the title works there');
select ok(not app.holds(pg_temp.p(2), 'pictures', true, null), 'not in the whole club');
select ok(not app.holds(pg_temp.p(2), 'pictures', true, pg_temp.w(3)), 'nor in another workshop');
select is((select data ->> 'event' from public.inbox_notes where person = pg_temp.p(2) and kind = 'title_given'), pg_temp.w(1)::text, 'the note says which');

set local role authenticated;
select is((select x ->> 'place' from jsonb_array_elements(public.person_card(pg_temp.p(2)) -> 'titles') x where x ->> 'builtin' = 'media_team'), 'Robots 181', 'the person''s page says which');
select is((select x ->> 'place' from jsonb_array_elements(public.person_card(pg_temp.p(3)) -> 'powers') x), 'Robots 181', 'for a power too');
select is((select x -> 'titles' -> 0 ->> 'builtin' from jsonb_array_elements(public.workshop_team(pg_temp.w(1)) -> 'people') x where x ->> 'id' = pg_temp.p(2)::text), 'media_team', 'on the workshop''s team');
select is((public.workshop_manage(pg_temp.w(1)) ->> 'team')::int, 2, 'counted there');
reset role;

select app.end_event_titles();
select is((select count(*)::int from public.title_holders where event = pg_temp.w(1)), 1, 'kept until the workshop ends');
update public.workshop_sessions set day = (now() at time zone 'Africa/Algiers')::date - 1 where workshop = pg_temp.w(1);
select app.end_event_titles();
select is((select count(*)::int from public.title_holders where event = pg_temp.w(1)), 0, 'gone the day after');
select is((select array_agg(person) from public.person_powers where event = pg_temp.w(1)), array[pg_temp.p(3)], 'its extra powers too, those with no end stay');

set local role authenticated;
select pg_temp.me(1);
select public.give_titles(pg_temp.p(2), array[pg_temp.t('media_team')], '[]', pg_temp.w(3), 'event');
reset role;
select app.end_event_titles();
select is((select count(*)::int from public.title_holders where event = pg_temp.w(3)), 1, 'kept while its days are not said');
set local role authenticated;
select lives_ok($$select public.remove_team_member(pg_temp.w(3), pg_temp.p(2))$$, 'taken off the team');
reset role;
select is((select count(*)::int from public.title_holders where event = pg_temp.w(3)), 0, 'with the title');
select * from finish();
rollback;
