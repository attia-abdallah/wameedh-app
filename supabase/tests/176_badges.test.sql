-- pgTAP tests: Badges and stars (P8.01).
begin;
create extension if not exists pgtap with schema extensions;

select plan(73);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000994' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Giver176'), ('02', 'Reader176'), ('03', 'Amina176'), ('04', 'Karim176'), ('05', 'Lina176'), ('06', 'Plain176')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000994' || n)::uuid $$;
create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.id(who), 'role', 'authenticated')::text, true)
$$;
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.id('01'), 'badges', true, true), (pg_temp.id('01'), 'points', true, false), (pg_temp.id('02'), 'badges', true, false);
insert into public.workshops (id, name, published_at, created_by) values
  ('00000000-0000-7000-8000-000000099480', 'Embedded176', now(), pg_temp.id('06')),
  ('00000000-0000-7000-8000-000000099490', 'Arduino176', now(), pg_temp.id('06'));
-- Twelve sessions, over in the last days; the clock of the tests may be in any month.
insert into public.workshop_sessions (id, workshop, position, day, starts)
select ('00000000-0000-7000-8000-0000000995' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-7000-8000-000000099480', n,
       (now() at time zone 'Africa/Algiers')::date - 1, '08:00'::time + n * interval '10 minutes' from generate_series(1, 21) n;
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  ('00000000-0000-7000-8000-000000099491', '00000000-0000-7000-8000-000000099490', 1, (now() at time zone 'Africa/Algiers')::date + 5, '10:00');
create function pg_temp.came(who text, first int, last int, how text) returns void language sql security definer as $$
  insert into public.workshop_attendance (session, person, status, at, how)
  select s.id, pg_temp.id(who), 'present', (s.day + s.starts) at time zone 'Africa/Algiers', how
    from public.workshop_sessions s where s.workshop = '00000000-0000-7000-8000-000000099480' and s.position between first and last
$$;
create function pg_temp.b(k text) returns uuid language sql stable security definer as $$ select id from public.badges where builtin = k or name = k $$;
create function pg_temp.state(who text, k text) returns text language sql stable security definer as $$
  select state from public.badge_holders where person = pg_temp.id(who) and badge = pg_temp.b(k) $$;
create function pg_temp.notes(who text, k text) returns bigint language sql stable security definer as $$
  select count(*) from public.inbox_notes where person = pg_temp.id(who) and kind = k $$;
create function pg_temp.waiting() returns text language sql as $$
  select string_agg((x ->> 'who') || ' ' || (x ->> 'builtin'), ', ' order by x ->> 'who', x ->> 'builtin')
    from jsonb_array_elements(public.badges_admin() -> 'waiting') x where x ->> 'who' like '%176' $$;
create function pg_temp.due(who text) returns jsonb language sql as $$
  select x from jsonb_array_elements(public.badges_admin() -> 'due') x where x ->> 'person' = pg_temp.id(who)::text $$;
create function pg_temp.picks(who text, k text) returns jsonb language sql as $$
  select jsonb_build_array(jsonb_build_object('badge', pg_temp.b(k), 'person', pg_temp.id(who))) $$;
create function pg_temp.stars(who text) returns bigint language sql stable security definer as $$
  select coalesce(sum(count), 0) from public.stars where person = pg_temp.id(who) and taken_back_at is null $$;
grant execute on all functions in schema pg_temp to authenticated;

-- By themselves, as things happen.
select pg_temp.came('03', 1, 1, 'scan');
select is(pg_temp.state('03', 'came'), 'given', 'scanning the QR code gives its badge at once');
select is(pg_temp.notes('03', 'badge'), 1::bigint, 'with a note');
select pg_temp.came('04', 1, 1, 'hand');
select is(pg_temp.state('04', 'came'), null, 'checked in by hand is not a scan');
select pg_temp.came('03', 2, 9, 'scan');
select is(pg_temp.state('03', 'regular'), null, 'nine check-ins are not ten');
select pg_temp.came('03', 10, 10, 'hand');
select is(pg_temp.state('03', 'regular'), 'waiting', 'the tenth waits to be confirmed');
select is(pg_temp.notes('03', 'badge'), 1::bigint, 'and says nothing yet');
select is((select why from public.badge_holders where person = pg_temp.id('03') and badge = pg_temp.b('regular')),
  '{"kind": "check_in", "n": 10, "year": true, "place": "Embedded176"}'::jsonb, 'with what met it');
update public.workshop_attendance set status = 'absent' where person = pg_temp.id('03') and session = '00000000-0000-7000-8000-000000099510';
select is(pg_temp.state('03', 'regular'), null, 'an attendance that is corrected takes the suggestion away');
update public.workshop_attendance set status = 'present' where person = pg_temp.id('03') and session = '00000000-0000-7000-8000-000000099510';
select is(pg_temp.state('03', 'regular'), 'waiting', 'and back');

insert into public.certificates (code, person, side, role, name, about, month) values
  ('W-2026-9176', pg_temp.id('04'), 'attendee', 'attendee', 'Karim176', 'Embedded176', '2026-12-01');
select is(pg_temp.state('04', 'certified'), null, 'a certificate not confirmed counts for nothing');
update public.certificates set state = 'confirmed', decided_at = now() where code = 'W-2026-9176';
select is(pg_temp.state('04', 'certified'), 'waiting', 'confirmed, it does');
insert into public.workshop_team (workshop, person, role) values
  ('00000000-0000-7000-8000-000000099480', pg_temp.id('05'), 'volunteer'), ('00000000-0000-7000-8000-000000099490', pg_temp.id('04'), 'organiser');
select app.earn_all();
select is(pg_temp.state('05', 'helping'), 'waiting', 'helping counts once the workshop is over');
select is(pg_temp.state('04', 'helping'), null, 'not before');

set local role authenticated;
select pg_temp.i_am('06');
select throws_ok('select public.badges_admin()', '42501', null, 'someone without the power sees nothing of it');
select throws_ok($$ select public.badge_people(pg_temp.b('came')) $$, '42501', null, 'nor who has a badge');
select throws_ok($$ select app.earn(pg_temp.id('06')) $$, '42501', null, 'nobody runs the rules by hand');
select throws_ok('select * from public.badge_holders', '42501', null, 'nor reads the table');
select pg_temp.i_am('02');
select is(pg_temp.waiting(), 'Amina176 regular, Karim176 certified, Lina176 helping', 'whoever sees badges sees what waits');
select is(public.badges_admin() ->> 'may', 'false', 'and only that');
select throws_ok($$ select public.badges_decide(pg_temp.picks('03', 'regular'), true) $$, '42501', null, 'they confirm nothing');
select throws_ok($$ select public.badge_save('{"name": "Mine", "by_hand": true}') $$, '42501', null, 'nor add a badge');

-- Confirming.
select pg_temp.i_am('01');
select set_config('t.batch', public.badges_decide(pg_temp.picks('03', 'regular') || pg_temp.picks('04', 'certified'), true)::text, true);
select is(pg_temp.waiting(), 'Lina176 helping', 'confirmed ones no longer wait');
select is(pg_temp.notes('03', 'badge') || ' ' || pg_temp.notes('04', 'badge'), '2 1', 'they are told');
select throws_ok($$ select public.badges_decide(pg_temp.picks('03', 'regular'), true) $$, 'P0002', null, 'a second one is too late');
select public.badges_undo(current_setting('t.batch')::uuid);
select is(pg_temp.waiting(), 'Amina176 regular, Karim176 certified, Lina176 helping', 'Undo puts them back');
select is(pg_temp.notes('03', 'badge') || ' ' || pg_temp.notes('04', 'badge'), '1 0', 'and takes the notes back');
select public.badges_decide(pg_temp.picks('03', 'regular'), true);
select public.badges_decide(pg_temp.picks('05', 'helping'), false);
select is(pg_temp.state('05', 'helping'), 'passed', 'not now');
reset role;
select app.earn_all();
select is(pg_temp.state('05', 'helping'), 'passed', 'stays so this year');
update public.badge_holders set decided_at = now() - interval '1 year' where person = pg_temp.id('05');
select app.earn_all();
select is(pg_temp.state('05', 'helping'), 'waiting', 'and comes back the next');

-- The badges themselves.
set local role authenticated;
select pg_temp.i_am('01');
select throws_ok($$ select public.badge_save('{"name": " ", "by_hand": true}') $$, '22023', null, 'a badge has a name');
select throws_ok($$ select public.badge_save('{"name": "X", "rules": []}') $$, '22023', null, 'and a rule, or is given by hand');
select throws_ok($$ select public.badge_save('{"name": "X", "rules": [{"when": "sings", "at": "any", "times": 1, "year": false}]}') $$, '22023', null, 'a rule the app knows');
select lives_ok($$ select public.badge_save('{"name": "Three176", "icon": "clock", "early": true, "silent": false,
  "rules": [{"when": "check_in", "at": "00000000-0000-7000-8000-000000099480", "times": 3, "year": false}, {"when": "scan", "at": "workshop", "times": 1, "year": false}]}') $$, 'two conditions');
select is(pg_temp.state('03', 'Three176'), 'waiting', 'what they did before counts');
select is(pg_temp.state('04', 'Three176'), null, 'every condition must be met');
select lives_ok($$ select public.badge_save(jsonb_build_object('id', pg_temp.b('Three176'), 'name', 'Three176', 'by_hand', true)) $$, 'by hand from now on');
select is(pg_temp.state('03', 'Three176'), null, 'what the rule suggested goes');
select throws_ok($$ select public.badge_give(pg_temp.b('Three176'), array[pg_temp.id('01')]) $$, '42501', null, 'nobody gives themselves a badge');
select set_config('t.batch', public.badge_give(pg_temp.b('Three176'), array[pg_temp.id('05'), pg_temp.id('06')])::text, true);
select is(jsonb_array_length(public.badge_people(pg_temp.b('Three176'))), 2, 'given to two');
select throws_ok($$ select public.badge_delete(pg_temp.b('Three176')) $$, '55000', null, 'a badge someone has isn''t deleted');
select public.badges_undo(current_setting('t.batch')::uuid);
select is(pg_temp.state('05', 'Three176'), null, 'Undo takes it back');
select public.badge_give(pg_temp.b('Three176'), array[pg_temp.id('06')]);
select public.badge_take(pg_temp.b('Three176'), pg_temp.id('06'));
select is(pg_temp.state('06', 'Three176'), 'passed', 'taken back');
select lives_ok($$ select public.badge_delete(pg_temp.b('Three176')) $$, 'one nobody has is deleted');
select public.badge_active(pg_temp.b('regular'), false);
select is((select x ->> 'active' from jsonb_array_elements(public.badges_admin() -> 'badges') x where x ->> 'builtin' = 'regular'), 'false', 'turned off');
reset role;
select pg_temp.came('04', 2, 11, 'hand');
select is(pg_temp.state('04', 'regular'), null, 'nobody gets it then');
set local role authenticated;
select pg_temp.i_am('01');
select public.badge_active(pg_temp.b('regular'), true);
select is(pg_temp.state('04', 'regular'), 'waiting', 'back on, whoever met it meanwhile');
select throws_ok($$ select public.badge_save(jsonb_build_object('id', pg_temp.b('regular'), 'name', 'Regular', 'by_hand', true, 'picture', pg_temp.id('03'))) $$, '42501', null, 'only a picture sent for a badge');
select public.badge_save(jsonb_build_object('id', pg_temp.b('helping'), 'name', 'Helper176', 'by_hand', true));
select is((select count(*) from jsonb_array_elements(public.badges_admin() -> 'badges') x where x ->> 'name' = 'Helper176' and not x ? 'builtin'), 1::bigint, 'renamed, it is the club''s own');

-- Points and stars.
select is(public.person_stars(pg_temp.id('03')) -> 'points', '{"checkins": 10, "checkin_points": 50, "tickets": 0, "ticket_points": 0, "volunteering": 0, "volunteering_points": 0}'::jsonb, 'ten check-ins of five points');
select is(pg_temp.due('03'), null, 'fifty points give no star');
select throws_ok($$ select public.star_rules_save('{"every": 0}') $$, '22023', null, 'not a star every 0 points');
select public.star_rules_save('{"every": 20, "most": 2}');
select is(pg_temp.due('03') ->> 'step', 'points:20', 'the first line crossed');
select is(pg_temp.due('03') ->> 'points', '50', 'with the points they have');
select public.star_decide(pg_temp.id('03'), 'points:20', true);
select is(pg_temp.stars('03'), 1::bigint, 'the star is given');
select is(pg_temp.due('03') ->> 'step', 'points:40', 'then the next line');
select public.star_undo(pg_temp.id('03'), 'points:20');
select is(pg_temp.stars('03') || ' ' || (pg_temp.due('03') ->> 'step') || ' ' || pg_temp.notes('03', 'star_given'), '0 points:20 0', 'Undo');
select public.star_decide(pg_temp.id('03'), 'points:20', false);
select is(pg_temp.stars('03') || ' ' || (pg_temp.due('03') ->> 'step'), '0 points:40', 'not now waits for the next line');
select throws_ok($$ select public.star_decide(pg_temp.id('03'), 'points:20', true) $$, 'P0002', null, 'decided once');
select throws_ok($$ select public.star_decide(pg_temp.id('01'), 'points:20', true) $$, '42501', null, 'nobody gives themselves a star');
select public.star_rules_save('{"mode": "give", "every": 10}');
select is(pg_temp.stars('04'), 2::bigint, 'on their own, two a year at most');
select is(jsonb_array_length(public.badges_admin() -> 'due'), 0, 'and nothing is suggested');
select public.star_rules_save('{"mode": "suggest", "every": 10000, "most": 5, "more": [{"id": "a", "rules": [{"when": "helped", "at": "any", "times": 1, "year": false}]}]}');
select is(pg_temp.due('05') ->> 'step', 'rule:a', 'an added rule suggests a star too');

-- What everyone sees.
select pg_temp.i_am('03');
select is((select string_agg(x ->> 'builtin', ', ') from jsonb_array_elements(public.my_badges() -> 'badges') x), 'came, regular', 'my badges');
select is((select string_agg(x ->> 'builtin', ', ') from jsonb_array_elements(public.my_badges() -> 'get') x where x ? 'builtin'), 'certified', 'and those still to get');
select pg_temp.i_am('06');
select is((select string_agg(x ->> 'builtin', ', ') from jsonb_array_elements(public.public_profile(pg_temp.id('03')) -> 'badges') x), 'came, regular', 'anyone signed in sees them on the profile');
select ok(not public.public_profile(pg_temp.id('05')) ? 'badges', 'without any, nothing shows');
select throws_ok($$ select public.badge_mark_add(pg_temp.id('01'), '{}') $$, '42501', null, 'only the server records a mark');
reset role;
select is(public.badge_mark_add(pg_temp.id('02'), '{"drive_id": "d176", "name": "a.png", "mime": "image/png", "size": 5}'), null, 'for whoever may edit badges');
select ok(public.badge_mark_add(pg_temp.id('01'), '{"drive_id": "d176", "name": "a.png", "mime": "image/png", "size": 5}') is not null, 'a mark is recorded');
select is(public.badge_mark_file(pg_temp.id('06'), (select id from public.files where drive_id = 'd176')), null, 'nobody else sees it before a badge has it');

-- The log says who gave, took back and changed what.
select ok((select array_agg(distinct e ->> 'kind') @> array['badge_given', 'badge_taken', 'badge_created', 'star_rules_changed']
             from jsonb_array_elements(app.audit_json(null)) e), 'the log has readable kinds for them');
select is((select count(*) from jsonb_array_elements(app.audit_json(null)) e where e ->> 'kind' like 'badge%' and e ->> 'title' is null), 0::bigint, 'each names its badge');
select ok((select bool_and(e ->> 'person' is not null) from jsonb_array_elements(app.audit_json(null)) e where e ->> 'kind' in ('badge_given', 'badge_taken')), 'and whose it is');

select * from finish();
rollback;
