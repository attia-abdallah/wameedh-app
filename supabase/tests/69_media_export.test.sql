-- pgTAP tests for P5.10 Export an album, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000069' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('02', 'media69', 'Media Sixtynine'), ('03', 'member69', 'Member Sixtynine')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006902', 'pictures', true, false);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000069a1', 'Embedded Systems 69', now(), '{"see": {"mode": "accounts"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000069b1', '00000000-0000-7000-8000-0000000069a1', 1, '2031-11-29');
insert into public.media_albums (id, kind, workshop) values
  ('00000000-0000-7000-8000-0000000069c1', 'workshop', '00000000-0000-7000-8000-0000000069a1')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000069d' || n)::uuid, 'drive-69-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 3) n;
insert into public.media_items (id, album, session, file, kind, rating, hidden, shared_with, photographer_name)
select ('00000000-0000-7000-8000-0000000069e' || n)::uuid, '00000000-0000-7000-8000-0000000069c1', s::uuid,
  ('00000000-0000-7000-8000-0000000069d' || n)::uuid, 'picture', r, h, w, 'Rania'
from (values (1, '00000000-0000-7000-8000-0000000069b1', 'A', false, 'album'),
             (2, null, null, true, 'album'),
             (3, null, null, false, 'admin')) as v (n, s, r, h, w);
insert into public.media_tags (item, person) values
  ('00000000-0000-7000-8000-0000000069e1', '00000000-0000-7000-8000-000000006903');
insert into public.media_comments (item, person, body) values
  ('00000000-0000-7000-8000-0000000069e1', '00000000-0000-7000-8000-000000006902', 'Good for the cover');

select ok(not has_function_privilege('anon', 'public.media_export(uuid)', 'execute'), 'a visitor can''t export');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006903", "role": "authenticated"}';
select throws_ok($$ select public.media_export('00000000-0000-7000-8000-0000000069c1') $$, '42501', null, 'nor a member');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006902", "role": "authenticated"}';
select throws_ok($$ select public.media_export('00000000-0000-7000-8000-0000000069ff') $$, 'P0002', null, 'an album that isn''t there');
select is(jsonb_array_length(public.media_export('00000000-0000-7000-8000-0000000069c1')), 2,
  'the media team gets hidden ones too, not the app admin''s own');
select is(public.media_export('00000000-0000-7000-8000-0000000069a1') #>> '{0,name}', '1.jpg', 'by the workshop''s id too');
select is(public.media_export('00000000-0000-7000-8000-0000000069c1') #>> '{0,n}', '1', 'its session');
select is(public.media_export('00000000-0000-7000-8000-0000000069c1') #>> '{0,people,0,name}', 'Member Sixtynine', 'who is on it');
select is(public.media_export('00000000-0000-7000-8000-0000000069c1') #>> '{0,comments,0,body}', 'Good for the cover', 'the comments');
select is(public.media_export('00000000-0000-7000-8000-0000000069c1') #>> '{0,by}', 'Rania', 'the photographer');
select is(public.media_export('00000000-0000-7000-8000-0000000069c1') #>> '{1,hidden}', 'true', 'and which are hidden');

select * from finish();
rollback;
