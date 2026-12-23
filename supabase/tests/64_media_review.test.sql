-- pgTAP tests for P5.03 Review, 22 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(21);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000064' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media64', 'Media Sixtyfour'), ('02', 'sees64', 'Sees Sixtyfour'),
             ('03', 'member64', 'Member Sixtyfour')) as u (n, name, full_name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006401', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000006402', 'pictures', true, false);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000064a1', 'Embedded Systems 64', now(), '{"see": {"mode": "accounts"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000064b1', '00000000-0000-7000-8000-0000000064a1', 1, '2026-12-06'),
  ('00000000-0000-7000-8000-0000000064b2', '00000000-0000-7000-8000-0000000064a1', 2, '2026-12-10');
insert into public.media_albums (id, kind, workshop) values
  ('00000000-0000-7000-8000-0000000064c1', 'workshop', '00000000-0000-7000-8000-0000000064a1')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000064d' || n)::uuid, 'drive-64-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 4) n;
insert into public.media_items (id, album, session, file, kind, shared_with, photographer_name, created_at)
select ('00000000-0000-7000-8000-0000000064e' || n)::uuid, '00000000-0000-7000-8000-0000000064c1',
  ('00000000-0000-7000-8000-0000000064' || se)::uuid, ('00000000-0000-7000-8000-0000000064d' || n)::uuid, 'picture', sh, 'Salim',
  now() + make_interval(mins => n)
from (values (1, 'b1', 'album'), (2, 'b1', 'album'), (3, 'b2', 'album'), (4, 'b2', 'admin')) as v (n, se, sh);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006402", "role": "authenticated"}';
select throws_ok($$ select public.media_review('00000000-0000-7000-8000-0000000064c1') $$, '42501', null,
  'seeing Media isn''t reviewing it');
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e1']::uuid[], '{"rating": "A"}') $$,
  '42501', null, 'nor rating');
select is(public.media_review(), null, 'so nothing waits for them');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006403", "role": "authenticated"}';
select throws_ok($$ select public.media_album('00000000-0000-7000-8000-0000000064a1') $$, 'P0002', null,
  'a member sees nothing of an album not reviewed yet');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006401", "role": "authenticated"}';
select is(public.media_review() ->> 'album', '00000000-0000-7000-8000-0000000064c1', 'with no album, the one that waits');
select is(jsonb_array_length(public.media_review('00000000-0000-7000-8000-0000000064a1') -> 'items'), 3,
  'every picture but the app admin''s own, from the workshop''s id too');
select is(public.media_review('00000000-0000-7000-8000-0000000064c1', '00000000-0000-7000-8000-0000000064b2') ->> 'n', '2',
  'one session, by its number');
select is(jsonb_array_length(public.media_review('00000000-0000-7000-8000-0000000064c1', '00000000-0000-7000-8000-0000000064b2') -> 'items'), 1,
  'with its own pictures');
select is(public.media_review() #>> '{items,0,by}', 'Salim', 'and who took them');

select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e1', '00000000-0000-7000-8000-0000000064e2']::uuid[],
  '{"rating": "B"}') $$, 'a selection is rated at once');
select is(public.media_review() #>> '{items,1,rating}', 'B', 'and keeps it');
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e2']::uuid[], '{"hidden": true}') $$, 'one is hidden');
select is(public.media_review() #>> '{items,1,rating}', 'B', 'which leaves its rating alone');
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e1']::uuid[], '{"comment": " Crop the left "}') $$,
  'a comment');
select is(public.media_review() #>> '{items,0,comment}', 'Crop the left', 'is kept, tidied');
reset role;
insert into public.media_comments (item, person, body, created_at) values
  ('00000000-0000-7000-8000-0000000064e1', '00000000-0000-7000-8000-000000006402', 'Good one', now() + interval '1 hour');
set local role authenticated;
select lives_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e1']::uuid[], '{"comment": "Crop the right"}') $$,
  'changed later');
select is(public.media_review() #>> '{items,0,comment}', 'Crop the right', 'it is their own that changes, not another person''s');
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e1', '00000000-0000-7000-8000-0000000064e4']::uuid[],
  '{"rating": "A"}') $$, '42501', null, 'one that isn''t theirs refuses the whole change');
select throws_ok($$ select public.media_mark(array['00000000-0000-7000-8000-0000000064e1']::uuid[], '{"rating": "Z"}') $$,
  '23514', null, 'only A, B, C and F');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006403", "role": "authenticated"}';
select is(jsonb_array_length(public.media_album('00000000-0000-7000-8000-0000000064a1') -> 'items'), 1,
  'the member now sees the rated one, not the hidden one');

reset role;
select is(public.media_original('00000000-0000-7000-8000-000000006403', '00000000-0000-7000-8000-0000000064e3'), null,
  'and is never sent one that waits');

select * from finish();
rollback;
