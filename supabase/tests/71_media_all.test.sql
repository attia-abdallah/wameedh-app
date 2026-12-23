-- pgTAP tests: a workshop in Media from the start, and P5.16 All, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(16);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000071' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media71', 'Media Seventyone'), ('02', 'viewer71', 'Viewer Seventyone'),
             ('03', 'member71', 'Member Seventyone')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000007101', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000007101', 'search_by_person', true, false),
  ('00000000-0000-7000-8000-000000007102', 'pictures', true, false);
insert into public.workshops (id, name, published_at) values
  ('00000000-0000-7000-8000-0000000071a1', 'Published 71', now()),
  ('00000000-0000-7000-8000-0000000071a2', 'Draft 71', null);
insert into public.workshop_sessions (workshop, position, day) values
  ('00000000-0000-7000-8000-0000000071a1', 1, '2031-12-06'), ('00000000-0000-7000-8000-0000000071a1', 2, '2031-12-08');

select is((select count(*)::int from public.media_albums where workshop in
  ('00000000-0000-7000-8000-0000000071a1', '00000000-0000-7000-8000-0000000071a2')), 2, 'a workshop has its album from the start');
select is((select count(*)::int from app.audit_log l where l.subject = 'media_albums' and l.new ->> 'workshop' like '00000000-0000-7000-8000-0000000071a_'), 0,
  'which the audit log leaves out');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007101", "role": "authenticated"}';
select ok(jsonb_path_exists(public.media_home(), '$.albums[*] ? (@.name == "Published 71" && @.pictures == 0)'), 'it shows with no pictures');
select is(jsonb_path_query_first(public.media_home(), '$.albums[*] ? (@.name == "Published 71").strip'), '[]'::jsonb, 'and says so');
select ok(jsonb_path_exists(public.media_home(), '$.albums[*] ? (@.name == "Draft 71")'), 'a draft too, for whoever works on it');
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000071a1') -> 'days'), 2, 'with its sessions');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007102", "role": "authenticated"}';
select ok(not jsonb_path_exists(public.media_home(), '$.albums[*] ? (@.name == "Draft 71")'), 'not for others');

reset role;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000071d' || n)::uuid, 'drive-71-' || n, n || '.jpg', 'image/jpeg', 1000 * n, 'media'
from generate_series(1, 2) n;
insert into public.media_items (id, album, file, kind, rating, hidden)
select ('00000000-0000-7000-8000-0000000071e' || n)::uuid, (select id from public.media_albums where workshop = '00000000-0000-7000-8000-0000000071a1'),
  ('00000000-0000-7000-8000-0000000071d' || n)::uuid, 'picture', r, h
from (values (1, 'A', false), (2, 'F', true)) as v (n, r, h);
insert into public.media_tags (item, person) values
  ('00000000-0000-7000-8000-0000000071e1', '00000000-0000-7000-8000-000000007103');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007101", "role": "authenticated"}';
select ok(jsonb_path_exists(public.media_all(), '$[*] ? (@.id == "00000000-0000-7000-8000-0000000071e1" && @.rating == "A" && @.size == 1000)'), 'All has the picture, with its rating');
select is(jsonb_path_query_first(public.media_all(), '$[*] ? (@.id == "00000000-0000-7000-8000-0000000071e1").album') #>> '{}',
  jsonb_path_query_first(public.media_home(), '$.albums[*] ? (@.name == "Published 71").id') #>> '{}', 'and its album');
select ok(jsonb_path_exists(public.media_all(), '$[*] ? (@.id == "00000000-0000-7000-8000-0000000071e2" && @.hidden == true)'), 'the hidden one is marked');
select ok(jsonb_path_exists(public.media_all(), '$[*].people[*] ? (@.name == "Member Seventyone")'), 'and who is on it, with the power');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007102", "role": "authenticated"}';
select ok(not jsonb_path_exists(public.media_all(), '$[*].people'), 'not without it');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007103", "role": "authenticated"}';
select throws_ok($$ select public.media_all() $$, '42501', null, 'members don''t open Media');

reset role;
select lives_ok($$ delete from public.workshops where id = '00000000-0000-7000-8000-0000000071a2' $$, 'an empty album goes with its workshop');
select is((select count(*)::int from public.media_albums where workshop = '00000000-0000-7000-8000-0000000071a2'), 0, 'it is gone');
-- One with pictures keeps its workshop.
select throws_ok($$ delete from public.workshops where id = '00000000-0000-7000-8000-0000000071a1' $$);

select * from finish();
rollback;
