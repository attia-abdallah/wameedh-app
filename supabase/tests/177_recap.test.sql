-- pgTAP tests: The year recap (P8.05, P8.06, P8.09, P8.11).
begin;
create extension if not exists pgtap with schema extensions;

select plan(65);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000977' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', n || '177@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Maker177 One'), ('02', 'Reader177 Two'), ('03', 'Amina177 Belkacem'), ('04', 'Karim177 Ziani'),
             ('05', 'Hana177 Nothing'), ('06', 'Quiet177 Six'), ('07', 'Plain177 Seven')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000977' || n)::uuid $$;
create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.id(who), 'role', 'authenticated')::text, true)
$$;
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.id('01'), 'points', true, true), (pg_temp.id('02'), 'points', true, false);
insert into public.workshops (id, name, published_at, created_by, audience) values
  ('00000000-0000-7000-8000-000000097780', 'Embedded177', now(), pg_temp.id('07'), null),
  ('00000000-0000-7000-8000-000000097790', 'Arduino177', now(), pg_temp.id('07'), null);
-- A year that is over, so that no day of these tests falls outside it.
insert into public.workshop_sessions (id, workshop, position, day, starts, ends, room) values
  ('00000000-0000-7000-8000-000000097781', '00000000-0000-7000-8000-000000097780', 1, '2024-10-05', '18:00', '20:00', 'A103'),
  ('00000000-0000-7000-8000-000000097782', '00000000-0000-7000-8000-000000097780', 2, '2024-10-12', '18:00', '20:00', 'A103'),
  ('00000000-0000-7000-8000-000000097783', '00000000-0000-7000-8000-000000097780', 3, '2024-11-09', '18:00', '19:30', 'A103'),
  ('00000000-0000-7000-8000-000000097791', '00000000-0000-7000-8000-000000097790', 1, '2025-02-01', '14:00', '17:00', null),
  ('00000000-0000-7000-8000-000000097792', '00000000-0000-7000-8000-000000097790', 2, '2023-10-07', '14:00', '17:00', null);
insert into public.workshop_attendance (session, person, status, at, how)
select s.id, pg_temp.id('03'), 'present', (s.day + s.starts) at time zone 'Africa/Algiers', 'scan'
  from public.workshop_sessions s where s.id::text like '%00977_1' or s.id::text like '%0097782' or s.id::text like '%0097783';
insert into public.workshop_attendance (session, person, status, at, how) values
  ('00000000-0000-7000-8000-000000097781', pg_temp.id('06'), 'present', '2024-10-05 18:00+01', 'hand'),
  ('00000000-0000-7000-8000-000000097792', pg_temp.id('04'), 'present', '2023-10-07 14:00+01', 'hand');
insert into public.workshop_team (workshop, person) values ('00000000-0000-7000-8000-000000097790', pg_temp.id('04'));
insert into public.stars (person, reason, count, given_at) values (pg_temp.id('03'), 'Helped', 2, '2025-03-01'), (pg_temp.id('03'), 'Before', 1, '2024-03-01');
insert into public.profile_answers (person, question, value)
select pg_temp.id(p), q.id, to_jsonb(v) from public.profile_questions q, (values ('03', '202431211504'), ('04', '202331211504')) x (p, v) where q.key = 'student_id';
insert into public.admin_answers (person, field, value) select pg_temp.id('06'), f.id, 'true' from public.admin_fields f where f.key = 'no_posts';

insert into public.files (id, drive_id, name, mime, size, purpose, owner)
select ('00000000-0000-7000-8000-0000000978' || lpad(n::text, 2, '0'))::uuid, 'r177-' || n, n || '.jpg', 'image/jpeg', 10, 'media', pg_temp.id('04') from generate_series(1, 5) n;
insert into public.media_albums (id, kind, name, day) values
  ('00000000-0000-7000-8000-000000097701', 'event', 'Open day177', '2024-12-12'), ('00000000-0000-7000-8000-000000097702', 'trip', 'Trip177', '2023-05-01');
