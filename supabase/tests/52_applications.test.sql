-- pgTAP tests for applying (P1.04, 21 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(17);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005201', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one52@example.com', '', now(), '{"full_name": "One"}'),
  ('00000000-0000-7000-8000-000000005202', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two52@example.com', '', now(), '{"full_name": "Two"}');
insert into public.workshops (id, name, slug, audience, published_at, seats, seats_public, closes, closes_at) values
  ('00000000-0000-7000-8000-0000000052a1', 'Form 52', 'form-52', '{"see": {"mode": "accounts"}}', now(), 24, true, 'date', now() + interval '30 days'),
  ('00000000-0000-7000-8000-0000000052a2', 'Closed 52', 'closed-52', '{"see": {"mode": "accounts"}}', now(), 24, false, 'date', now() - interval '1 hour'),
  ('00000000-0000-7000-8000-0000000052a3', 'One seat 52', 'one-seat-52', '{"see": {"mode": "accounts"}}', now(), 1, true, 'seats', null),
  ('00000000-0000-7000-8000-0000000052a4', 'Members 52', 'members-52', '{"see": {"mode": "accounts"}, "apply": {"mode": "members"}}', now(), null, false, 'by_hand', null);
insert into public.workshop_questions (id, workshop, position, kind, label, required, flag) values
  ('00000000-0000-7000-8000-0000000052b1', '00000000-0000-7000-8000-0000000052a1', 1, 'paragraph', '{"en": "Why?"}', true, null),
  ('00000000-0000-7000-8000-0000000052b2', '00000000-0000-7000-8000-0000000052a1', 2, 'yes_no', '{"en": "At IGEE?"}', false, '{"answer": "no"}'),
  ('00000000-0000-7000-8000-0000000052b3', '00000000-0000-7000-8000-0000000052a1', 3, 'file', '{"en": "CV"}', false, null);
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000052f1', 'drive52', 'cv.pdf', 'application/pdf', 10, 'application_file', '00000000-0000-7000-8000-000000005202');

set local role anon;
select throws_ok($$select public.application_form('00000000-0000-7000-8000-0000000052a1')$$, '42501', null,
  'a visitor signs in first');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005201", "role": "authenticated"}';
select is(jsonb_array_length(public.application_form('00000000-0000-7000-8000-0000000052a1') -> 'questions'), 3, 'the questions');
select ok(public.application_form('00000000-0000-7000-8000-0000000052a1')::text not like '%flag%', 'the auto-flag rule stays hidden');
select throws_ok($$select public.send_application('00000000-0000-7000-8000-0000000052a1', '{}')$$, '22023', null,
  'a required answer');
select throws_ok($$select public.send_application('00000000-0000-7000-8000-0000000052a1',
  '{"00000000-0000-7000-8000-0000000052b1": "To learn", "00000000-0000-7000-8000-0000000052b3": ["00000000-0000-7000-8000-0000000052f1"]}')$$,
  '22023', null, 'someone else''s file is refused');
select is(public.send_application('00000000-0000-7000-8000-0000000052a1',
  '{"00000000-0000-7000-8000-0000000052b1": "To learn", "00000000-0000-7000-8000-0000000052b2": "no", "x": "y"}') ->> 'status',
  'sent', 'sent');
select throws_ok($$select public.send_application('00000000-0000-7000-8000-0000000052a1',
  '{"00000000-0000-7000-8000-0000000052b1": "Again"}')$$, '23505', null, 'once per workshop');
select is(public.workshop_page('form-52') ->> 'applied', 'sent', 'the page says it');
select ok(public.send_application('00000000-0000-7000-8000-0000000052a2', '{}') ? 'closed', 'closed meanwhile, nothing sent');
select is(public.send_application('00000000-0000-7000-8000-0000000052a2', '{}', true) ->> 'status', 'waiting', 'the waiting list');
select is(public.send_application('00000000-0000-7000-8000-0000000052a3', '{}') ->> 'status', 'sent', 'the only seat');
select throws_ok($$select public.send_application('00000000-0000-7000-8000-0000000052a4', '{}')$$, '42501', null,
  'members only means it');
select throws_ok($$select * from public.workshop_applications$$, '42501', null, 'the table stays closed');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005202", "role": "authenticated"}';
select is(public.workshop_page('one-seat-52') ->> 'status', 'full', 'full once its seat is taken');
select is(public.send_application('00000000-0000-7000-8000-0000000052a3', '{}', true) ->> 'status', 'waiting',
  'then the waiting list');

reset role;
select is((select flagged from public.workshop_applications where workshop = '00000000-0000-7000-8000-0000000052a1'), true,
  'the rule flags it for reviewers');
select is((select answers ? 'x' from public.workshop_applications where workshop = '00000000-0000-7000-8000-0000000052a1'), false,
  'only the form''s questions are kept');

select * from finish();
rollback;
