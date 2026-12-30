-- pgTAP tests for the feedback before a certificate (P4.11, P4.12, P4.05).
begin;
create extension if not exists pgtap with schema extensions;
select plan(48);

-- 1 runs workshops, 2 sets feedback up and reads it, 3 only reads one workshop's, 4 to 6 get certificates, 7 has nothing.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000172' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '172@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 7) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000172' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
create function pg_temp.w(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000172a' || n)::uuid $$;
insert into public.workshops (id, name, slug, published_at) values
  (pg_temp.w(1), 'Arduino 172', 'arduino-172', now()), (pg_temp.w(2), 'Robots 172', 'robots-172', now());
insert into public.workshop_sessions (workshop, position, day, starts, ends) values
  (pg_temp.w(1), 1, '2026-02-01', '14:00', '16:00'), (pg_temp.w(2), 1, '2026-03-01', '14:00', '16:00');
insert into public.workshop_applications (workshop, person, status) values
  (pg_temp.w(1), pg_temp.p(4), 'accepted'), (pg_temp.w(1), pg_temp.p(5), 'accepted'), (pg_temp.w(1), pg_temp.p(6), 'accepted');
insert into public.workshop_attendance (session, person, status)
select s.id, pg_temp.p(4), 'present' from public.workshop_sessions s where s.workshop = pg_temp.w(1);
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'workshops', null, true, true), (pg_temp.p(2), 'feedback', null, true, true), (pg_temp.p(3), 'feedback', pg_temp.w(2), true, false);
insert into public.certificates (code, workshop, person, side, role, name, about, month, state, decided_at, given)
select 'W-2026-172' || n, pg_temp.w(1), pg_temp.p(n), 'attendee', 'attendee', 'Guest ' || n, 'Arduino 172', '2026-02-01', 'confirmed', now(), '{"name": "x"}'
  from generate_series(4, 6) n;
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000172f1', 'd1721', 'mine.pdf', 'application/pdf', 10, 'application_file', pg_temp.p(4)),
  ('00000000-0000-7000-8000-0000000172f2', 'd1722', 'theirs.pdf', 'application/pdf', 10, 'application_file', pg_temp.p(5)),
  ('00000000-0000-7000-8000-0000000172f3', 'd1723', 'board.png', 'image/png', 10, 'question_picture', pg_temp.p(1));
insert into public.question_pictures (file, workshop) values ('00000000-0000-7000-8000-0000000172f3', pg_temp.w(1));

set local role authenticated;
select pg_temp.me(7);
select throws_ok($$select public.save_feedback(pg_temp.w(1), true)$$, '42501', null, 'turning it on needs a power');
select throws_ok($$select public.save_feedback_questions(pg_temp.w(1), '[]')$$, '42501', null, 'so do the questions');
select throws_ok($$select public.feedback_candidates(pg_temp.w(1))$$, '42501', null, 'and the people');
select throws_ok($$select public.all_feedback()$$, '42501', null, 'and the answers');
select pg_temp.me(3);
select throws_ok($$select public.save_feedback(pg_temp.w(2), true)$$, '42501', null, 'reading doesn''t set up');