insert into public.media_items (id, album, file, kind, seconds, photographer, rating, hidden, shared_with)
select ('00000000-0000-7000-8000-0000000979' || lpad(n::text, 2, '0'))::uuid,
       case when n = 5 then '00000000-0000-7000-8000-000000097702' else '00000000-0000-7000-8000-000000097701' end::uuid,
       ('00000000-0000-7000-8000-0000000978' || lpad(n::text, 2, '0'))::uuid, case when n = 2 then 'video' else 'picture' end,
       case when n = 2 then 42 end, pg_temp.id('04'), case n when 1 then 'B' else 'A' end, n = 3, case when n = 4 then 'media' else 'album' end
  from generate_series(1, 5) n;
insert into public.media_tags (item, person)
select ('00000000-0000-7000-8000-0000000979' || lpad(n::text, 2, '0'))::uuid, pg_temp.id(p) from generate_series(1, 5) n, (values ('03'), ('06')) x (p);
create function pg_temp.pic(n int) returns text language sql immutable as $$ select '00000000-0000-7000-8000-0000000979' || lpad(n::text, 2, '0') $$;
create function pg_temp.templates() returns text language sql as $$
  select string_agg(coalesce(t ->> 'name', 'rest') || ' ' || (t ->> 'people'), ', ' order by n)
    from jsonb_array_elements(public.recap_admin(2024) -> 'templates') with ordinality x (t, n) $$;
create function pg_temp.notes(who text) returns bigint language sql stable security definer as $$
  select count(*) from public.inbox_notes where person = pg_temp.id(who) and kind = 'recap' $$;
create function pg_temp.t(n text) returns uuid language sql stable security definer as $$ select id from public.recap_templates where name = n and year = 2024 $$;
create function pg_temp.due() returns void language sql security definer as $$ update public.recap_years set send_on = now() - interval '1 minute' where year = 2024 $$;
create function pg_temp.clock() returns void language sql security definer as $$ select app.run_recaps() $$;
create function pg_temp.days(a date, b date) returns void language sql security definer as $$ update public.recap_years set visible_from = a, visible_until = b where year = 2024 $$;
create function pg_temp.hide(n int, h boolean) returns void language sql security definer as $$ update public.media_items set hidden = h where id::text = pg_temp.pic(n) $$;
grant execute on all functions in schema pg_temp to authenticated;

-- What a year was.
select is(app.recap_facts(pg_temp.id('03'), 2024) -> 'numbers',
  '{"evenings": 4, "workshops": 2, "hours": 9, "streak": 2, "points": 20, "stars": 2}'::jsonb, 'the numbers of that year only; none that is zero');
select is(app.recap_facts(pg_temp.id('03'), 2024) -> 'moments',
  '[{"kind": "first", "day": "2024-10-05", "place": "Embedded177", "room": "A103", "ever": true}, {"kind": "last", "day": "2025-02-01", "n": 4}]'::jsonb,
  'the first workshop and the last check-in');
select is(app.recap_facts(pg_temp.id('03'), 2024) ->> 'most', 'Embedded177', 'the workshop they came to most');
select is(app.recap_facts(pg_temp.id('04'), 2024) -> 'moments',
  '[{"kind": "took", "day": "2024-12-12", "place": "Open day177", "n": 2}, {"kind": "helped", "day": "2025-02-01", "place": "Arduino177", "n": 2}]'::jsonb,
  'what they filmed and helped with, by day');
