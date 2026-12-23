-- pgTAP tests for the workshop page (P1.03, 17 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000005001', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'someone50@example.com', '', now(), '{"full_name": "Someone"}');
insert into public.workshops (id, name, slug, summary, audience, published_at, seats, seats_public, closes, closes_at) values
  ('00000000-0000-7000-8000-0000000050a1', 'Embedded 50', 'embedded-50', 'Blink, then sensors.',
   '{"see": {"mode": "accounts"}, "apply": {"mode": "members"}}', now(), 24, true, 'date', now() + interval '30 days'),
  ('00000000-0000-7000-8000-0000000050a2', 'Open day 50', 'open-day-50', null,
   '{"see": {"mode": "anyone"}}', now(), 30, false, 'date', now() + interval '30 days'),
  ('00000000-0000-7000-8000-0000000050a3', 'Draft 50', 'draft-50', null, null, null, null, false, null, null),
  ('00000000-0000-7000-8000-0000000050a4', 'Past 50', 'past-50', null, null, now(), null, false, 'by_hand', null);
insert into public.workshop_sessions (workshop, position, day, starts, title) values
  ('00000000-0000-7000-8000-0000000050a1', 1, '2030-01-08', '14:00', 'Blink'),
  ('00000000-0000-7000-8000-0000000050a1', 2, '2030-01-10', '14:00', 'Sensors'),
  ('00000000-0000-7000-8000-0000000050a4', 1, current_date - 20, '14:00', null);

set local role anon;
select is(public.workshop_page('open-day-50') ->> 'name', 'Open day 50', 'a visitor opens what anyone can see');
select throws_ok($$select public.workshop_page('embedded-50')$$, 'P0002', null,
  'a visitor never learns a workshop for accounts exists');
select is(public.workshop_page('open-day-50') ->> 'seats', null, 'hidden seats stay hidden');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005001", "role": "authenticated"}';
select is(jsonb_array_length(public.workshop_page('embedded-50') -> 'sessions'), 2, 'its sessions, in order');
select is(public.workshop_page('embedded-50') ->> 'status', 'members', 'a non-member sees members only');
select is(public.workshop_page('00000000-0000-7000-8000-0000000050a1') ->> 'seats', '24', 'by its id too, with its seats');
select throws_ok($$select public.workshop_page('draft-50')$$, 'P0002', null, 'a draft is not there');
select is(public.workshop_page('past-50') ->> 'status', 'past', 'its last day is gone');

select * from finish();
rollback;
