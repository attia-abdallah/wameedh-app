-- pgTAP tests for the activity of a workshop (P2.17).
begin;
create extension if not exists pgtap with schema extensions;
select plan(24);

-- 1 created the workshop, 2 sees workshops, 3 only checks in there, 4 to 9 are its people.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000114' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '114@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 9) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000114' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000114a1'::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
create function pg_temp.logged() returns text language sql as $$
  select string_agg(coalesce(l.new ->> 'kind', l.action) || coalesce(' ' || (l.new - 'workshop' - 'kind')::text, ''), '; ' order by l.id)
    from app.audit_log l where l.subject in ('workshops', 'workshop_sessions') and l.new ->> 'workshop' = pg_temp.w()::text $$;
select pg_temp.me(1);
insert into public.workshops (id, name, slug, created_by) values (pg_temp.w(), 'Python 114', 'python-114', pg_temp.p(1));
insert into public.workshop_sessions (id, workshop, position, day) values ('00000000-0000-7000-8000-0000000114b1', pg_temp.w(), 1, '2030-01-05');
update public.workshops set seats = 20 where id = pg_temp.w();
select is(pg_temp.logged(), null, 'a draft''s changes aren''t kept');

update public.workshops set published_at = now() where id = pg_temp.w();
select is(pg_temp.logged(), 'published {}', 'publishing is');
update public.workshops set updated_at = now() + interval '1 second' where id = pg_temp.w();
select is(pg_temp.logged(), 'published {}', 'nothing changed, nothing written');
update public.workshops set seats = 24, audience = '{"see": {"mode": "accounts"}}' where id = pg_temp.w();
select is(pg_temp.logged(), 'published {}; changed {"parts": ["audience", "seats"]}', 'what changed, not its words');
update public.workshops set archived = true where id = pg_temp.w();
select ok(pg_temp.logged() like '%; archived {}', 'archived');
update public.workshops set archived = false where id = pg_temp.w();
select ok(pg_temp.logged() like '%; unarchived {}', 'and brought back');
update public.workshop_sessions set room = 'Lab B12' where workshop = pg_temp.w();
select ok(pg_temp.logged() like '%; update {"n": 1, "room": "Lab B12"}', 'a session moved to a room');
update public.workshop_sessions set starts = '14:00' where workshop = pg_temp.w();
select ok(pg_temp.logged() like '%; update {"n": 1, "day": "2030-01-05", "starts": "14:00"}', 'to a time, with its day');
select set_config('test.before', pg_temp.logged(), true);
update public.workshop_sessions set position = 2 where workshop = pg_temp.w();
select is(pg_temp.logged(), current_setting('test.before'), 'only its place in the list: nothing');
delete from public.workshop_sessions where workshop = pg_temp.w();
select ok(pg_temp.logged() like '%; delete {"n": 2}', 'a session removed');

-- The list, over a few days that are written by hand: a test is one moment.
insert into public.workshops (id, name, slug, published_at, created_by) values
  ('00000000-0000-7000-8000-0000000114a2', 'Rust 114', 'rust-114', now(), pg_temp.p(1));
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000114b2', '00000000-0000-7000-8000-0000000114a2', 3, '2026-01-05');
create function pg_temp.log(moment timestamptz, who int, act text, about text, rid text, whom int, n jsonb, o jsonb default null)
returns void language sql as $$
  insert into app.audit_log (at, actor, action, subject, row_id, person, old, new)
  values (moment, pg_temp.p(who), act, about, rid, pg_temp.p(whom),
          o || '{"workshop": "00000000-0000-7000-8000-0000000114a2"}', n || '{"workshop": "00000000-0000-7000-8000-0000000114a2"}') $$;
select pg_temp.log('2026-01-01 10:00+01', 1, 'update', 'workshops', null, null, '{"kind": "published"}');
select pg_temp.log('2026-01-01 11:00+01', 1, 'update', 'workshops', null, null, '{"kind": "changed", "parts": ["seats"]}');
select pg_temp.log('2026-01-01 12:00+01', 1, 'update', 'workshops', null, null, '{"kind": "changed", "parts": ["name", "seats"]}');
select pg_temp.log('2026-01-02 10:00+01', 2, 'update', 'workshop_applications', n::text, n, '{"status": "accepted"}') from generate_series(4, 9) n;
select pg_temp.log('2026-01-02 11:00+01', 2, 'update', 'workshop_applications', '4', 4, '{"status": "declined"}');
select pg_temp.log('2026-01-02 12:00+01', 2, 'update', 'workshop_applications', n::text, n, '{"status": "accepted", "told": true}') from generate_series(5, 9) n;
select pg_temp.log('2026-01-05 14:00+01'::timestamptz + n * interval '1 minute', 3, 'insert', 'workshop_attendance',
  '00000000-0000-7000-8000-0000000114b2', n, '{"status": "present", "how": "scan"}') from generate_series(5, 8) n;