select is(app.recap_facts(pg_temp.id('05'), 2024), null, 'nothing at all is no recap');
select is(app.recap_facts(pg_temp.id('04'), 2023) #> '{moments,0,ever}', 'true', 'the first check-in ever says so');

-- Templates.
set local role authenticated;
select pg_temp.i_am('07');
select throws_ok($$ select public.recap_admin(2024) $$, '42501', null, 'the recap needs the points power');
select throws_ok($$ select public.recap_prepare(2024) $$, '42501', null, 'and so does making them');
select pg_temp.i_am('02');
select is((public.recap_admin(2024) ->> 'may')::boolean, false, 'viewing is not editing');
select throws_ok($$ select public.recap_year_save('{"year": 2024}') $$, '42501', null, 'whoever only sees cannot change it');
select throws_ok($$ select public.recap_admin(2009) $$, '22023', null, 'not a year of the club');
select pg_temp.i_am('01');
select is(public.recap_admin(2024) #>> '{templates,0,who}', 'rest', 'a year starts with everyone else');
select is(jsonb_array_length(public.recap_admin(2024) #> '{templates,0,screens}'), 8, 'and its eight screens');
select is((public.recap_admin(2024) ->> 'people')::int, 3, 'three people did something');
select isnt(public.recap_template_save('{"year": 2024, "name": "First years177", "who": "batch", "batch": 2024}'), null, 'one for a batch');
select isnt(public.recap_template_save(jsonb_build_object('year', 2024, 'name', 'Chosen177', 'who', 'people', 'people', jsonb_build_array(pg_temp.id('03'), pg_temp.id('04')))), null, 'one for chosen people');
select is(pg_temp.templates(), 'First years177 1, Chosen177 1, rest 1', 'someone who fits two gets the one higher in the list');
select lives_ok($$ select public.recap_templates_order(2024, array[pg_temp.t('Chosen177'), pg_temp.t('First years177')]) $$, 'the order changes');
select is(pg_temp.templates(), 'Chosen177 2, First years177 0, rest 1', 'and who gets which with it');
select throws_ok($$ select public.recap_template_save('{"year": 2024, "name": " ", "who": "batch", "batch": 2024}') $$, '22023', null, 'a template has a name');
select throws_ok($$ select public.recap_template_save('{"year": 2024, "name": "x", "who": "batch"}') $$, '22023', null, 'and says who gets it');
select throws_ok($$ select public.recap_template_save('{"year": 2024, "name": "x", "who": "rest"}') $$, '22023', null, 'everyone else is there once');
select throws_ok(format($$ select public.recap_template_save('{"id": "%s", "screens": []}') $$, pg_temp.t('Chosen177')), '22023', null, 'a recap has a screen');
select throws_ok(format($$ select public.recap_template_save('{"id": "%s", "screens": [{"id": "a", "kind": "own", "back": "plain", "layers": [{"id": "b", "kind": "text", "text": "x", "colour": "red"}]}]}') $$, pg_temp.t('Chosen177')),
  '22023', null, 'only the colours of the identity');
select throws_ok(format($$ select public.recap_template_save('{"id": "%s", "screens": [{"id": "a", "kind": "own", "back": "file", "file": "00000000-0000-7000-8000-000000097801", "layers": []}]}') $$, pg_temp.t('Chosen177')),
  '22023', null, 'a background is one sent for a recap');
select lives_ok(format($$ select public.recap_template_save('{"id": "%s", "screens": [{"id": "a", "kind": "own", "name": "Welcome", "back": "plain", "layers": [{"id": "b", "kind": "text", "text": "{name}, welcome", "style": "title", "colour": "ink", "anim": "rise", "starts": "after", "delay": 2, "at": [10, 60, 80]}]}]}') $$, pg_temp.t('First years177')),
  'a screen of one''s own');
select throws_ok($$ select public.recap_template_delete((select (t ->> 'id')::uuid from jsonb_array_elements(public.recap_admin(2024) -> 'templates') t where t ->> 'who' = 'rest')) $$,
  '55000', null, 'everyone else is never deleted');

-- One person's, before anything is made.
select is((public.recap_of(pg_temp.id('05'), 2024) ->> 'nothing')::boolean, true, 'Hana did nothing this year');
select is(public.recap_of(pg_temp.id('03'), 2024) ->> 'pictures', '1', 'only the pictures she may see: not hidden, not the media team''s, of that year');
select is(public.recap_of(pg_temp.id('03'), 2024) ->> 'videos', '1', 'and a video');
select is(public.recap_of(pg_temp.id('03'), 2024) #> '{in,0}',
  jsonb_build_object('id', pg_temp.pic(2), 'kind', 'video', 'seconds', 42, 'album', 'Open day177', 'day', '2024-12-12', 'with', jsonb_build_array('Quiet177')),
  'the best first, with who else is on it');
select is(public.recap_of(pg_temp.id('06'), 2024) -> 'in', '[]'::jsonb, 'someone who doesn''t want to appear in posts gets no pictures');
select is((public.recap_of(pg_temp.id('06'), 2024) ->> 'no_posts')::boolean, true, 'and the app knows why');
select is(jsonb_array_length(public.recap_of(pg_temp.id('04'), 2024) -> 'took'), 2, 'the ones Karim took');
select is(jsonb_array_length(public.recap_of(pg_temp.id('03'), 2024, pg_temp.t('First years177')) -> 'screens'), 1, 'previewed with another template');

-- Changed for one person.
select lives_ok(format($$ select public.recap_edit('%s', 2024, '[{"id": "a", "kind": "picture", "back": "trace", "layers": [{"id": "b", "kind": "pictures", "what": "chosen", "items": ["%s"]}]}]') $$, pg_temp.id('03'), pg_temp.pic(1)),
  'one person''s screens');
select is(public.recap_of(pg_temp.id('03'), 2024) #>> '{chosen,0,id}', pg_temp.pic(1), 'with the picture chosen for them');
select throws_ok(format($$ select public.recap_edit('%s', 2024, '[{"id": "a", "kind": "picture", "back": "trace", "layers": [{"id": "b", "kind": "pictures", "what": "chosen", "items": ["%s"]}]}]') $$, pg_temp.id('03'), pg_temp.pic(4)),
  '22023', null, 'never one they may not see');

-- Made, then sent.
select is(public.recap_prepare(2024) ->> 'state', 'preparing', 'making them starts');
select is(public.recap_prepare(2024), '{"state": "ready", "done": 3, "total": 3}'::jsonb, 'and ends, everyone who did something');
select pg_temp.i_am('03');
select is(public.my_recaps(), '[]'::jsonb, 'nothing shows before it is sent');
select is((public.my_recap(2024) ->> 'waits')::boolean, true, 'it comes at the end of the year');
select pg_temp.i_am('01');
select lives_ok($$ select public.recap_again(2024) $$, 'started again');
select is(public.recap_admin(2024) ->> 'state', 'draft', 'back to the templates');
select is((public.recap_of(pg_temp.id('03'), 2024) ->> 'edited')::boolean, true, 'what was changed for one person stays');
select throws_ok($$ select public.recap_send(2024) $$, '55000', null, 'nothing to send yet');
select lives_ok($$ select public.recap_prepare(2024) $$, 'made again');
select lives_ok($$ select pg_temp.clock() $$, 'the clock goes on alone');
select is(public.recap_admin(2024) ->> 'state', 'ready', 'and finishes them');
select pg_temp.due();
select pg_temp.clock();
select is(public.recap_admin(2024) ->> 'state', 'sent', 'they go out on their day');
select is(public.recap_admin(2024) ->> 'sent_to', '3', 'to three people');
select is(pg_temp.notes('03') || ' ' || pg_temp.notes('05'), '1 0', 'a note each, none for Hana');
select pg_temp.clock();
select is(pg_temp.notes('03'), 1::bigint, 'once');
select throws_ok($$ select public.recap_again(2024) $$, '55000', null, 'what was sent is not taken back');

select pg_temp.i_am('03');
select is(public.my_recaps() #>> '{0,year}', '2024', 'it is in Me');
select is(public.my_recap(2024) #>> '{chosen,0,id}', pg_temp.pic(1), 'and opens as it was changed');
select pg_temp.hide(1, true);
select is(public.my_recap(2024) -> 'chosen', '[]'::jsonb, 'a picture hidden since is gone from it');
select pg_temp.i_am('05');
select throws_ok($$ select public.my_recap(2024) $$, 'P0002', null, 'Hana has none');
select throws_ok(format($$ select public.recap_of('%s', 2024) $$, pg_temp.id('03')), '42501', null, 'nobody opens another one''s');
select pg_temp.i_am('03');
select pg_temp.days(current_date + 5, current_date + 9);
select is(public.my_recaps(), '[]'::jsonb, 'outside its days it does not show');
select pg_temp.days(current_date - 5, current_date + 9);
select is(jsonb_array_length(public.my_recaps()), 1, 'within them it does');
select throws_ok($$ select public.recap_back_file(pg_temp.id('03'), pg_temp.id('03')) $$, '42501', null, 'only the server finds files');
reset role;
select is((select count(*)::int from app.audit_log where subject = 'recap_edits' and person = pg_temp.id('03')), 1, 'a change for one person is in the log');
select is((select count(*)::int from app.audit_log where subject = 'recap_templates' and actor = pg_temp.id('01') and action = 'insert'), 2, 'and so are the templates');
select ok((select array_agg(distinct e ->> 'kind') @> array['recap_template_created', 'recap_edited'] from jsonb_array_elements(app.audit_json(null)) e), 'said in words there');

select * from finish();
rollback;
