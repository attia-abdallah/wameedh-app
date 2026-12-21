-- pgTAP tests for my tickets (P1.06, 21 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005401', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one54@example.com', '', now(), '{"full_name": "One"}');
insert into public.workshops (id, name, slug, audience, published_at, default_room) values
  ('00000000-0000-7000-8000-0000000054a1', 'Ticket 54', 'ticket-54', '{"see": {"mode": "accounts"}}', now(), 'A103');
insert into public.workshop_sessions (workshop, position, day, starts, room) values
  ('00000000-0000-7000-8000-0000000054a1', 1, '2026-12-08', '14:00', null),
  ('00000000-0000-7000-8000-0000000054a1', 2, '2026-12-10', '14:00', 'B12');
insert into public.workshop_applications (workshop, person, status) values
  ('00000000-0000-7000-8000-0000000054a1', '00000000-0000-7000-8000-000000005401', 'accepted');

set local role anon;
select throws_ok($$select public.my_tickets()$$, '42501', null, 'signed in only');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005401", "role": "authenticated"}';
select is(jsonb_array_length(public.my_tickets()), 0, 'no ticket before the answer is sent');

reset role;
update public.workshop_applications set answered_at = now();
set local role authenticated;
select is(jsonb_array_length(public.my_tickets()), 1, 'then the ticket');
select is(jsonb_array_length(public.my_tickets() -> 0 -> 'sessions'), 2, 'with its sessions');
select is(public.my_tickets() -> 0 -> 'sessions' -> 0 ->> 'room', 'A103', 'the workshop''s room');
select is(public.my_tickets() -> 0 -> 'sessions' -> 1 ->> 'room', 'B12', 'or the session''s own');

select * from finish();
rollback;
