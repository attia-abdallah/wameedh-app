-- pgTAP tests: folders in Media (P5.15), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(40);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000076' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'edits76'), ('02', 'views76'), ('03', 'other76'), ('04', 'tagged76')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000007601', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000007602', 'pictures', true, false);
-- The ids the app is given, kept to use again.
create temp table made (what text primary key, id uuid) on commit drop;
grant all on made to authenticated, service_role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007602", "role": "authenticated"}';
select is(public.media_folders() -> 'edits', 'false'::jsonb, 'who sees pictures opens Folders');
select throws_ok($$ select public.save_folder(null, null, 'Mine 76', null, null) $$, '42501', null, 'and makes none');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007603", "role": "authenticated"}';
select throws_ok($$ select public.media_folders() $$, '42501', null, 'closed to everyone else');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007601", "role": "authenticated"}';
select lives_ok($$ insert into made select 'visits', public.save_folder(null, null, '  Visits   76 ', 'Every company', array['00000000-0000-7000-8000-000000007603']::uuid[]) $$, 'a folder is made');
select lives_ok($$ insert into made select 'condor', public.save_folder(null, (select id from made where what = 'visits'), 'Condor 76', null, null) $$, 'and one inside it');
select throws_ok($$ select public.save_folder(null, null, 'visits 76', null, null) $$, '23505', null, 'not twice the same name there');
select lives_ok($$ insert into made select 'same', public.save_folder(null, (select id from made where what = 'condor'), 'Visits 76', null, null) $$, 'elsewhere is fine');
select throws_ok($$ select public.save_folder(null, null, '  ', null, null) $$, '22023', null, 'a folder has a name');
select throws_ok($$ select public.save_folder(null, '00000000-0000-7000-8000-0000000076ff', 'Lost 76', null, null) $$, 'P0002', null, 'inside a folder that exists');
select throws_ok($$ select public.save_folder(null, null, 'Who 76', null, array['00000000-0000-7000-8000-0000000076ff']::uuid[]) $$, 'P0002', null, 'with people that exist');

-- One picture seen in Condor, one hidden in Visits.
reset role;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000076d' || n)::uuid, 'drive-76-' || n, n || '.jpg', 'image/jpeg', 1000, 'media' from generate_series(1, 2) n;
insert into public.media_items (id, album, file, kind, rating, hidden) values
  ('00000000-0000-7000-8000-0000000076e1', (select id from made where what = 'condor'), '00000000-0000-7000-8000-0000000076d1', 'picture', 'A', false),
  ('00000000-0000-7000-8000-0000000076e2', (select id from made where what = 'visits'), '00000000-0000-7000-8000-0000000076d2', 'picture', null, true);
insert into public.media_tags (item, person) values ('00000000-0000-7000-8000-0000000076e1', '00000000-0000-7000-8000-000000007604');

set local role authenticated;
select is(jsonb_path_query_first(public.media_folders(), '$.folders[*] ? (@.name == "Visits 76")') - 'id' - 'name',
  '{"folders": 1, "pictures": 1, "videos": 0, "strip": [{"id": "00000000-0000-7000-8000-0000000076e1", "kind": "picture"}]}'::jsonb,
  'its card counts everything under it, without the hidden');
