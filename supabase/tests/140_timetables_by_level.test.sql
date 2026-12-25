-- pgTAP tests: a level's groups, who may change some timetables, and one's own subjects
-- (P7.09, P7.10).
begin;
create extension if not exists pgtap with schema extensions;

select plan(79);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000140' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'first140'), ('02', 'reader140'), ('03', 'editor140'), ('04', 'second140'), ('05', 'whole140'), ('06', 'one140'), ('07', 'third140')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000014002', 'schedules', true, false),
  ('00000000-0000-7000-8000-000000014003', 'schedules', true, true);
update public.profile_questions set options = '[{"value": "1", "for": "L1", "en": "1"}, {"value": "2", "for": "L1", "en": "2"}, {"value": "1", "for": "L2", "en": "1"}]', locks = true where key = 'group';
insert into public.profile_answers (person, question, value)
select ('00000000-0000-7000-8000-0000000140' || a.who)::uuid, q.id, to_jsonb(a.v)
  from (values ('01', 'level', 'L1'), ('01', 'group', '1'), ('04', 'level', 'L1'), ('04', 'group', '2'), ('07', 'level', 'L2'), ('07', 'group', '1')) as a (who, k, v)
  join public.profile_questions q on q.key = a.k;
update public.week_count set odd_from = '2026-12-05' where true;
insert into public.timetables (id, level, grp) values
  ('00000000-0000-7000-8000-000000014010', 'L1', '1'), ('00000000-0000-7000-8000-000000014011', 'L1', '2'),
  ('00000000-0000-7000-8000-000000014012', 'L2', '1'), ('00000000-0000-7000-8000-000000014013', 'L3', null);
insert into public.timetable_sessions (id, timetable, day, starts, ends, subject, kind, weeks) values
  ('00000000-0000-7000-8000-000000014020', '00000000-0000-7000-8000-000000014010', 1, '08:00', '09:30', 'Signals', 'lecture', 'every'),
  ('00000000-0000-7000-8000-000000014021', '00000000-0000-7000-8000-000000014010', 2, '08:00', '09:30', 'Signals', 'lab', 'every'),
  ('00000000-0000-7000-8000-000000014022', '00000000-0000-7000-8000-000000014010', 2, '10:00', '11:30', 'Circuits', 'lecture', 'every'),
  ('00000000-0000-7000-8000-000000014023', '00000000-0000-7000-8000-000000014011', 3, '08:00', '09:30', 'Signals', 'lecture', 'every'),
  ('00000000-0000-7000-8000-000000014024', '00000000-0000-7000-8000-000000014012', 4, '08:00', '09:30', 'Fields', 'lecture', 'every'),
  ('00000000-0000-7000-8000-000000014025', '00000000-0000-7000-8000-000000014012', 4, '10:00', '11:30', 'Fields', 'tutorial', 'every'),
  ('00000000-0000-7000-8000-000000014026', '00000000-0000-7000-8000-000000014013', 1, '08:00', '09:30', 'Networks', 'lecture', 'odd');
insert into public.year_periods (name, from_day, to_day, kind, level, grp) values
  ('Winter holidays', '2026-12-27', '2026-12-31', 'none', null, null),
  ('Tests of 2', '2027-01-09', '2027-01-21', 'exams', 'L1', '2'),
  ('Tests of L2', '2027-01-09', '2027-01-21', 'exams', 'L2', null);

