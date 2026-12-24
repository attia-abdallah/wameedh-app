-- pgTAP tests for a published workshop's page in Workshop management (P2.01).
begin;
create extension if not exists pgtap with schema extensions;

select plan(13);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001060' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '106@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 6) n;
insert into public.workshops (id, name, slug, audience, published_at, seats, created_by) values
  ('00000000-0000-7000-8000-0000000106a1', 'Manage 106', 'manage-106', '{"see": {"mode": "accounts"}}', now(), 24, '00000000-0000-7000-8000-000000010606'),
  ('00000000-0000-7000-8000-0000000106a2', 'Draft 106', null, null, null, null, '00000000-0000-7000-8000-000000010606');
insert into public.workshop_sessions (workshop, position, day, starts, room)
select '00000000-0000-7000-8000-0000000106a1', n, (now() at time zone 'Africa/Algiers')::date + d, '14:00', 'A103'
  from (values (1, -7), (2, 1), (3, 8)) v (n, d);
insert into public.workshop_applications (workshop, person, status)
select '00000000-0000-7000-8000-0000000106a1', ('00000000-0000-7000-8000-00000001060' || n)::uuid, s
  from (values (1, 'sent'), (2, 'accepted'), (3, 'waiting'), (4, 'withdrawn')) v (n, s);
-- 4 only looks after the pictures, 5 looks at the workshops.
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000010604', 'pictures', '00000000-0000-7000-8000-0000000106a1', true, true),
  ('00000000-0000-7000-8000-000000010605', 'workshops', '00000000-0000-7000-8000-0000000106a1', true, false);

set local role anon;
select throws_ok($$select public.workshop_manage('00000000-0000-7000-8000-0000000106a1')$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010601", "role": "authenticated"}';
select throws_ok($$select public.workshop_manage('00000000-0000-7000-8000-0000000106a1')$$, '42501', null, 'an applicant manages nothing');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010604", "role": "authenticated"}';
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') ->> 'name', 'Manage 106', 'the pictures power opens it');
select ok(not public.workshop_manage('00000000-0000-7000-8000-0000000106a1') ? 'applications', 'without the applications');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010605", "role": "authenticated"}';
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') -> 'applications', '{"all": 3, "waiting": 1, "accepted": 1, "to_send": 0}'::jsonb, 'withdrawn ones aren''t counted');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010606", "role": "authenticated"}';
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') -> 'applications' ->> 'all', '3', 'its creator too');
select public.decide_applications('00000000-0000-7000-8000-0000000106a1', array(select (p ->> 'id')::uuid
  from jsonb_array_elements(public.workshop_applications_list('00000000-0000-7000-8000-0000000106a1') -> 'people') p where p ->> 'status' = 'sent'), 'declined');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') #>> '{applications,to_send}', '1', 'decided, and not told yet');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') -> 'next' ->> 'n', '2', 'the next session is the second');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') -> 'next' ->> 'starts', '14:00', 'its time');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') -> 'next' ->> 'room', 'A103', 'and its room');
select throws_ok($$select public.workshop_manage('00000000-0000-7000-8000-0000000106a2')$$, 'P0002', null, 'a draft has the editor');
reset role;
delete from public.workshop_sessions where position > 1 and workshop = '00000000-0000-7000-8000-0000000106a1';
set local role authenticated;
select ok(not public.workshop_manage('00000000-0000-7000-8000-0000000106a1') ? 'next', 'over: no next session');
select is(public.workshop_manage('00000000-0000-7000-8000-0000000106a1') ->> 'last', ((now() at time zone 'Africa/Algiers')::date - 7)::text, 'its last day');

select * from finish();
rollback;
