-- pgTAP tests for P5.04 Picture, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(17);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000065' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media65', 'Media Sixtyfive'), ('02', 'sees65', 'Sees Sixtyfive'),
             ('03', 'member65', 'Member Sixtyfive')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006501', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000006502', 'pictures', true, false);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000065a1', 'Embedded Systems 65', now(), '{"see": {"mode": "accounts"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000065b1', '00000000-0000-7000-8000-0000000065a1', 1, '2026-12-06');
insert into public.media_albums (id, kind, workshop) values
  ('00000000-0000-7000-8000-0000000065c1', 'workshop', '00000000-0000-7000-8000-0000000065a1')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000065d' || n)::uuid, 'drive-65-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 2) n;
insert into public.media_items (id, album, session, file, kind, rating, photographer_name)
select ('00000000-0000-7000-8000-0000000065e' || n)::uuid, '00000000-0000-7000-8000-0000000065c1',
  '00000000-0000-7000-8000-0000000065b1', ('00000000-0000-7000-8000-0000000065d' || n)::uuid, 'picture', r, 'Salim'
from (values (1, 'A'), (2, null)) as v (n, r);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006501", "role": "authenticated"}';
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000065e1']::uuid[], '{"say": "Good one"}') $$, 'a comment');
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000065e1']::uuid[], '{"say": "Good one"}') $$, 'sent twice');
select is(jsonb_array_length(public.media_item('00000000-0000-7000-8000-0000000065e1') -> 'comments'), 1, 'is kept once');
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000065e1']::uuid[], '{"say": "Crop it"}') $$, 'another');
select is(public.media_item('00000000-0000-7000-8000-0000000065e1') #>> '{comments,1,body}', 'Crop it', 'comes after it');
select is(public.media_item('00000000-0000-7000-8000-0000000065e1') #>> '{comments,0,by}', 'Media Sixtyfive', 'with who said it');
select is(public.media_item('00000000-0000-7000-8000-0000000065e1') ->> 'rating', 'A', 'a comment leaves the rating');
select is(public.media_item('00000000-0000-7000-8000-0000000065e1') ->> 'n', '1', 'its session');
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000065e1', '00000000-0000-7000-8000-0000000065e2']::uuid[],
  '{"say": "Both"}') $$, '22023', null, 'one picture at a time');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006502", "role": "authenticated"}';
select is(public.media_item('00000000-0000-7000-8000-0000000065e1') ->> 'edits', 'false', 'the view part changes nothing');
select is(jsonb_array_length(public.media_item('00000000-0000-7000-8000-0000000065e1') -> 'comments'), 2, 'but reads the comments');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006503", "role": "authenticated"}';
select is(public.media_item('00000000-0000-7000-8000-0000000065e1') ->> 'by', 'Salim', 'a member sees the credit');
select ok(not (public.media_item('00000000-0000-7000-8000-0000000065e1') ?| array['comments', 'rating', 'hidden', 'shared_with']),
  'and nothing the media team wrote');
select throws_ok($$ select public.media_item('00000000-0000-7000-8000-0000000065e2') $$, 'P0002', null, 'nor one that waits for a rating');
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000065e1']::uuid[], '{"say": "Hi"}') $$,
  '42501', null, 'nor comments');

set local role anon;
set local request.jwt.claims = '{"role": "anon"}';
select throws_ok($$ select public.media_item('00000000-0000-7000-8000-0000000065e1') $$, 'P0002', null,
  'a visitor, when the workshop is for accounts');
select throws_ok($$ select public.media_item('00000000-0000-7000-8000-0000000065ff') $$, 'P0002', null, 'and one that isn''t there');

select * from finish();
rollback;
