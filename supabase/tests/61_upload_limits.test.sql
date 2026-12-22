-- pgTAP tests for P5.14 Upload limits, 22 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000061' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss61', 'Boss Sixtyone'), ('02', 'viewer61', 'Viewer Sixtyone'), ('03', 'nobody61', 'Nobody Sixtyone')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000006101', id from public.titles where builtin = 'app_admin';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000006102', 'media_settings', true, false);

select is(public.sees_media_settings('00000000-0000-7000-8000-000000006102'), true, 'the server lets the view power see the Drive line');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006103", "role": "authenticated"}';
select throws_ok($$ select public.upload_limits() $$, '42501', null, 'the limits need the media settings power');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006102", "role": "authenticated"}';
select is(public.upload_limits() #>> '{videos,limited}', 'false', 'no limit until someone sets one');
select throws_ok($$ select public.save_upload_limits('{"pictures": {"limited": false, "unit": "MB"}, "videos": {"limited": false, "unit": "GB"}}') $$,
  '42501', null, 'the view part can''t save');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006101", "role": "authenticated"}';
select throws_ok($$ select public.save_upload_limits('{"pictures": {"limited": true, "unit": "MB"}, "videos": {"limited": false, "unit": "GB"}}') $$,
  '22023', 'Not a size', 'a limit that is on needs a size');
select lives_ok($$ select public.save_upload_limits('{"pictures": {"limited": false, "unit": "MB"}, "videos": {"limited": true, "size": 1.5, "unit": "GB"}}') $$,
  'the app admin sets a limit for videos');
select is(public.upload_limits() -> 'videos', '{"limited": true, "size": 1.5, "unit": "GB"}'::jsonb, 'and reads it back');
select lives_ok($$ select public.save_upload_limits('{"pictures": {"limited": false, "unit": "MB"}, "videos": {"limited": false, "unit": "GB"}}') $$,
  'turned off without a size');

select * from finish();
rollback;
