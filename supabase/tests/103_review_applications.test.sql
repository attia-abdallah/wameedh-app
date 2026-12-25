-- pgTAP tests for reviewing applications (P2.02 to P2.04).
begin;
create extension if not exists pgtap with schema extensions;

select plan(26);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001030' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '103@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 6) n;
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  ('00000000-0000-7000-8000-0000000103a1', 'Review 103', 'review-103', '{"see": {"mode": "accounts"}}', now(), 1),
  ('00000000-0000-7000-8000-0000000103a2', 'Draft 103', null, null, null, null);
insert into public.workshop_applications (id, workshop, person, status, flagged, sent_at) values
  ('00000000-0000-7000-8000-0000000103b1', '00000000-0000-7000-8000-0000000103a1', '00000000-0000-7000-8000-000000010301', 'sent', true, now() - interval '3 days'),
  ('00000000-0000-7000-8000-0000000103b2', '00000000-0000-7000-8000-0000000103a1', '00000000-0000-7000-8000-000000010302', 'sent', false, now() - interval '2 days'),
  ('00000000-0000-7000-8000-0000000103b3', '00000000-0000-7000-8000-0000000103a1', '00000000-0000-7000-8000-000000010303', 'withdrawn', false, now());
-- 4 decides for this workshop only, 5 only looks, 6 holds nothing.
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000010304', 'workshops', '00000000-0000-7000-8000-0000000103a1', true, true),
  ('00000000-0000-7000-8000-000000010305', 'workshops', null, true, false);

set local role anon;
select throws_ok($$select public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1')$$, '42501', null, 'signed in only');
set local role authenticated;
select throws_ok($$select * from public.application_notes$$, '42501', null, 'the notes are closed');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010306", "role": "authenticated"}';
select throws_ok($$select public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1')$$, '42501', null, 'the list needs the power');
select throws_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000103a1', '{00000000-0000-7000-8000-0000000103b1}', 'accepted')$$, '42501', null, 'deciding too');
select throws_ok($$select public.save_application_note('00000000-0000-7000-8000-0000000103b1', 'x')$$, '42501', null, 'and a note');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010305", "role": "authenticated"}';
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') ->> 'may_decide', 'false', 'view only looks');
select throws_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000103a1', '{00000000-0000-7000-8000-0000000103b1}', 'accepted')$$, '42501', null, 'view can''t decide');
select throws_ok($$select public.workshop_applications_list('00000000-0000-7000-8000-0000000103a2')$$, 'P0002', null, 'a draft has none');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010304", "role": "authenticated"}';
select is(jsonb_array_length(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') -> 'people'), 2, 'a withdrawn one is left out');
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') -> 'people' -> 0 ->> 'name', 'Person 2', 'the flagged one is last, though older');
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') ->> 'may_decide', 'true', 'edit for this workshop decides');
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') ->> 'seats', '1', 'the seats');

select is(public.decide_applications('00000000-0000-7000-8000-0000000103a1',
  '{00000000-0000-7000-8000-0000000103b1,00000000-0000-7000-8000-0000000103b2}', 'accepted') ->> 'changed', '2', 'two at once, past the one seat');
select is(public.decide_applications('00000000-0000-7000-8000-0000000103a1',
  '{00000000-0000-7000-8000-0000000103b1}', 'accepted') ->> 'changed', '0', 'the same answer changes nothing');
select throws_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000103a1',
  '{00000000-0000-7000-8000-0000000103b1,00000000-0000-7000-8000-0000000103b3}', 'declined')$$, 'P0002', null, 'one is withdrawn');
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') -> 'people' -> 1 ->> 'status', 'accepted', 'then nothing changed');
select throws_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000103a1',
  '{00000000-0000-7000-8000-0000000103b1}', 'accepted', null, 'Hello')$$, '22023', null, 'a message only with a decline');
select throws_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000103a1',
  '{00000000-0000-7000-8000-0000000103b1}', 'withdrawn')$$, '22023', null, 'not a decision');
select is(public.decide_applications('00000000-0000-7000-8000-0000000103a1',
  '{00000000-0000-7000-8000-0000000103b1}', 'declined', 'No room', 'Try again in March.') ->> 'changed', '1', 'declined with a note and a message');
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') -> 'people' -> 1 ->> 'message', 'Try again in March.', 'the message is kept');

select lives_ok($$select public.save_application_note('00000000-0000-7000-8000-0000000103b1', ' Came last year ')$$, 'a note');
select is(public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') -> 'people' -> 1 -> 'notes' -> 0 ->> 'body', 'Came last year', 'the others read it');
select lives_ok($$select public.save_application_note('00000000-0000-7000-8000-0000000103b1', ' ')$$, 'emptied');
select ok(not (public.workshop_applications_list('00000000-0000-7000-8000-0000000103a1') -> 'people' -> 1 ? 'notes'), 'it is gone');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010301", "role": "authenticated"}';
select is(public.my_application('00000000-0000-7000-8000-0000000103a1') ->> 'status', 'sent', 'the person hears nothing yet');

reset role;
select is((select l.new ->> 'reason' from app.audit_log l where l.subject = 'workshop_applications'
            and l.row_id = '00000000-0000-7000-8000-0000000103b1' and l.new ->> 'status' = 'declined'), 'No room', 'the note is in the log');

select * from finish();
rollback;
