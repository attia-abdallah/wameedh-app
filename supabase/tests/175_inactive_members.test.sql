-- pgTAP tests: Inactive members (P8.02), Active again (P8.03) and the reliability record (P8.04).
begin;
create extension if not exists pgtap with schema extensions;

select plan(38);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000993' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Giver175'), ('02', 'Reader175'), ('03', 'Quiet175'), ('04', 'Came175'), ('05', 'Tasked175'),
  ('06', 'New175'), ('07', 'Board175'), ('08', 'Plain175'), ('09', 'Never175')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000993' || n)::uuid $$;
create function pg_temp.t(b text) returns uuid language sql stable security definer as $$ select id from public.titles where builtin = b $$;
create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.id(who), 'role', 'authenticated')::text, true)
$$;
-- Titles given two years ago, except to New175.
insert into public.title_holders (person, title, since, lasts)
select pg_temp.id(n), pg_temp.t(t), now() - ago, 'mandate' from (values
  ('03', 'member', interval '2 years'), ('03', 'media_team', interval '2 years'), ('04', 'member', interval '2 years'),
  ('05', 'member', interval '2 years'), ('06', 'member', interval '10 days'), ('07', 'member', interval '2 years'),
  ('07', 'head_of_media', interval '2 years'), ('09', 'member', interval '2 years')) as x (n, t, ago);
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.id('01'), 'titles', true, true), (pg_temp.id('02'), 'people', true, false);

insert into public.workshops (id, name, published_at, created_by) values
  ('00000000-0000-7000-8000-000000099380', 'Embedded175', now(), pg_temp.id('08'));
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  ('00000000-0000-7000-8000-000000099381', '00000000-0000-7000-8000-000000099380', 1, (now() at time zone 'Africa/Algiers')::date - 4, '10:00'),
  ('00000000-0000-7000-8000-000000099382', '00000000-0000-7000-8000-000000099380', 2, (now() at time zone 'Africa/Algiers')::date - 3, '10:00'),
  ('00000000-0000-7000-8000-000000099383', '00000000-0000-7000-8000-000000099380', 3, (now() at time zone 'Africa/Algiers')::date - 2, '10:00'),
  ('00000000-0000-7000-8000-000000099384', '00000000-0000-7000-8000-000000099380', 4, (now() at time zone 'Africa/Algiers')::date + 9, '10:00');
create function pg_temp.s(n int) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-00000009938' || n)::uuid $$;
insert into public.workshop_applications (workshop, person, status) values
  ('00000000-0000-7000-8000-000000099380', pg_temp.id('04'), 'accepted'), ('00000000-0000-7000-8000-000000099380', pg_temp.id('09'), 'declined');
-- Came late to the first, on time to the second.
insert into public.workshop_attendance (session, person, status, at, how) values
  (pg_temp.s(1), pg_temp.id('04'), 'present', ((now() at time zone 'Africa/Algiers')::date - 4 + time '10:21') at time zone 'Africa/Algiers', 'scan'),
  (pg_temp.s(2), pg_temp.id('04'), 'present', ((now() at time zone 'Africa/Algiers')::date - 3 + time '10:15') at time zone 'Africa/Algiers', 'scan'),
  -- Quiet175 was let in, long ago.
  (pg_temp.s(1), pg_temp.id('03'), 'present', now() - interval '300 days', 'hand');
insert into public.tasks (id, title, status, done_at) values ('00000000-0000-7000-8000-000000099390', 'Pictures', 'done', now() - interval '5 days');
insert into public.task_people (task, person, took) values ('00000000-0000-7000-8000-000000099390', pg_temp.id('05'), true);

create function pg_temp.names(part text) returns text language sql as $$
  select string_agg(x ->> 'name', ', ' order by x ->> 'name') from jsonb_array_elements(public.inactive_members() -> part) x where x ->> 'name' like '%175'
$$;
create function pg_temp.one(part text, who text) returns jsonb language sql as $$
  select x from jsonb_array_elements(public.inactive_members() -> part) x where x ->> 'name' = who
$$;
grant execute on all functions in schema pg_temp to authenticated;

set local role authenticated;
select pg_temp.i_am('08');
select throws_ok('select public.inactive_members()', '42501', null, 'someone without a power doesn''t see who is inactive');
select throws_ok($$ select public.person_attendance(pg_temp.id('04')) $$, '42501', null, 'nor how often someone came');
select throws_ok($$ select public.set_inactive_after(12) $$, '42501', null, 'nor changes the window');

select pg_temp.i_am('02');
select is(pg_temp.names('inactive'), 'Never175, Quiet175', 'no check-in, no task, no new title, no board title');
select is(public.inactive_members() ->> 'may', 'false', 'whoever sees people reads it only');
select is(pg_temp.one('inactive', 'Quiet175') ->> 'may', 'false', 'and takes nobody''s titles');
select is(pg_temp.one('inactive', 'Quiet175') ->> 'checked', to_char((now() - interval '300 days') at time zone 'Africa/Algiers', 'YYYY-MM-DD'), 'the last check-in');
select ok(not pg_temp.one('inactive', 'Quiet175') ? 'task', 'no task done');
select ok(not pg_temp.one('inactive', 'Never175') ? 'checked', 'never checked in');
select is(jsonb_array_length(pg_temp.one('inactive', 'Quiet175') -> 'titles'), 2, 'with the titles');
select throws_ok($$ select public.take_inactive_titles(jsonb_build_array(jsonb_build_object('person', pg_temp.id('03'), 'titles', jsonb_build_array(pg_temp.t('member'))))) $$,
  '42501', null, 'reading takes nothing off');

