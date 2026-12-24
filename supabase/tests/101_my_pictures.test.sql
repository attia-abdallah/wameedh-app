-- pgTAP tests for P8.10 Your pictures and videos, 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000101' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'tagged101', 'Tagged Onezeroone'), ('02', 'other101', 'Other Onezeroone'),
             ('03', 'media101', 'Media Onezeroone')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000010103', 'pictures', true, true);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000101a1', 'Embedded Systems 101', now(), '{"see": {"mode": "accounts"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000101b1', '00000000-0000-7000-8000-0000000101a1', 1, '2031-11-29'),
  ('00000000-0000-7000-8000-0000000101b2', '00000000-0000-7000-8000-0000000101a1', 2, '2031-12-06');
insert into public.media_albums (id, kind, workshop, name, day) values
  ('00000000-0000-7000-8000-0000000101c1', 'workshop', '00000000-0000-7000-8000-0000000101a1', null, null),
  ('00000000-0000-7000-8000-0000000101c2', 'trip', null, 'Trip 101', '2031-12-20')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000101d' || n)::uuid, 'drive-101-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 8) n;
-- 1 and 2 in the workshop, 3 a video of the trip; 4 not reviewed, 5 hidden, 6 for the media
-- team only, 7 for someone else by name; 8 is not of them.
insert into public.media_items (id, album, session, file, kind, seconds, hidden, rating, shared_with)
select ('00000000-0000-7000-8000-0000000101e' || n)::uuid, ('00000000-0000-7000-8000-0000000101' || al)::uuid,
  s::uuid, ('00000000-0000-7000-8000-0000000101d' || n)::uuid, k, sec, h, r, w
from (values (1, 'c1', '00000000-0000-7000-8000-0000000101b2', 'picture', null::int, false, 'A', 'album'),
             (2, 'c1', '00000000-0000-7000-8000-0000000101b2', 'picture', null, false, 'B', 'album'),
             (3, 'c2', null, 'video', 75, false, 'A', 'album'),
             (4, 'c2', null, 'picture', null, false, null, 'album'),
             (5, 'c2', null, 'picture', null, true, 'A', 'album'),
             (6, 'c2', null, 'picture', null, false, 'A', 'media'),
             (7, 'c2', null, 'picture', null, false, 'A', 'people'),
             (8, 'c2', null, 'picture', null, false, 'A', 'album')) as v (n, al, s, k, sec, h, r, w);
insert into public.media_seen_by (item, person) values
  ('00000000-0000-7000-8000-0000000101e7', '00000000-0000-7000-8000-000000010102');
insert into public.media_tags (item, person)
select ('00000000-0000-7000-8000-0000000101e' || n)::uuid, '00000000-0000-7000-8000-000000010101'
from generate_series(1, 7) n;
insert into public.media_tags (item, person) values
  ('00000000-0000-7000-8000-0000000101e5', '00000000-0000-7000-8000-000000010103');

set local role anon;
select throws_ok('select public.my_pictures()', '42501', null, 'a visitor has none to ask for');

set local role authenticated;
set local request.jwt.claims to '{"sub": "00000000-0000-7000-8000-000000010101", "role": "authenticated"}';
create temporary table got on commit drop as select public.my_pictures() as j;
select is((select jsonb_array_length(j) from got), 2, 'by album');
select is((select j #>> '{0,name}' from got), 'Trip 101', 'the newest album first');
select is((select j #>> '{1,name}' from got), 'Embedded Systems 101', 'a workshop goes by its name');
select is((select jsonb_array_length(j #> '{0,items}') from got), 1,
  'not the unreviewed, the hidden, the media team''s, nor someone else''s');
select is((select j #>> '{0,items,0,seconds}' from got), '75', 'a video says how long it is');
select is((select j #>> '{1,n}' from got), '2', 'all from one session: its number');
select is((select j #>> '{1,first}' from got), '2031-12-06', 'and its day');

reset role;
update public.media_items set session = '00000000-0000-7000-8000-0000000101b1'
 where id = '00000000-0000-7000-8000-0000000101e1';
set local role authenticated;
select is((select (x ->> 'n') is null and x ->> 'first' = '2031-11-29' and x ->> 'last' = '2031-12-06'
             from jsonb_array_elements(public.my_pictures()) x where x ->> 'kind' = 'workshop'), true,
  'from two sessions: no number, the first and last day');

set local request.jwt.claims to '{"sub": "00000000-0000-7000-8000-000000010102", "role": "authenticated"}';
select is(public.my_pictures(), '[]'::jsonb, 'someone on none has none, whatever they may see');
set local request.jwt.claims to '{"sub": "00000000-0000-7000-8000-000000010103", "role": "authenticated"}';
select is(public.my_pictures(), '[]'::jsonb, 'a hidden one stays hidden, even for the media team');

select * from finish();
rollback;
