-- pgTAP tests for the application's status (P1.05, 21 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005301', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one53@example.com', '', now(), '{"full_name": "One"}'),
  ('00000000-0000-7000-8000-000000005302', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two53@example.com', '', now(), '{"full_name": "Two"}');
insert into public.workshops (id, name, slug, audience, published_at, closes, closes_at) values
  ('00000000-0000-7000-8000-0000000053a1', 'Status 53', 'status-53', '{"see": {"mode": "accounts"}}', now(), 'date', now() + interval '30 days');
insert into public.workshop_applications (workshop, person, status, sent_at) values
  ('00000000-0000-7000-8000-0000000053a1', '00000000-0000-7000-8000-000000005301', 'accepted', now() - interval '2 days'),
  ('00000000-0000-7000-8000-0000000053a1', '00000000-0000-7000-8000-000000005302', 'waiting', now() - interval '1 day');

set local role anon;
select throws_ok($$select public.my_application('00000000-0000-7000-8000-0000000053a1')$$, '42501', null, 'signed in only');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005302", "role": "authenticated"}';
select is(public.my_application('00000000-0000-7000-8000-0000000053a1') ->> 'place', '1', 'the place on the waiting list');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005301", "role": "authenticated"}';
select is(public.my_application('00000000-0000-7000-8000-0000000053a1') ->> 'status', 'sent', 'an answer not sent yet stays hidden');
select is(public.my_application('00000000-0000-7000-8000-0000000053a1') ->> 'open', 'true', 'still open');

reset role;
update public.workshop_applications set answered_at = now() where person = '00000000-0000-7000-8000-000000005301';
set local role authenticated;
select is(public.my_application('00000000-0000-7000-8000-0000000053a1') ->> 'status', 'accepted', 'shown once sent');
select is(public.withdraw_application('00000000-0000-7000-8000-0000000053a1') ->> 'status', 'withdrawn', 'withdrawn');
select ok(public.my_application('00000000-0000-7000-8000-0000000053a1') ? 'withdrawn_at', 'and when');
select throws_ok($$select public.withdraw_application('00000000-0000-7000-8000-0000000053a1')$$, 'P0002', null, 'once');
select ok(not (public.workshop_page('status-53') ? 'applied'), 'the page offers Apply again');
select is(public.send_application('00000000-0000-7000-8000-0000000053a1', '{}') ->> 'status', 'sent', 'applying again');

reset role;
update public.workshop_applications set status = 'declined', answered_at = now() where person = '00000000-0000-7000-8000-000000005301';
set local role authenticated;
select throws_ok($$select public.withdraw_application('00000000-0000-7000-8000-0000000053a1')$$, 'P0002', null,
  'a decline that was sent can''t be withdrawn');
select throws_ok($$select public.my_application('00000000-0000-7000-8000-0000000053ff')$$, 'P0002', null, 'no application');

select * from finish();
rollback;