-- The window.
select pg_temp.i_am('01');
select throws_ok('select public.set_inactive_after(5)', '22023', null, 'only the three windows');
select public.set_inactive_after(12);
select is(pg_temp.names('inactive'), 'Never175', 'a year: 300 days ago counts as active');
select public.set_inactive_after(6);
select is(pg_temp.names('inactive'), 'Never175, Quiet175', 'and back to a semester');

-- Taking off.
create function pg_temp.off(who text, variadic b text[]) returns uuid language sql as $$
  select public.take_inactive_titles(jsonb_build_array(jsonb_build_object('person', pg_temp.id(who), 'titles', (select jsonb_agg(pg_temp.t(x)) from unnest(b) x))))
$$;
create function pg_temp.has(who text) returns text language sql stable as $$
  select string_agg(t.builtin, ', ' order by t.builtin) from public.title_holders h join public.titles t on t.id = h.title where h.person = pg_temp.id(who) and h.event is null
$$;
select throws_ok('select public.take_inactive_titles(''[]'')', '22023', null, 'nobody chosen');
select throws_ok($$ select pg_temp.off('07', 'head_of_media') $$, '42501', null, 'a board title doesn''t come off here');
select throws_ok($$ select pg_temp.off('09', 'media_team') $$, 'P0002', null, 'nor one they don''t hold');
select throws_ok($$ select pg_temp.off('01', 'member') $$, '42501', null, 'nor one''s own');
create temp table batch as select pg_temp.off('03', 'member', 'media_team') as id;
select is(pg_temp.has('03'), null, 'both came off');
select is(pg_temp.names('inactive'), 'Never175', 'and Quiet175 left the list');
select is(pg_temp.names('again'), null, 'without being active again: the check-in was before');
select public.undo_inactive_titles(id) from batch;
select is(pg_temp.has('03'), 'media_team, member', 'undo gives them back');
select is((select min(since)::date from public.title_holders where person = pg_temp.id('03')), (now() - interval '2 years')::date, 'since the day they had them');
select is(pg_temp.names('inactive'), 'Never175, Quiet175', 'so they are inactive as before');
select throws_ok('select public.undo_inactive_titles(id) from batch', 'P0002', null, 'once');
select isnt(pg_temp.off('03', 'media_team'), null, 'one of two');
select is(pg_temp.has('03'), 'member', 'leaves the other');

-- Active again.
reset role;
update public.workshop_attendance set at = now() + interval '1 second' where person = pg_temp.id('03');
set local role authenticated;
select is(pg_temp.one('again', 'Quiet175') ->> 'did', 'check_in', 'checked in since');
select is(pg_temp.one('again', 'Quiet175') ->> 'place', 'Embedded175', 'where');
select is(pg_temp.one('again', 'Quiet175') -> 'titles' -> 0 ->> 'builtin', 'media_team', 'what they had');
select throws_ok($$ select public.give_titles_back(pg_temp.id('03'), array[pg_temp.t('logistics')]) $$, 'P0002', null, 'only what was taken off');
select public.give_titles_back(pg_temp.id('03'), array[pg_temp.t('media_team')]);
select is(pg_temp.has('03'), 'media_team, member', 'given back');
select is(pg_temp.names('again'), null, 'and off the list');
reset role;
select is((select count(*)::int from public.inbox_notes where person = pg_temp.id('03') and kind = 'title_given'), 1, 'told once');
set local role authenticated;

-- The record.
select pg_temp.i_am('02');
select is(public.person_attendance(pg_temp.id('04')) - 'events',
  '{"accepted": 3, "came": 2, "justified": 0, "absent": 0, "late": 1}'::jsonb, 'three sessions over, two came to, one late (10:15 isn''t)');
select is((select string_agg(concat_ws(' ', e ->> 'n', e ->> 'status', e ->> 'at', e ->> 'late', e ->> 'may'), '; ')
  from jsonb_array_elements(public.person_attendance(pg_temp.id('04')) -> 'events') e), '3; 2 present 10:15; 1 present 10:21 true', 'newest first, the one to come left out');
select is(jsonb_array_length(public.person_attendance(pg_temp.id('09')) -> 'events'), 0, 'declined: nothing');
reset role;
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.id('02'), 'attendance', true, true);
set local role authenticated;
select public.mark_attendance(pg_temp.s(3), array[pg_temp.id('04')], 'justified', 'Sick');
select is(public.person_attendance(pg_temp.id('04')) -> 'events' -> 0 ->> 'reason', 'Sick', 'justified, with why');

select * from finish();
rollback;