select pg_temp.me(1);
select throws_ok($$select public.save_feedback(gen_random_uuid(), true)$$, 'P0002', null, 'no such workshop');
select is(public.workshop_editor(pg_temp.w(1)) #> '{feedback,on}', 'false'::jsonb, 'off by default');
select is(public.workshop_editor(pg_temp.w(1)) #> '{filled,feedback}', 'true'::jsonb, 'which leaves nothing missing');
select throws_ok($$select public.save_feedback_questions(pg_temp.w(1), '[{"kind": "scale", "label": {"fr": "Alors ?"}}]')$$, '22023', null, 'a question needs English');
select throws_ok($$select public.save_feedback_questions(pg_temp.w(1), '[{"kind": "choice", "label": {"en": "Which"}}]')$$, '22023', null, 'and its choices');
select is(jsonb_array_length(public.save_feedback_questions(pg_temp.w(1),
  '[{"kind": "scale", "required": true, "label": {"en": "How was it?"}, "settings": {"from": 1, "to": 5}},
    {"kind": "picture", "settings": {"picture": "00000000-0000-7000-8000-0000000172f3"}},
    {"kind": "paragraph", "label": {"en": "What should we change?"}},
    {"kind": "file", "label": {"en": "A photo"}, "settings": {"formats": ["image"]}}]')), 4, 'the questions are saved');
create function pg_temp.q(n int) returns text language sql as $$
  select public.workshop_editor(pg_temp.w(1)) #>> array['feedback', 'questions', (n - 1)::text, 'id'] $$;
create temporary table ids on commit drop as select pg_temp.q(1) as scale, pg_temp.q(3) as change, pg_temp.q(4) as photo;
select is(jsonb_array_length(public.save_feedback_questions(pg_temp.w(1), public.workshop_editor(pg_temp.w(1)) #> '{feedback,questions}')), 4, 'and saved again');
select is(pg_temp.q(1), (select scale from ids), 'keep their ids');
select is(jsonb_array_length(public.application_form(pg_temp.w(1)) -> 'questions'), 0, 'they aren''t the application''s');

-- Off, nobody is asked.
select pg_temp.me(4);
select ok(not public.my_certificates() -> 0 ? 'questions', 'off asks nothing');
select throws_ok($$select public.send_feedback(pg_temp.w(1), '{}')$$, 'P0002', null, 'nor takes anything');

-- On, for everyone but 6.
select pg_temp.me(2);
select is(jsonb_array_length(public.feedback_candidates(pg_temp.w(1)) -> 'people'), 3, 'who there is to choose from');
select is(public.feedback_candidates(pg_temp.w(1)) #> '{people,0,came}', '1'::jsonb, 'with the sessions they came to');
select lives_ok($$select public.save_feedback(pg_temp.w(1), true, array[pg_temp.p(4), pg_temp.p(5)])$$, 'the feedback power sets it up');
select pg_temp.me(6);
select ok(not public.my_certificates() -> 0 ? 'questions', 'who wasn''t chosen isn''t asked');
select throws_ok($$select public.send_feedback(pg_temp.w(1), '{}')$$, 'P0002', null, 'and can''t answer');
select pg_temp.me(7);
select throws_ok($$select public.send_feedback(pg_temp.w(1), '{}')$$, 'P0002', null, 'nor who has no certificate');
select pg_temp.me(4);
select is(jsonb_array_length(public.my_certificates() #> '{0,questions}'), 4, 'who was is asked, picture included');
select throws_ok($$select public.send_feedback(pg_temp.w(1), '{}')$$, '22023', null, 'a required one is needed to send');
select throws_ok($$select public.send_feedback(pg_temp.w(1), (select jsonb_build_object(scale, '4', photo, '["00000000-0000-7000-8000-0000000172f2"]'::jsonb) from ids))$$,
  '22023', null, 'someone else''s file isn''t an answer');
select lives_ok($$select public.send_feedback(pg_temp.w(1), (select jsonb_build_object(scale, '4', change, 'More boards', photo, '["00000000-0000-7000-8000-0000000172f1"]'::jsonb) from ids))$$, 'sent');
select throws_ok($$select public.send_feedback(pg_temp.w(1))$$, '23505', null, 'once');
select ok(not public.my_certificates() -> 0 ? 'questions', 'and never asked again');
select pg_temp.me(5);
select lives_ok($$select public.send_feedback(pg_temp.w(1))$$, 'skipped');
select ok(not public.my_certificates() -> 0 ? 'questions', 'which isn''t asked again either');

-- The answers.
select pg_temp.me(2);
create function pg_temp.first(k text) returns jsonb language sql as $$ select public.all_feedback() #> array['workshops', '0', k] $$;
select is(pg_temp.first('name') #>> '{}', 'Arduino 172', 'the workshop is there');
select is(jsonb_array_length(pg_temp.first('asked')), 2, 'two were asked');
select is(jsonb_array_length(pg_temp.first('answers')), 1, 'one answered');
select is(jsonb_array_length(pg_temp.first('questions')), 3, 'pictures are left out');
select is(pg_temp.first('month') #>> '{}', '2026-02', 'when it was');
select is(public.all_feedback() #>> array['files', '00000000-0000-7000-8000-0000000172f1'], 'mine.pdf', 'a file by its name');
select pg_temp.me(3);
select is(public.all_feedback() -> 'workshops', '[]'::jsonb, 'one workshop''s power reads only its own');
select pg_temp.me(1);
select throws_ok($$select public.all_feedback()$$, '42501', null, 'running workshops doesn''t read them');
select is(public.workshop_editor(pg_temp.w(1)) #> '{feedback,questions,0,answered}', '1'::jsonb, 'how many answered is said before deleting');

-- Someone who opened theirs before is not counted.
select public.save_feedback(pg_temp.w(1), true);
select pg_temp.me(2);
select is(jsonb_array_length(pg_temp.first('asked')), 3, 'everyone: the third too');
select pg_temp.me(6);
select public.open_certificate((public.my_certificates() #>> '{0,id}')::uuid);
select pg_temp.me(2);
select is(jsonb_array_length(pg_temp.first('asked')), 2, 'unless they had opened it');

-- The server's side.
reset role;
select ok(public.application_file_opens(pg_temp.p(2), '00000000-0000-7000-8000-0000000172f1'), 'who reads them opens the file');
select ok(not public.application_file_opens(pg_temp.p(3), '00000000-0000-7000-8000-0000000172f1'), 'not who reads another workshop''s');
select ok(public.application_upload(pg_temp.p(4), (select photo::uuid from ids)) ->> 'question' = 'A photo', 'a file can be sent for a question');
select ok(public.application_upload(pg_temp.p(7), (select photo::uuid from ids)) is null, 'by who is asked only');
select ok(public.question_picture_file(pg_temp.p(4), '00000000-0000-7000-8000-0000000172f3') is not null, 'the picture shows');
select ok(public.question_picture_place(pg_temp.p(2), pg_temp.w(1)) is not null, 'and who sets it up sends one');
select ok(public.workshop_delete(pg_temp.p(1), pg_temp.w(1), false)::text like '%d1721%', 'its files go with the workshop');
select * from finish();
rollback;
