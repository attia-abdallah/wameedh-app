-- pgTAP tests for "Specific people" under Who can see it (P5.02, P5.04), 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(15);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000100' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media100', 'Media Hundred'), ('02', 'nour100', 'Nour Hundred'),
             ('03', 'rania100', 'Rania Hundred'), ('04', 'other100', 'Other Hundred')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000010001', 'pictures', true, true);
insert into public.media_albums (id, kind, name, day)
values ('00000000-0000-7000-8000-0000000100c1', 'trip', 'Trip 100', '2026-10-09');
insert into public.files (id, drive_id, name, mime, size, purpose)
values ('00000000-0000-7000-8000-0000000100d1', 'drive-100-1', '1.jpg', 'image/jpeg', 1000, 'media');
insert into public.media_items (id, album, file, kind, shared_with, rating)
values ('00000000-0000-7000-8000-0000000100e1', '00000000-0000-7000-8000-0000000100c1',
        '00000000-0000-7000-8000-0000000100d1', 'picture', 'media', 'A');

set local role authenticated;
select throws_ok($$ select * from public.media_seen_by $$, '42501', null, 'nobody reads the table itself');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010002", "role": "authenticated"}';
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000100e1']::uuid[],
  '{"shared_with": "people", "seen_by": [{"id": "00000000-0000-7000-8000-000000010002"}]}') $$, '42501', null,
  'nobody lets themselves in');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010001", "role": "authenticated"}';
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000100e1']::uuid[],
  '{"shared_with": "people"}') $$, '22023', null, 'specific people needs someone');
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000100e1']::uuid[],
  '{"shared_with": "people", "seen_by": [{"id": "00000000-0000-7000-8000-000000010002", "name": "x"}, {"id": "00000000-0000-7000-8000-000000010003"}]}') $$,
  'the media team picks them');
select is(jsonb_array_length(public.media_item('00000000-0000-7000-8000-0000000100e1') -> 'seen_by'), 2,
  'and reads them on the picture');
select is(jsonb_array_length(public.media_review('00000000-0000-7000-8000-0000000100c1') #> '{items,0,seen_by}'), 2,
  'and in Review');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010002", "role": "authenticated"}';
select is(public.media_item('00000000-0000-7000-8000-0000000100e1') ->> 'id', '00000000-0000-7000-8000-0000000100e1',
  'someone picked sees it');
select is(public.media_item('00000000-0000-7000-8000-0000000100e1') -> 'seen_by', null, 'without who else does');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010004", "role": "authenticated"}';
select throws_ok($$ select public.media_item('00000000-0000-7000-8000-0000000100e1') $$, 'P0002', null, 'anyone else doesn''t');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010001", "role": "authenticated"}';
select public.media_mark(array['00000000-0000-7000-8000-0000000100e1']::uuid[],
  '{"shared_with": "people", "seen_by": [{"id": "00000000-0000-7000-8000-000000010003"}]}');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010002", "role": "authenticated"}';
select throws_ok($$ select public.media_item('00000000-0000-7000-8000-0000000100e1') $$, 'P0002', null, 'taken off, they no longer see it');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010001", "role": "authenticated"}';
select public.media_mark(array['00000000-0000-7000-8000-0000000100e1']::uuid[], '{"rating": "B"}');
select is(jsonb_array_length(public.media_item('00000000-0000-7000-8000-0000000100e1') -> 'seen_by'), 1, 'a rating leaves the list alone');
select public.media_mark(array['00000000-0000-7000-8000-0000000100e1']::uuid[], '{"shared_with": "board"}');
select is(public.media_item('00000000-0000-7000-8000-0000000100e1') -> 'seen_by', null, 'another answer empties it');

reset role;
select lives_ok($$ select public.media_add('00000000-0000-7000-8000-000000010001', '{"album": "00000000-0000-7000-8000-0000000100c1",
  "drive_id": "drive-100-2", "name": "2.jpg", "mime": "image/jpeg", "size": 10, "kind": "picture", "shared_with": "people",
  "seen_by": [{"id": "00000000-0000-7000-8000-000000010002"}]}') $$, 'an upload can be for specific people');
select is((select count(*)::int from public.media_seen_by s join public.media_items i on i.id = s.item
           join public.files f on f.id = i.file where f.drive_id = 'drive-100-2'), 1, 'who are kept with it');
select is(public.media_file('00000000-0000-7000-8000-000000010002', (select i.id from public.media_items i
  join public.files f on f.id = i.file where f.drive_id = 'drive-100-2')), null, 'and see it once it''s reviewed');

select * from finish();
rollback;
