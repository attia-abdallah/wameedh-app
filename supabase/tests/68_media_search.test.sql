-- pgTAP tests for P5.13 Search pictures, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(17);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000068' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media68', 'Media Sixtyeight'), ('02', 'finder68', 'Finder Sixtyeight'),
             ('03', 'member68', 'Member Sixtyeight')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006801', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000006802', 'pictures', true, false),
  ('00000000-0000-7000-8000-000000006802', 'search_by_person', true, false);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000068a1', 'Embedded Systems 68', now(), '{"see": {"mode": "accounts"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000068b1', '00000000-0000-7000-8000-0000000068a1', 1, '2031-11-29'),
  ('00000000-0000-7000-8000-0000000068b2', '00000000-0000-7000-8000-0000000068a1', 2, '2031-12-06'),
  ('00000000-0000-7000-8000-0000000068b3', '00000000-0000-7000-8000-0000000068a1', 3, '2031-12-10');
insert into public.media_albums (id, kind, workshop, name, day) values
  ('00000000-0000-7000-8000-0000000068c1', 'workshop', '00000000-0000-7000-8000-0000000068a1', null, null),
  ('00000000-0000-7000-8000-0000000068c2', 'trip', null, 'Trip 68', '2031-12-06')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000068d' || n)::uuid, 'drive-68-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 4) n;
insert into public.media_items (id, album, session, file, kind, hidden)
select ('00000000-0000-7000-8000-0000000068e' || n)::uuid, ('00000000-0000-7000-8000-0000000068' || al)::uuid,
  s::uuid, ('00000000-0000-7000-8000-0000000068d' || n)::uuid, 'picture', h
from (values (1, 'c1', '00000000-0000-7000-8000-0000000068b1', false),
             (2, 'c1', '00000000-0000-7000-8000-0000000068b2', false),
             (3, 'c1', '00000000-0000-7000-8000-0000000068b2', true),
             (4, 'c2', null, false)) as v (n, al, s, h);
insert into public.media_tags (item, person) values
  ('00000000-0000-7000-8000-0000000068e1', '00000000-0000-7000-8000-000000006803'),
  ('00000000-0000-7000-8000-0000000068e4', '00000000-0000-7000-8000-000000006803');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006803", "role": "authenticated"}';
select throws_ok($$ select public.media_places() $$, '42501', null, 'a member doesn''t search');
select throws_ok($$ select public.media_search('[{"kind": "day", "id": "2031-12-06"}]') $$, '42501', null, 'in any way');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006801", "role": "authenticated"}';
select ok(not public.has_power('search_by_person'), 'the media team doesn''t get search by person with Pictures');
select is((select count(*)::int from jsonb_array_elements(public.media_places() -> 'albums') a
  where a ->> 'name' in ('Embedded Systems 68', 'Trip 68')), 2, 'the albums');
select is((select jsonb_agg(s -> 'n' order by s -> 'n') from jsonb_array_elements(public.media_places() -> 'sessions') s
  where s ->> 'name' = 'Embedded Systems 68'), '[1, 2]'::jsonb, 'only sessions with pictures');
select is((select (d ->> 'pictures')::int from jsonb_array_elements(public.media_places() -> 'days') d
  where d ->> 'day' = '2031-12-06'), 2, 'a day counts every album, without hidden ones');
select is(jsonb_array_length(public.media_search('[{"kind": "album", "id": "00000000-0000-7000-8000-0000000068c1"}]')), 2, 'an album');
select is(public.media_search('[{"kind": "session", "id": "00000000-0000-7000-8000-0000000068b2"}]') #>> '{0,id}',
  '00000000-0000-7000-8000-0000000068e2', 'a session');
select is(jsonb_array_length(public.media_search('[{"kind": "day", "id": "2031-12-06"}]')), 2, 'a day');
select is(jsonb_array_length(public.media_search(
  '[{"kind": "day", "id": "2031-12-06"}, {"kind": "album", "id": "00000000-0000-7000-8000-0000000068c1"}]')), 1, 'all of them');
select is(jsonb_array_length(public.media_search(
  '[{"kind": "day", "id": "2031-12-06"}, {"kind": "album", "id": "00000000-0000-7000-8000-0000000068c1"}]', false)), 3, 'any of them');
select throws_ok($$ select public.media_search('[{"kind": "person", "id": "00000000-0000-7000-8000-000000006803"}]') $$,
  '42501', null, 'not by person');
select throws_ok($$ select public.media_search('[]') $$, '22023', null, 'nothing isn''t a search');
select throws_ok($$ select public.media_search('[{"kind": "rating", "id": "A"}]') $$, '22023', null, 'nor is anything else');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006802", "role": "authenticated"}';
select is(jsonb_array_length(public.media_search('[{"kind": "person", "id": "00000000-0000-7000-8000-000000006803"}]')), 2, 'by person, with the power');
select is(public.media_search('[{"kind": "person", "id": "00000000-0000-7000-8000-000000006803"}, {"kind": "day", "id": "2031-11-29"}]')
  #>> '{0,id}', '00000000-0000-7000-8000-0000000068e1', 'a person on a day');
select is(jsonb_array_length(public.media_search(
  '[{"kind": "person", "id": "00000000-0000-7000-8000-000000006803"}, {"kind": "session", "id": "00000000-0000-7000-8000-0000000068b2"}]')), 0,
  'someone who isn''t in that session''s pictures');

select * from finish();
rollback;
