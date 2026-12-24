-- pgTAP tests for the status of an application that was reviewed and not answered yet (P1.05, 24 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(13);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000010401', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one104@example.com', '', now(), '{"full_name": "One"}'),
  ('00000000-0000-7000-8000-000000010402', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two104@example.com', '', now(), '{"full_name": "Two"}');
insert into public.workshops (id, name, slug, audience, published_at, closes, closes_at, created_by) values
  ('00000000-0000-7000-8000-0000000104a1', 'Reviewed 104', 'reviewed-104', '{"see": {"mode": "accounts"}}', now(), 'date', now() + interval '30 days',
   '00000000-0000-7000-8000-000000010402');
insert into public.workshop_applications (id, workshop, person, status, sent_at) values
  ('00000000-0000-7000-8000-0000000104b1', '00000000-0000-7000-8000-0000000104a1', '00000000-0000-7000-8000-000000010401', 'sent', now() - interval '2 days');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010401", "role": "authenticated"}';
select ok(not (public.my_application('00000000-0000-7000-8000-0000000104a1') ? 'reviewed_on'), 'nobody reviewed it yet');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010402", "role": "authenticated"}';
select lives_ok($$select public.decide_applications('00000000-0000-7000-8000-0000000104a1', '{00000000-0000-7000-8000-0000000104b1}', 'waiting')$$, 'put on the waiting list');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010401", "role": "authenticated"}';
select is(public.my_application('00000000-0000-7000-8000-0000000104a1') ->> 'status', 'sent', 'the waiting list stays hidden');
select is(public.my_application('00000000-0000-7000-8000-0000000104a1') ->> 'reviewed_on',
  to_char(now() at time zone 'Africa/Algiers', 'YYYY-MM-DD'), 'the day it was reviewed doesn''t');
select ok(not (public.my_application('00000000-0000-7000-8000-0000000104a1') ? 'place'), 'nor is there a place in the list');
select is(public.workshop_page('reviewed-104') ->> 'applied', 'sent', 'the same on the workshop''s page');
select is(public.search_workshops('Reviewed 104') -> 0 ->> 'status', 'applied', 'and in the search');

reset role;
update public.workshop_applications set answered_at = now() where id = '00000000-0000-7000-8000-0000000104b1';
set local role authenticated;
select is(public.my_application('00000000-0000-7000-8000-0000000104a1') ->> 'status', 'waiting', 'shown once the result is sent');
select is(public.workshop_page('reviewed-104') ->> 'applied', 'waiting', 'on the page too');
select is(public.search_workshops('Reviewed 104') -> 0 ->> 'status', 'waiting', 'and in the search');
select is(public.withdraw_application('00000000-0000-7000-8000-0000000104a1') ->> 'status', 'withdrawn', 'withdrawn');
select is(public.send_application('00000000-0000-7000-8000-0000000104a1', '{}') ->> 'status', 'sent', 'applying again');
select ok(not (public.my_application('00000000-0000-7000-8000-0000000104a1') ? 'reviewed_on'), 'starts over');

select * from finish();
rollback;
