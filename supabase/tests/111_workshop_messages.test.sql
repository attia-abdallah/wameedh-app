-- pgTAP tests for messages to the people of a workshop (P2.09).
begin;
create extension if not exists pgtap with schema extensions;
select plan(24);

-- 1 has nothing, 2 writes for one workshop, 3 only looks; 4 to 7 applied, 8 closed, 9 accepted and not told.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000111' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '111@example.com', '', now(), jsonb_build_object('full_name', 'Reader ' || n)
  from generate_series(1, 9) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000111' || lpad(n::text, 2, '0'))::uuid $$;
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  ('00000000-0000-7000-8000-0000000111a1', 'Python 111', 'python-111', '{"see": {"mode": "accounts"}}', now(), 12),
  ('00000000-0000-7000-8000-0000000111a2', 'Other 111', 'other-111', '{"see": {"mode": "accounts"}}', now(), 12);
insert into public.workshop_sessions (id, workshop, position, day, starts, ends) values
  ('00000000-0000-7000-8000-0000000111b1', '00000000-0000-7000-8000-0000000111a1', 1, (now() at time zone 'Africa/Algiers')::date - 7, '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000111b2', '00000000-0000-7000-8000-0000000111a1', 2, (now() at time zone 'Africa/Algiers')::date + 1, '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000111b3', '00000000-0000-7000-8000-0000000111a1', 3, (now() at time zone 'Africa/Algiers')::date + 8, '14:00', '16:00'),
  ('00000000-0000-7000-8000-0000000111b4', '00000000-0000-7000-8000-0000000111a2', 1, (now() at time zone 'Africa/Algiers')::date - 3, '14:00', '16:00');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(2), 'messages', '00000000-0000-7000-8000-0000000111a1', true, true),
  (pg_temp.p(3), 'messages', '00000000-0000-7000-8000-0000000111a1', true, false);
insert into public.workshop_applications (workshop, person, status, sent_at, answered_at)
select '00000000-0000-7000-8000-0000000111a1', pg_temp.p(n), case n when 7 then 'waiting' else 'accepted' end, now(), case when n <> 9 then now() end
  from unnest(array[4, 5, 6, 7, 8, 9]) n;
update public.profiles set closed_at = now() where id = pg_temp.p(8);
insert into public.workshop_attendance (session, person, status, reason) values
  ('00000000-0000-7000-8000-0000000111b2', pg_temp.p(4), 'present', null),
  ('00000000-0000-7000-8000-0000000111b2', pg_temp.p(5), 'justified', 'Exam');

select is(app.session_now('00000000-0000-7000-8000-0000000111a1'), '00000000-0000-7000-8000-0000000111b2'::uuid, 'the next session');
select is(app.session_now('00000000-0000-7000-8000-0000000111a2'), '00000000-0000-7000-8000-0000000111b4'::uuid, 'all over: the last one');
select ok((select bool_and(m.can_edit) from public.title_powers w join public.title_powers m on m.title = w.title and m.power = 'messages'
            where w.power = 'workshops' and w.can_edit), 'who runs workshops writes to their people');

set local role anon;
select throws_ok($$select public.workshop_messages('00000000-0000-7000-8000-0000000111a1')$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011101", "role": "authenticated"}';
select throws_ok($$select public.workshop_messages('00000000-0000-7000-8000-0000000111a1')$$, '42501', null, 'needs the power');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'accepted', 'Hi')$$, '42501', null, 'sending too');
select throws_ok($$select 1 from public.workshop_messages$$, '42501', null, 'the table is closed');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011103", "role": "authenticated"}';
select is(public.workshop_messages('00000000-0000-7000-8000-0000000111a1') ->> 'may_send', 'false', 'looking');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'accepted', 'Hi')$$, '42501', null, 'isn''t sending');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011102", "role": "authenticated"}';
select throws_ok($$select public.workshop_messages('00000000-0000-7000-8000-0000000111a2')$$, '42501', null, 'only their workshop');
select is(public.workshop_messages('00000000-0000-7000-8000-0000000111a1') -> 'counts', '{"accepted": 3, "untold": 1, "present": 1, "not_yet": 1}'::jsonb,
  'neither a closed account nor someone who doesn''t know yet; a justified absence isn''t awaited');
select is(public.workshop_messages('00000000-0000-7000-8000-0000000111a1') #>> '{session,n}', '2', 'of the next session');
select is(jsonb_array_length(public.workshop_messages('00000000-0000-7000-8000-0000000111a1') -> 'people'), 5, 'one person: anyone who applied');
select is(public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'not_yet', '  We start in 10 minutes.  '), '{"sent": 1}'::jsonb, 'to who isn''t in');
select is(public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'person', 'You are next.', null, pg_temp.p(7)), '{"sent": 1}'::jsonb, 'to one on the waiting list');
select is(public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'accepted', 'Bring a laptop.'), '{"sent": 3}'::jsonb, 'to all accepted');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'present', 'Hi', '00000000-0000-7000-8000-0000000111b3')$$, 'P0002', null, 'nobody is in');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'present', 'Hi', '00000000-0000-7000-8000-0000000111b4')$$, 'P0002', null, 'another workshop''s session');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'person', 'Hi', null, pg_temp.p(1))$$, 'P0002', null, 'someone who isn''t in the workshop');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'accepted', '   ')$$, '22023', null, 'no words');
select throws_ok($$select public.send_workshop_message('00000000-0000-7000-8000-0000000111a1', 'person', 'Hi')$$, '22023', null, 'one person, which one');
select is(jsonb_array_length(public.workshop_messages('00000000-0000-7000-8000-0000000111a1') -> 'sent'), 3, 'what was sent stays');

reset role;
select is((select data -> 'body' -> 0 ->> 't' from public.inbox_notes where person = pg_temp.p(6) and kind = 'workshop_message' order by data ->> 'message' limit 1) is not null, true, 'in their Inbox');
select is((select count(*)::int from app.audit_log where subject = 'workshop_messages'), 3, 'written down');
select * from finish();
rollback;