select pg_temp.log('2026-01-05 15:00+01', 3, 'delete', 'workshop_attendance', '00000000-0000-7000-8000-0000000114b2', 5, null, '{"status": "present"}');
select pg_temp.log('2026-01-06 10:00+01', 1, 'insert', 'workshop_messages', 'm', null, '{"audience": "accepted", "reached": 5}');
select pg_temp.log('2026-01-06 11:00+01', 1, 'insert', 'workshop_team', null, 3, '{"lead": false}');
insert into app.audit_log (at, actor, action, subject, person, new) values
  ('2026-01-06 11:00+01', pg_temp.p(1), 'insert', 'person_powers', pg_temp.p(3), '{"event": "00000000-0000-7000-8000-0000000114a2", "power": "attendance"}'),
  ('2026-01-07 11:00+01', pg_temp.p(1), 'update', 'person_powers', pg_temp.p(3), '{"event": "00000000-0000-7000-8000-0000000114a2", "power": "attendance"}'),
  ('2026-01-07 11:00+01', pg_temp.p(1), 'insert', 'person_powers', pg_temp.p(3), '{"event": "00000000-0000-7000-8000-0000000114a2", "power": "messages"}'),
  ('2026-01-08 11:00+01', pg_temp.p(1), 'update', 'workshop_team', pg_temp.p(3), '{"workshop": "00000000-0000-7000-8000-0000000114a2", "lead": true}'),
  ('2026-01-08 12:00+01', null, 'insert', 'something_new', null, '{"workshop": "00000000-0000-7000-8000-0000000114a2"}');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(2), 'workshops', null, true, false),
  (pg_temp.p(3), 'attendance', '00000000-0000-7000-8000-0000000114a2', true, true);
create function pg_temp.entry(k text) returns jsonb language sql as $$
  select e - 'id' - 'kind' from jsonb_array_elements(public.workshop_activity('00000000-0000-7000-8000-0000000114a2', '2026-02-01') -> 'entries') e where e ->> 'kind' = k $$;

set local role anon;
select throws_ok($$select public.workshop_activity(pg_temp.w())$$, '42501', null, 'signed in only');
set local role authenticated;
select pg_temp.me(4);
select throws_ok($$select public.workshop_activity(pg_temp.w())$$, '42501', null, 'not for its people');
select pg_temp.me(3);
select throws_ok($$select public.workshop_activity('00000000-0000-7000-8000-0000000114a2')$$, '42501', null, 'nor for who only checks in');
select pg_temp.me(2);
select throws_ok($$select public.workshop_activity(gen_random_uuid())$$, 'P0002', null, 'no such workshop');
select is((select string_agg(e ->> 'kind', ' ' order by o) from jsonb_array_elements(
    public.workshop_activity('00000000-0000-7000-8000-0000000114a2', '2026-02-01') -> 'entries') with ordinality x (e, o)),
  'team_leads team_powers team_added message unmarked present results_sent declined accepted changed published', 'newest first, one line for what was done in one go');
select is(pg_temp.entry('accepted'), '{"at": "2026-01-02 10:00", "by": "Guest 2", "people": 6}'::jsonb, 'six people at once');
select is(pg_temp.entry('declined'), '{"at": "2026-01-02 11:00", "by": "Guest 2", "person": "Guest 4", "people": 1}'::jsonb, 'one person by name');
select is(pg_temp.entry('present'), '{"at": "2026-01-05 14:08", "by": "Guest 3", "people": 4, "n": 3}'::jsonb, 'checking in is one line a day');
select is(pg_temp.entry('changed'), '{"at": "2026-01-01 12:00", "by": "Guest 1", "parts": ["name", "seats"]}'::jsonb, 'so is editing the page');
select is(pg_temp.entry('message'), '{"at": "2026-01-06 10:00", "by": "Guest 1", "people": 5}'::jsonb, 'a message says how many it reached');
select is(pg_temp.entry('team_added'), '{"at": "2026-01-06 11:00", "by": "Guest 1", "person": "Guest 3", "people": 1}'::jsonb, 'added with powers: one line');
select ok(not (public.workshop_activity('00000000-0000-7000-8000-0000000114a2') ? 'next'), 'nothing older left');
select is(jsonb_array_length(public.workshop_activity('00000000-0000-7000-8000-0000000114a2', '2026-01-02 11:00+01') -> 'entries'), 3, 'the ones before a moment');
select ok((public.workshop_manage(pg_temp.w()) ->> 'activity')::boolean, 'Manage shows it');
select * from finish();
rollback;
