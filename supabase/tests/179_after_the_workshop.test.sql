-- pgTAP tests: how many came, seats for applications, the certificate of a past ticket (30 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(15);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001790' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '179@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('1', 'came'), ('2', 'declined'), ('3', 'absent')) as u (n, name);
insert into public.workshops (id, name, slug, audience, published_at, seats, seats_public, closes) values
  ('00000000-0000-7000-8000-0000000179a1', 'Past 179', 'past-179', '{"see": {"mode": "anyone"}}', now(), 2, true, 'by_hand'),
  ('00000000-0000-7000-8000-0000000179a2', 'Quiet 179', 'quiet-179', '{"see": {"mode": "anyone"}}', now(), 2, false, 'by_hand');
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  ('00000000-0000-7000-8000-0000000179b1', '00000000-0000-7000-8000-0000000179a1', 1, current_date - 20, '14:00'),
  ('00000000-0000-7000-8000-0000000179b2', '00000000-0000-7000-8000-0000000179a1', 2, current_date - 18, '14:00'),
  ('00000000-0000-7000-8000-0000000179b3', '00000000-0000-7000-8000-0000000179a2', 1, current_date - 18, '14:00');
insert into public.workshop_applications (workshop, person, status, answered_at) values
  ('00000000-0000-7000-8000-0000000179a1', '00000000-0000-7000-8000-000000017901', 'accepted', now()),
  ('00000000-0000-7000-8000-0000000179a1', '00000000-0000-7000-8000-000000017902', 'declined', null),
  ('00000000-0000-7000-8000-0000000179a1', '00000000-0000-7000-8000-000000017903', 'accepted', now()),
  ('00000000-0000-7000-8000-0000000179a2', '00000000-0000-7000-8000-000000017902', 'declined', now());
insert into public.workshop_attendance (session, person, status, at) values
  ('00000000-0000-7000-8000-0000000179b1', '00000000-0000-7000-8000-000000017901', 'present', now() - interval '20 days'),
  -- Ticked by the organisers afterwards: no time.
  ('00000000-0000-7000-8000-0000000179b2', '00000000-0000-7000-8000-000000017901', 'present', null),
  ('00000000-0000-7000-8000-0000000179b1', '00000000-0000-7000-8000-000000017903', 'absent', null);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000017903", "role": "authenticated"}';
reset role;
update public.workshop_applications set answered_at = null where person = '00000000-0000-7000-8000-000000017903';
set local role authenticated;
select isnt(public.workshops_week(current_date - 20) -> 'items' -> 0 ->> 'status', 'in', 'accepted and not told yet: nothing said');
reset role;
update public.workshop_applications set answered_at = now() where person = '00000000-0000-7000-8000-000000017903';
set local request.jwt.claims = '';
set local role anon;
select is(public.workshop_page('past-179') ->> 'came', '1', 'one person came, counted once over two sessions');
select ok(not (public.workshop_page('quiet-179') ? 'came'), 'nobody checked in: nothing said');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000017901", "role": "authenticated"}';
select is(public.my_tickets() -> 0 ->> 'came', '2', 'both sessions, the one without a time too');
select ok(not (public.my_tickets() -> 0 ? 'certificate'), 'no certificate yet');
select is(public.workshops_week(current_date - 20) -> 'items' -> 0 ->> 'status', 'in', 'the week says they are in');
select ok(not (public.my_application('00000000-0000-7000-8000-0000000179a1') ? 'applications'), 'an accepted person reads no numbers');

reset role;
insert into public.certificates (code, workshop, person, side, role, name, about, month, state) values
  ('W-2026-9179', '00000000-0000-7000-8000-0000000179a1', '00000000-0000-7000-8000-000000017901', 'attendee', 'attendee', 'Came', 'Past 179', date_trunc('month', now())::date, 'to_confirm');
set local role authenticated;
select ok(not (public.my_tickets() -> 0 ? 'certificate'), 'one still to confirm says nothing');
reset role;
update public.certificates set state = 'confirmed', decided_at = now(), given = '{}' where code = 'W-2026-9179';
set local role authenticated;
select is(public.my_tickets() -> 0 ->> 'certificate', 'true', 'confirmed, the ticket says so');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000017903", "role": "authenticated"}';
select ok(not (public.my_tickets() -> 0 ? 'came'), 'who was absent isn''t told zero');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000017902", "role": "authenticated"}';
select isnt(public.workshops_week(current_date - 20) -> 'items' -> 0 ->> 'status', 'in', 'someone else isn''t');
select ok(not (public.my_application('00000000-0000-7000-8000-0000000179a1') ? 'applications'), 'a decline not sent yet shows no sign of itself');
reset role;
update public.workshop_applications set answered_at = now() where person = '00000000-0000-7000-8000-000000017902';
set local role authenticated;
select is(public.my_application('00000000-0000-7000-8000-0000000179a1') ->> 'seats', '2', 'sent: the seats');
select is(public.my_application('00000000-0000-7000-8000-0000000179a1') ->> 'applications', '3', 'and the applications');
select ok(not (public.my_application('00000000-0000-7000-8000-0000000179a2') ? 'seats'), 'hidden seats stay hidden');

select * from finish();
rollback;
