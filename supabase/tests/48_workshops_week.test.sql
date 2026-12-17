-- pgTAP tests for the week of workshops (P1.01, 17 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004801', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'someone48@example.com', '', now(), '{"full_name": "Someone"}');
-- A published workshop for accounts, members apply; one for anyone; one draft; one for accounts, closed by hand.
insert into public.workshops (id, name, audience, published_at, closes, closes_at) values
  ('00000000-0000-7000-8000-0000000048a1', 'Embedded 48', '{"see": {"mode": "accounts"}, "apply": {"mode": "members"}}', now(), 'date', now() + interval '30 days'),
  ('00000000-0000-7000-8000-0000000048a2', 'Open day 48', '{"see": {"mode": "anyone"}}', now(), 'date', now() + interval '30 days'),
  ('00000000-0000-7000-8000-0000000048a3', 'Draft 48', null, null, null, null);
insert into public.workshops (id, name, published_at, closes, closed_by_hand_at) values
  ('00000000-0000-7000-8000-0000000048a4', 'Closed 48', now(), 'by_hand', now());
insert into public.workshop_sessions (workshop, position, day, starts, room) values
  ('00000000-0000-7000-8000-0000000048a1', 1, '2030-01-07', '14:00', 'A103'),
  ('00000000-0000-7000-8000-0000000048a1', 2, '2030-01-09', '14:00', null),
  ('00000000-0000-7000-8000-0000000048a2', 1, '2030-01-08', '10:00', 'B12'),
  ('00000000-0000-7000-8000-0000000048a3', 1, '2030-01-08', '10:00', 'B12'),
  ('00000000-0000-7000-8000-0000000048a4', 1, '2030-01-08', '16:00', 'B12'),
  ('00000000-0000-7000-8000-0000000048a1', 3, '2030-01-14', '14:00', null);

-- 2030-01-08 is a Tuesday: the week starts Saturday 5 Jan.
set local role anon;
select is(public.workshops_week('2030-01-08') ->> 'first', '2030-01-05', 'the week starts on Saturday');
select is(jsonb_array_length(public.workshops_week('2030-01-08') -> 'items'), 1,
  'a visitor sees only what anyone can see');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004801", "role": "authenticated"}';
select is(jsonb_array_length(public.workshops_week('2030-01-08') -> 'items'), 4,
  'an account sees published workshops for accounts, not drafts');
select is((public.workshops_week('2030-01-08') -> 'items' -> 0 ->> 'session'), '1',
  'a workshop with several sessions numbers them');
select is((public.workshops_week('2030-01-08') -> 'items' -> 0 ->> 'status'), 'members',
  'a non-member sees members can apply');
select is((public.workshops_week('2030-01-08') -> 'items' -> 1 ->> 'status'), 'open',
  'open to apply');
select is((public.workshops_week('2030-01-08') -> 'items' -> 2 ->> 'status'), 'closed',
  'closed by hand');
select is((public.workshops_week('2030-01-08') -> 'next' ->> 'day'), '2030-01-14',
  'the next session after the week');

select * from finish();
rollback;
