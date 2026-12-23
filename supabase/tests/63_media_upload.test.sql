-- pgTAP tests for P5.02 Upload pictures, 22 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(18);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000063' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media63', 'Media Sixtythree'), ('02', 'one63', 'One Sixtythree'),
             ('03', 'nobody63', 'Nobody Sixtythree')) as u (n, name, full_name);
insert into public.workshops (id, name, published_at) values
  ('00000000-0000-7000-8000-0000000063a1', 'Embedded Systems 63', now()),
  ('00000000-0000-7000-8000-0000000063a2', 'Git 63', now()),
  ('00000000-0000-7000-8000-0000000063a3', 'Draft 63', null);
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000063b1', '00000000-0000-7000-8000-0000000063a1', 1, '2026-12-06'),
  ('00000000-0000-7000-8000-0000000063b2', '00000000-0000-7000-8000-0000000063a1', 2, '2026-12-08'),
  ('00000000-0000-7000-8000-0000000063b3', '00000000-0000-7000-8000-0000000063a2', 1, '2026-12-09');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006301', 'pictures', null, true, true),
  ('00000000-0000-7000-8000-000000006302', 'pictures', '00000000-0000-7000-8000-0000000063a2', true, true);
update public.upload_limits set limited = true, size = 1.5, unit = 'GB' where key = 'videos';
update public.upload_limits set limited = false where key = 'pictures';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006303", "role": "authenticated"}';
select throws_ok($$ select public.media_upload_form() $$, '42501', null, 'uploading needs the pictures power');
select throws_ok($$ select public.media_add('00000000-0000-7000-8000-000000006301', '{}') $$, '42501', null,
  'and nobody adds a picture without the server');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006301", "role": "authenticated"}';
select ok(jsonb_path_exists(public.media_upload_form(), '$.albums[*] ? (@.name == "Embedded Systems 63")'), 'a published workshop is an album');
select ok(jsonb_path_exists(public.media_upload_form(), '$.albums[*] ? (@.name == "Draft 63")'), 'a draft too, for the media team');
select is(jsonb_path_query_first(public.media_upload_form(), '$.albums[*] ? (@.name == "Embedded Systems 63").sessions[1].n'), '2'::jsonb,
  'with its sessions, numbered');
select is(public.media_upload_form() #>> '{team,0,name}', 'Media Sixtythree', 'the photographer list starts with you');
select is((public.media_upload_form() ->> 'videos_limit')::bigint, 1500000000::bigint, 'the video limit, in bytes');
select is(public.media_upload_form() -> 'pictures_limit', null, 'no limit says nothing');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006302", "role": "authenticated"}';
select is(jsonb_array_length(public.media_upload_form() -> 'albums'), 1, 'the power for one workshop gives that workshop');

reset role;
select is(public.media_upload('00000000-0000-7000-8000-000000006302', '00000000-0000-7000-8000-0000000063a1', null), null,
  'and no other');
select is(public.media_upload('00000000-0000-7000-8000-000000006301', '00000000-0000-7000-8000-0000000063a1',
  '00000000-0000-7000-8000-0000000063b3'), null, 'a session of another workshop is refused');
select is(public.media_upload('00000000-0000-7000-8000-000000006301', '00000000-0000-7000-8000-0000000063a1',
  '00000000-0000-7000-8000-0000000063b2') ->> 'n', '2', 'the folder is the session''s');

create temporary table added on commit drop as
select public.media_add('00000000-0000-7000-8000-000000006301', jsonb_build_object(
  'album', '00000000-0000-7000-8000-0000000063a1', 'session', '00000000-0000-7000-8000-0000000063b2',
  'drive_id', 'drive-63-1', 'thumb', 'small-63-1', 'name', 'a.jpg', 'mime', 'image/jpeg', 'size', 1000,
  'kind', 'picture', 'photographer_name', ' Salim ', 'shared_with', 'board')) as id;
select is((select i.photographer_name || ', ' || i.shared_with from public.media_items i join added on added.id = i.id),
  'Salim, board', 'an added picture keeps who took it and who sees it');
select is((select a.workshop from public.media_albums a join public.media_items i on i.album = a.id join added on added.id = i.id),
  '00000000-0000-7000-8000-0000000063a1'::uuid, 'in its workshop''s album');
select is(public.media_add('00000000-0000-7000-8000-000000006301', '{"drive_id": "drive-63-1"}'), (select id from added),
  'asked twice, one picture');
select lives_ok($$ select public.media_add('00000000-0000-7000-8000-000000006301', '{"album": "00000000-0000-7000-8000-0000000063a1",
  "drive_id": "drive-63-2", "name": "b.mp4", "mime": "video/mp4", "size": 1000, "kind": "video", "seconds": 12}') $$,
  'a second one joins the same album');
select throws_ok($$ select public.media_add('00000000-0000-7000-8000-000000006302', '{"album": "00000000-0000-7000-8000-0000000063a1",
  "drive_id": "drive-63-3", "name": "c.jpg", "mime": "image/jpeg", "size": 1000, "kind": "picture"}') $$,
  '42501', null, 'someone without the power for that workshop adds nothing');
select throws_ok($$ select public.media_add('00000000-0000-7000-8000-000000006301', '{"album": "00000000-0000-7000-8000-0000000063a1",
  "drive_id": "drive-63-4", "name": "d.jpg", "mime": "image/jpeg", "size": 1000, "kind": "picture",
  "photographer": "00000000-0000-7000-8000-000000006303"}') $$,
  '22023', null, 'nor credits someone outside the media team');

select * from finish();
rollback;
