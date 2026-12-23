-- pgTAP tests: a workshop's picture (P1.13 Artwork), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(17);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000075' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'maker75'), ('02', 'media75'), ('03', 'other75'), ('04', 'ticket75')) as u (n, name);
insert into public.workshops (id, name, created_by, published_at) values
  ('00000000-0000-7000-8000-0000000075a1', 'Draft 75', '00000000-0000-7000-8000-000000007501', null),
  ('00000000-0000-7000-8000-0000000075a2', 'Posted 75', '00000000-0000-7000-8000-000000007501', now());
insert into public.person_powers (person, power, can_view, can_edit) values ('00000000-0000-7000-8000-000000007502', 'pictures', true, true);
insert into public.workshop_tickets (workshop, part, person, sent_by) values
  ('00000000-0000-7000-8000-0000000075a1', 'artwork', '00000000-0000-7000-8000-000000007504', '00000000-0000-7000-8000-000000007501');

select is(public.workshop_artwork_place('00000000-0000-7000-8000-000000007502', '00000000-0000-7000-8000-0000000075a1'), 'Draft 75', 'the media team may change it');
select is(public.workshop_artwork_place('00000000-0000-7000-8000-000000007504', '00000000-0000-7000-8000-0000000075a1'), 'Draft 75', 'and whoever has its ticket');
select is(public.workshop_artwork_place('00000000-0000-7000-8000-000000007504', '00000000-0000-7000-8000-0000000075a2'), null, 'for that workshop only');
select is(public.workshop_artwork_place('00000000-0000-7000-8000-000000007503', '00000000-0000-7000-8000-0000000075a1'), null, 'nobody else');

select is(public.workshop_artwork_set('00000000-0000-7000-8000-000000007503', '00000000-0000-7000-8000-0000000075a1',
  '{"drive_id": "no", "name": "a.png", "mime": "image/png", "size": 5}'), null, 'without it nothing is set');
select is(public.workshop_artwork_set('00000000-0000-7000-8000-000000007504', '00000000-0000-7000-8000-0000000075a1',
  '{"drive_id": "d1", "thumb": "t1", "name": "a.png", "mime": "image/png", "size": 5}') -> 'before', '[]'::jsonb, 'the first one replaces nothing');
select is(public.workshop_artwork_set('00000000-0000-7000-8000-000000007502', '00000000-0000-7000-8000-0000000075a1',
  '{"drive_id": "d2", "thumb": "t2", "name": "b.png", "mime": "image/png", "size": 5}') -> 'before', '["d1", "t1"]'::jsonb, 'the next one gives back the first');
select is((select count(*)::int from public.files where purpose = 'workshop_artwork' and drive_id in ('d1', 'd2')), 1, 'which is forgotten');
select is(public.workshop_artwork_file('00000000-0000-7000-8000-000000007504', '00000000-0000-7000-8000-0000000075a1'), 't2', 'a draft''s picture is for who works on it');
select is(public.workshop_artwork_file('00000000-0000-7000-8000-000000007503', '00000000-0000-7000-8000-0000000075a1'), null, 'not for others');

select public.workshop_artwork_set('00000000-0000-7000-8000-000000007502', '00000000-0000-7000-8000-0000000075a2',
  '{"drive_id": "d3", "thumb": "t3", "name": "c.jpg", "mime": "image/jpeg", "size": 5}');
select is(public.workshop_artwork_file('00000000-0000-7000-8000-000000007503', '00000000-0000-7000-8000-0000000075a2'), 't3', 'once posted, for whoever it is meant for');
select is(public.workshop_artwork_file(null, '00000000-0000-7000-8000-0000000075a2'), null, 'accounts only here, so not a visitor');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007503", "role": "authenticated"}';
select ok(public.workshop_page('00000000-0000-7000-8000-0000000075a2') ? 'picture', 'the page says it has one');
select ok(jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Posted 75").picture'), 'and so does its box');
select throws_ok($$ select public.workshop_artwork_set('00000000-0000-7000-8000-000000007502', '00000000-0000-7000-8000-0000000075a2', null) $$,
  '42501', null, 'only the server sets it');
reset role;

select is(public.workshop_artwork_set('00000000-0000-7000-8000-000000007502', '00000000-0000-7000-8000-0000000075a2', null),
  '{"before": ["d3", "t3"]}'::jsonb, 'taken away');
select is((select artwork from public.workshops where id = '00000000-0000-7000-8000-0000000075a2'), null, 'it has none again');

select * from finish();
rollback;
