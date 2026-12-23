-- pgTAP tests for P5.12 Filter pictures, 23 Dec: what an album says of each picture.
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000067' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media67', 'Media Sixtyseven'), ('03', 'member67', 'Member Sixtyseven')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006701', 'pictures', true, true);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000067a1', 'Embedded Systems 67', now(), '{"see": {"mode": "accounts"}}');
insert into public.media_albums (id, kind, workshop) values
  ('00000000-0000-7000-8000-0000000067c1', 'workshop', '00000000-0000-7000-8000-0000000067a1')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000067d' || n)::uuid, 'drive-67-' || n, n || '.jpg', 'image/jpeg', 1000 * n, 'media'
from generate_series(1, 2) n;
insert into public.media_items (id, album, file, kind, rating, hidden, photographer_name, created_at) values
  ('00000000-0000-7000-8000-0000000067e1', '00000000-0000-7000-8000-0000000067c1',
   '00000000-0000-7000-8000-0000000067d1', 'picture', 'A', false, 'Rania', now()),
  ('00000000-0000-7000-8000-0000000067e2', '00000000-0000-7000-8000-0000000067c1',
   '00000000-0000-7000-8000-0000000067d2', 'picture', 'F', true, null, now() - interval '1 hour');
insert into public.media_tags (item, person) values
  ('00000000-0000-7000-8000-0000000067e1', '00000000-0000-7000-8000-000000006703');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006703", "role": "authenticated"}';
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000067c1') -> 'items'), 1, 'a member gets no hidden picture');
select is(public.media_album('00000000-0000-7000-8000-0000000067c1') #>> '{items,0,size}', '1000', 'its size');
select is(public.media_album('00000000-0000-7000-8000-0000000067c1') #>> '{items,0,by}', 'Rania', 'and its photographer');
select ok(not (public.media_album('00000000-0000-7000-8000-0000000067c1') #> '{items,0}' ?| array['rating', 'people', 'hidden']),
  'never its rating or who is on it');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006701", "role": "authenticated"}';
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000067c1') -> 'items'), 2, 'the media team gets the hidden one too');
select is(public.media_album('00000000-0000-7000-8000-0000000067c1') #>> '{items,1,hidden}', 'true', 'marked hidden');
select is(public.media_album('00000000-0000-7000-8000-0000000067c1') #>> '{items,0,rating}', 'A', 'with the rating');
select is(public.media_album('00000000-0000-7000-8000-0000000067c1') #>> '{items,0,people,0,name}', 'Member Sixtyseven', 'and who is on it');
select is(public.media_review('00000000-0000-7000-8000-0000000067c1') #>> '{items,0,size}', '2000', 'Review has the size');

select * from finish();
rollback;