select ok(not jsonb_path_exists(public.media_folders(), '$.folders[*] ? (@.name == "Condor 76")'), 'one inside another is found there');
select is(public.media_album((select id from made where what = 'visits')) ->> 'kind', 'folder', 'a folder opens as an album');
select is(public.media_album((select id from made where what = 'visits')) #>> '{folder,description}', 'Every company', 'with what it says');
select is(jsonb_path_query_array(public.media_album((select id from made where what = 'visits')), '$.folder.inside[*].name'), '["Condor 76"]'::jsonb, 'and the folders in it');
select is(jsonb_path_query_array(public.media_album((select id from made where what = 'visits')), '$.folder.people[*].name'), '["other76", "tagged76"]'::jsonb,
  'its own people first, then who is in its pictures');
select is(jsonb_path_query_array(public.media_album((select id from made where what = 'visits')), '$.folder.people[*].tagged'), '[true, false]'::jsonb, 'told apart');
select is(jsonb_path_query_array(public.media_album((select id from made where what = 'same')), '$.folder.path[*].name'), '["Visits 76", "Condor 76", "Visits 76"]'::jsonb, 'and the way to it');
select ok(not jsonb_path_exists(public.media_home(), '$.albums[*] ? (@.kind == "folder")'), 'no folder is among the albums');
select ok(jsonb_path_exists(public.media_home(), '$.folders[*] ? (@.name == "Condor 76" && exists (@.parent))'), 'Media names them all');
select ok(jsonb_path_exists(public.media_all(), '$[*] ? (@.id == "00000000-0000-7000-8000-0000000076e1")'), 'their pictures are in All');
select ok(jsonb_path_exists(public.media_places(), '$.albums[*] ? (@.name == "Visits 76" && @.kind == "folder")'), 'a search offers a folder whose pictures are deeper');
select ok(jsonb_path_exists(public.media_search(jsonb_build_array(jsonb_build_object('kind', 'album', 'id', (select id from made where what = 'visits')))), '$[*] ? (@.id == "00000000-0000-7000-8000-0000000076e1")'), 'and finds them');
select is(public.media_search(jsonb_build_array(jsonb_build_object('kind', 'album', 'id', (select id from made where what = 'same')))), '[]'::jsonb, 'not from beside them');
select is(jsonb_path_query_array(public.media_upload_form(), '$.albums[*] ? (@.name == "Condor 76").path[*].name'), '["Visits 76", "Condor 76"]'::jsonb, 'Upload offers them, with where they are');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007602", "role": "authenticated"}';
select is(public.media_album((select id from made where what = 'visits')) -> 'edits', 'false'::jsonb, 'who only sees pictures reads it');
select throws_ok($$ select public.save_folder((select id from made where what = 'visits'), null, 'Changed', null, null) $$, '42501', null, 'without changing it');
select throws_ok($$ select public.delete_folder((select id from made where what = 'same')) $$, '42501', null, 'or deleting one');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007603", "role": "authenticated"}';
select is(jsonb_array_length(public.media_album((select id from made where what = 'condor')) -> 'items'), 1, 'a reviewed picture is seen as in any album');
select ok(not public.media_album((select id from made where what = 'condor')) ? 'folder', 'without who and what the media team wrote');

set local role service_role;
select is(jsonb_path_query_array(public.media_upload('00000000-0000-7000-8000-000000007601', (select id from made where what = 'condor'), null), '$.path[*].name'),
  '["Visits 76", "Condor 76"]'::jsonb, 'the server gets its way down the Drive');
select is(public.media_upload('00000000-0000-7000-8000-000000007602', (select id from made where what = 'condor'), null), null, 'only for who edits pictures');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007601", "role": "authenticated"}';
select lives_ok($$ select public.save_folder((select id from made where what = 'visits'), null, 'Companies 76', '', array['00000000-0000-7000-8000-000000007604']::uuid[]) $$, 'changed');
select is(public.media_album((select id from made where what = 'visits')) #>> '{folder,name}', 'Companies 76', 'its name');
select ok(not (public.media_album((select id from made where what = 'visits')) -> 'folder') ? 'description', 'no description left');
select is(jsonb_path_query_array(public.media_album((select id from made where what = 'visits')), '$.folder.people[*]'),
  '[{"id": "00000000-0000-7000-8000-000000007604", "name": "tagged76", "tagged": true}]'::jsonb, 'and its people, nobody twice');
select throws_ok($$ select public.delete_folder((select id from made where what = 'visits')) $$, '22023', null, 'one with something in it stays');
select lives_ok($$ select public.delete_folder((select id from made where what = 'same')) $$, 'an empty one goes');
select throws_ok($$ select public.delete_folder((select id from made where what = 'same')) $$, 'P0002', null, 'once');

set local role anon;
set local request.jwt.claims = '{"role": "anon"}';
select throws_ok($$ select public.media_folders() $$, '42501', null, 'not signed out');

select * from finish();
rollback;