create function pg_temp.sees(who text) returns void language sql as
$$ select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000140%s", "role": "authenticated"}', who), true) $$;
create function pg_temp.id(who text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000140' || who)::uuid $$;
create function pg_temp.week(day date) returns text[] language sql as
$$ select coalesce(array_agg(concat_ws(' ', x ->> 'day', x ->> 'from', x ->> 'subject', x ->> 'kind', x ->> 'level')), '{}')
     from jsonb_array_elements(public.schedule_week(day) -> 'pieces') x $$;
-- "L1 1 3 edit people 1", one per group of the book.
create function pg_temp.book() returns text[] language sql as
$$ select array_agg(concat_ws(' ', g ->> 'level', g ->> 'group', jsonb_array_length(g -> 'sessions'), case when (g ->> 'edit')::boolean then 'edit' end, 'p' || (g ->> 'people')))
     from jsonb_array_elements(public.timetables_book() -> 'groups') g $$;
create function pg_temp.puts(level text, grp text, subject text, id uuid default null) returns uuid language sql volatile as
$$ select public.save_timetable_session(level, grp, jsonb_build_object('id', id, 'day', 1, 'from', '13:00', 'to', '14:00', 'subject', subject, 'weeks', 'every')) $$;
create function pg_temp.groups(level text) returns text[] language sql as
$$ select array_agg(g ->> 'group') from jsonb_array_elements(public.timetables_book() -> 'groups') g where g ->> 'level' = level and g ? 'group' $$;

set local role authenticated;
select throws_ok('select * from public.timetable_editors', '42501', null, 'nobody reads who may change directly');
select throws_ok('select * from public.own_subjects', '42501', null, 'nor people''s own subjects');
select throws_ok($$ select app.edits_timetable('L1', '1') $$, '42501', null, 'nor the inside functions');
select throws_ok($$ select app.subject_renamed('L1', '1', 'a', null, 'b', null) $$, '42501', null, 'any of them');
select ok(not has_function_privilege('anon', 'public.' || f, 'execute'), 'a visitor doesn''t call ' || f)
  from unnest(array['save_level_groups(text, jsonb, text[])', 'set_timetable_editors(text, text, uuid[])', 'timetable_editors_of(text, text)',
                    'group_subjects()', 'take_out_subject(text)', 'add_subjects(text, text, jsonb)', 'undo_own_subject(uuid)']) f;

-- Who may change some timetables: given by who changes all of them, and by nobody else.
select pg_temp.sees('06');
select throws_ok($$ select public.timetables_book() $$, '42501', null, 'given none, nothing shows');
select is((public.my_powers() ->> 'timetables')::boolean, false, 'nor in Manage');
select pg_temp.sees('02');
select throws_ok($$ select public.set_timetable_editors('L1', '1', array[pg_temp.id('06')]) $$, '42501', null, 'who only sees them gives nothing');
select throws_ok($$ select public.timetable_editors_of('L1', '1') $$, '42501', null, 'nor sees who was given');
select is((select count(*)::int from unnest(pg_temp.book()) b where b like '%edit%' or b like '%p_'), 0, 'their book has nothing to change and counts nobody');
select pg_temp.sees('03');
select lives_ok($$ select public.set_timetable_editors('L1', '1', array[pg_temp.id('06')]) $$, 'one group');
select lives_ok($$ select public.set_timetable_editors('L1', null, array[pg_temp.id('05')]) $$, 'a whole level');
select throws_ok($$ select public.set_timetable_editors('L9', null, array[pg_temp.id('05')]) $$, 'P0002', null, 'no such level');
select throws_ok($$ select public.set_timetable_editors('L1', '9', array[pg_temp.id('05')]) $$, 'P0002', null, 'no such group');
select throws_ok($$ select public.set_timetable_editors('L1', '1', array[gen_random_uuid()]) $$, 'P0002', null, 'no such person');
select is((select array_agg((e ->> 'name') || coalesce(' ' || (e ->> 'level'), '')) from jsonb_array_elements(public.timetable_editors_of('L1', '1')) e),
  '{"whole140 true","one140"}', 'the group''s people, those of the level first');
select is(jsonb_array_length(public.timetable_editors_of('L1', null)), 1, 'the level''s own alone');
select is(pg_temp.book(), '{"L1 1 3 edit p1","L1 2 1 edit p1","L2 1 2 edit p1","L3 1 edit","M1 edit","M2 edit"}', 'all timetables, and how many are in each group');

select pg_temp.sees('06');
select is(pg_temp.book(), '{"L1 1 3 edit"}', 'one group: they see it alone');
select is(public.timetables_book() -> 'limited', 'true'::jsonb, 'and are told so');
select is((select array_agg(p ->> 'name') from jsonb_array_elements(public.timetables_book() -> 'periods') p), '{"Winter holidays"}', 'with its dates alone');
select is((public.my_powers() ->> 'timetables')::boolean, true, 'Timetables shows in Manage');
select ok(pg_temp.puts('L1', '1', 'Maths') is not null, 'they add to it');
select throws_ok($$ select pg_temp.puts('L1', '2', 'Maths') $$, '42501', null, 'not to the group beside it');
select throws_ok($$ select pg_temp.puts('L2', '1', 'Maths') $$, '42501', null, 'nor to another level');
select throws_ok($$ select public.delete_timetable_session('00000000-0000-7000-8000-000000014024') $$, '42501', null, 'nor delete there');
select throws_ok($$ select public.delete_timetable_session(gen_random_uuid()) $$, '42501', null, 'nor learn which sessions exist');
select throws_ok($$ select public.copy_timetable('L2', '1', 'L1', '1') $$, '42501', null, 'nor copy from one they can''t see');
select throws_ok($$ select public.copy_timetable('L1', '1', 'L1', '2') $$, '42501', null, 'nor over another');
select throws_ok($$ select public.set_timetable_editors('L1', '1', array[pg_temp.id('04')]) $$, '42501', null, 'nor give it to others');
select throws_ok($$ select public.save_level_groups('L1', '[]') $$, '42501', null, 'nor touch the groups');
select throws_ok($$ select public.save_year_period('{"name": "x", "from": "2027-01-01", "to": "2027-01-02", "kind": "none"}') $$, '42501', null, 'nor the year');
select pg_temp.sees('05');
select ok(pg_temp.puts('L1', '2', 'Maths') is not null, 'a whole level: any of its groups');
select throws_ok($$ select pg_temp.puts('L2', '1', 'Maths') $$, '42501', null, 'and no other level');
select lives_ok($$ select public.copy_timetable('L1', '1', 'L1', '2') $$, 'copying inside it');
select pg_temp.sees('03');
select lives_ok($$ select public.set_timetable_editors('L1', '1', '{}') $$, 'taken back');
select pg_temp.sees('06');
select throws_ok($$ select public.timetables_book() $$, '42501', null, 'it stops at once');
select throws_ok($$ select pg_temp.puts('L1', '1', 'More') $$, '42501', null, 'for changing too');

-- One's own subjects.
select pg_temp.sees('01');
select ok(public.take_out_subject('Signals') is not null, 'a subject leaves their week');
select is(pg_temp.week('2026-12-12'), '{"1 13:00 Maths","2 10:00 Circuits lecture"}', 'its lecture and its lab, every week');
select throws_ok($$ select public.take_out_subject('Fields') $$, 'P0002', null, 'only one of their own group');
select lives_ok($$ select public.add_subjects('L2', '1', '[{"subject": "Fields", "kind": "tutorial"}]') $$, 'one comes from another level');
select is(pg_temp.week('2026-12-12'), '{"1 13:00 Maths","2 10:00 Circuits lecture","4 10:00 Fields tutorial L2"}', 'what was picked, saying from where');
select throws_ok($$ select public.add_subjects('L1', '1', '[{"subject": "Circuits", "kind": "lecture"}]') $$, '22023', null, 'not from their own group');
select throws_ok($$ select public.add_subjects('L2', '1', '[{"subject": "Fields", "kind": "lab"}]') $$, 'P0002', null, 'nor what isn''t taught');
select is(jsonb_array_length(public.group_subjects()), 6, 'every group to choose from');
select pg_temp.sees('02');
select is(public.who_is_busy(array[pg_temp.id('01')], '2026-12-13', '08:00', '09:00') #>> '{0,state}', 'free', 'who''s free follows what they took out');
select is(public.who_is_busy(array[pg_temp.id('01')], '2026-12-16', '10:00', '11:00') #>> '{0,subject}', 'Fields', 'and what they added');
select pg_temp.sees('01');
select set_config('t.own', public.take_out_subject('Signals')::text, true) is not null as same_id;
select pg_temp.sees('04');
select throws_ok($$ select public.undo_own_subject(current_setting('t.own')::uuid) $$, 'P0002', null, 'nobody undoes another''s');

-- The groups of a level.
select pg_temp.sees('03');
select throws_ok($$ select public.save_level_groups('L1', '[{"was": "1", "name": "A"}]') $$, '22023', null, 'a group with people goes only when asked for');
select throws_ok($$ select public.save_level_groups('L1', '[{"was": "1", "name": "A"}, {"was": "2", "name": "a"}]') $$, '23505', null, 'no name twice');
select throws_ok($$ select public.save_level_groups('L1', '[{"was": "9", "name": "A"}]') $$, 'P0002', null, 'a group gone meanwhile');
select lives_ok($$ select public.save_level_groups('L1', '[{"was": "2", "name": "1"}, {"was": "1", "name": "2"}, {"name": "3"}]') $$, 'two swap their names and one is new');
select is(pg_temp.book(), '{"L1 1 4 edit p1","L1 2 4 edit p1","L1 3 edit","L2 1 2 edit p1","L3 1 edit","M1 edit","M2 edit"}', 'in that order');
reset role;
select is((select array_agg(p.full_name || ' ' || (a.value #>> '{}') order by p.full_name) from public.profile_answers a join public.profile_questions q on q.id = a.question
             join public.profiles p on p.id = a.person where q.key = 'group' and p.full_name like '%140'),
  '{"first140 2","second140 1","third140 1"}', 'the people follow, a locked answer too, another level''s stay');
select is((select grp from public.year_periods where name = 'Tests of 2'), '1', 'and the dates');
set local role authenticated;
select pg_temp.sees('01');
select is(pg_temp.week('2026-12-12'), '{"1 13:00 Maths","2 10:00 Circuits lecture","4 10:00 Fields tutorial L2"}', 'their own subjects as well');
select is((select array_agg(o ->> 'subject') from jsonb_array_elements(public.schedule_week('2026-12-12') -> 'out') o), '{"Signals"}', 'what they took out is listed, once');
select lives_ok($$ select public.undo_own_subject(current_setting('t.own')::uuid) $$, 'and put back');
select is(cardinality(pg_temp.week('2026-12-12')), 5, 'the week is whole again');
select lives_ok($$ select public.undo_own_subject((public.schedule_week('2026-12-12') #>> '{added,0,id}')::uuid) $$, 'an added one goes');
select is(cardinality(pg_temp.week('2026-12-12')), 4, 'from the week too');
select lives_ok($$ select public.take_out_subject('Circuits') $$, 'taken out');
select pg_temp.sees('03');
select lives_ok($$ select public.save_timetable_session('L1', '2', jsonb_build_object('id', s ->> 'id', 'day', 2, 'from', '10:00', 'to', '11:30', 'subject', 'Circuits 1', 'kind', 'lecture', 'weeks', 'every'))
  from jsonb_array_elements(public.timetables_book() -> 'groups') g, jsonb_array_elements(g -> 'sessions') s
  where g ->> 'level' = 'L1' and g ->> 'group' = '2' and s ->> 'subject' = 'Circuits' $$, 'a subject written another way');
select pg_temp.sees('01');
select is(public.schedule_week('2026-12-12') #>> '{out,0,subject}', 'Circuits 1', 'stays taken out');
select is(cardinality(pg_temp.week('2026-12-12')), 3, 'and out of the week');
select pg_temp.sees('03');
select throws_ok($$ select public.save_level_groups('L1', '[{"was": "1", "name": "1"}]', '{3}') $$, '22023', null, 'sure of another group isn''t sure of this one');
select lives_ok($$ select public.save_level_groups('L1', '[{"was": "1", "name": "1"}]', '{2}') $$, 'sure: it goes, an empty one needs no asking');
select is(pg_temp.groups('L1'), '{1}', 'one is left');
select lives_ok($$ select public.save_level_groups('L3', '[{"name": "A"}, {"name": "B"}]') $$, 'a level gets its first groups');
select is((select array_agg(b) from unnest(pg_temp.book()) b where b like 'L3%'), '{"L3 A 1 edit","L3 B 1 edit"}', 'each starts with the level''s timetable');
reset role;
select is((select count(*)::int from public.profile_answers a join public.profile_questions q on q.id = a.question where q.key = 'group' and a.person = pg_temp.id('01')), 0, 'its people are asked for their group again');
select is((select count(*)::int from public.own_subjects), 0, 'and what they had changed of it is gone');
select finish();
rollback;
