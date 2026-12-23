-- pgTAP tests for P5.01 Media and its albums, 22 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(19);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000062' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss62', 'Boss Sixtytwo'), ('02', 'media62', 'Media Sixtytwo'),
             ('03', 'board62', 'Board Sixtytwo'), ('04', 'nobody62', 'Nobody Sixtytwo')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000006201', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000006203', id from public.titles where builtin = 'board_member';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000006202', 'pictures', true, true);

insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000062a1', 'Embedded Systems 62', now(), '{"see": {"mode": "accounts"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000062b1', '00000000-0000-7000-8000-0000000062a1', 1, '2026-12-06'),
  ('00000000-0000-7000-8000-0000000062b2', '00000000-0000-7000-8000-0000000062a1', 2, '2026-12-10');
insert into public.media_albums (id, kind, workshop, name, day) values
  ('00000000-0000-7000-8000-0000000062c1', 'workshop', '00000000-0000-7000-8000-0000000062a1', null, null),
  ('00000000-0000-7000-8000-0000000062c2', 'trip', null, 'Trip to Tikjda 62', '2026-10-09')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000062d' || n)::uuid, 'drive-62-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 6) n;
insert into public.media_items (id, album, session, file, kind, seconds, shared_with, rating, hidden)
select ('00000000-0000-7000-8000-0000000062e' || n)::uuid, ('00000000-0000-7000-8000-0000000062' || al)::uuid,
  ('00000000-0000-7000-8000-0000000062' || se)::uuid, ('00000000-0000-7000-8000-0000000062d' || n)::uuid, k, s, sh, r, h
from (values (1, 'c1', 'b1', 'picture', null::int, 'album', 'A', false),
             (2, 'c1', 'b1', 'video', 75, 'album', null, false),
             (3, 'c1', 'b1', 'picture', null, 'album', null, true),
             (4, 'c1', 'b1', 'picture', null, 'board', 'B', false),
             (5, 'c1', 'b1', 'picture', null, 'admin', null, false),
             (6, 'c2', null, 'picture', null, 'media', null, false)) as v (n, al, se, k, s, sh, r, h);

select throws_ok($$ insert into public.media_albums (kind, name) values ('workshop', 'No workshop') $$,
  '23514', null, 'a workshop album needs its workshop');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006204", "role": "authenticated"}';
select throws_ok($$ select public.media_home() $$, '42501', null, 'Media needs the pictures power');
select throws_ok($$ select * from public.media_items $$, '42501', null, 'nobody reads the table itself');
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000062a1') -> 'items'), 1,
  'a member gets what is reviewed and shared with them, from the workshop''s id');
select is(public.media_album('00000000-0000-7000-8000-0000000062c1') -> 'to_review', null, 'and no tools');
select is(public.media_album('00000000-0000-7000-8000-0000000062c1') -> 'edits', 'false'::jsonb, 'nor editing');
select throws_ok($$ select public.media_album('00000000-0000-7000-8000-0000000062c2') $$, 'P0002', null,
  'an album with nothing for them isn''t there');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006203", "role": "authenticated"}';
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000062c1') -> 'items'), 2,
  'the board sees the board''s picture too');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006202", "role": "authenticated"}';
select is((public.media_home() ->> 'hidden')::int, 1, 'the media team sees how many are hidden');
select is((public.media_home() ->> 'to_review')::int, 2, 'and how many wait, without the app admin''s own');
select is(public.media_home() #>> '{albums,0,name}', 'Embedded Systems 62', 'latest album first, named after its workshop');
select is(public.media_home() #> '{albums,0,strip,0}' ? 'id', true, 'with its newest pictures');
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000062c1') -> 'days'), 2,
  'an album lists every session, with or without pictures');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006201", "role": "authenticated"}';
select is((select jsonb_build_array(count(*) filter (where not i ? 'hidden'), count(*) filter (where i ? 'hidden'))
  from jsonb_array_elements(public.media_album('00000000-0000-7000-8000-0000000062c1') -> 'items') i), '[4, 1]'::jsonb,
  'the app admin sees the one kept for them, and the hidden one marked hidden (P5.12)');

reset role;
update public.files set thumb_drive_id = 'small-' || drive_id where drive_id like 'drive-62-%';
select is(public.media_file('00000000-0000-7000-8000-000000006204', '00000000-0000-7000-8000-0000000062e1'),
  'small-drive-62-1', 'a member is sent a picture shared with them, by its small copy');
select is(public.media_file('00000000-0000-7000-8000-000000006204', '00000000-0000-7000-8000-0000000062e3'), null,
  'not a hidden one');
select is(public.media_file(null, '00000000-0000-7000-8000-0000000062e1'), null, 'nor a visitor, for an accounts-only workshop');
select ok(not has_function_privilege('authenticated', 'public.media_file(uuid, uuid)', 'execute'), 'the app can''t ask for a Drive id');
select ok(not has_function_privilege('anon', 'public.media_file(uuid, uuid)', 'execute'), 'nor a visitor');

select * from finish();
rollback;
