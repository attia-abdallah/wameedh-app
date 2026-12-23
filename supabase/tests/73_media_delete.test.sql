-- pgTAP tests: deleting pictures (P5.17), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000073' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'edits73'), ('02', 'views73')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000007301', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000007302', 'pictures', true, false);
insert into public.workshops (id, name, published_at) values ('00000000-0000-7000-8000-0000000073a1', 'Album 73', now());
insert into public.files (id, drive_id, thumb_drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000073d' || n)::uuid, 'drive-73-' || n, case when n = 1 then 'thumb-73-1' end, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 3) n;
insert into public.media_items (id, album, file, kind, shared_with)
select ('00000000-0000-7000-8000-0000000073e' || n)::uuid, (select id from public.media_albums where workshop = '00000000-0000-7000-8000-0000000073a1'),
  ('00000000-0000-7000-8000-0000000073d' || n)::uuid, 'picture', case when n = 3 then 'admin' else 'album' end
from generate_series(1, 3) n;
insert into public.media_comments (item, person, body) values
  ('00000000-0000-7000-8000-0000000073e1', '00000000-0000-7000-8000-000000007301', 'Blurry');

set local role authenticated;
select throws_ok($$ select public.media_delete('00000000-0000-7000-8000-000000007301', array['00000000-0000-7000-8000-0000000073e1']::uuid[], true) $$,
  '42501', null, 'only the server calls it');

set local role service_role;
select is(public.media_delete('00000000-0000-7000-8000-000000007302', array['00000000-0000-7000-8000-0000000073e1']::uuid[], false), null,
  'not with the view power alone');
select is(public.media_delete('00000000-0000-7000-8000-000000007301', array['00000000-0000-7000-8000-0000000073e1', '00000000-0000-7000-8000-0000000073e3']::uuid[], true), null,
  'nor one kept for the app admin');
select throws_ok($$ select public.media_delete('00000000-0000-7000-8000-000000007301', '{}'::uuid[], false) $$, '22023', null, 'none is not a request');
select is(public.media_delete('00000000-0000-7000-8000-000000007301', array['00000000-0000-7000-8000-0000000073e1']::uuid[], false),
  '[{"id": "00000000-0000-7000-8000-0000000073e1", "file": "drive-73-1", "thumb": "thumb-73-1"}]'::jsonb, 'first, which files these are');
reset role;
select is((select count(*)::int from public.media_items where id::text like '00000000-0000-7000-8000-0000000073e_'), 3, 'nothing is deleted by asking');

set local role service_role;
select is(public.media_delete('00000000-0000-7000-8000-000000007301', array['00000000-0000-7000-8000-0000000073e1']::uuid[], true), '[]'::jsonb, 'then they are gone');
select is(public.media_delete('00000000-0000-7000-8000-000000007301', array['00000000-0000-7000-8000-0000000073e1', '00000000-0000-7000-8000-0000000073e2']::uuid[], false),
  '[{"id": "00000000-0000-7000-8000-0000000073e2", "file": "drive-73-2"}]'::jsonb, 'one already deleted does not stop the others');
reset role;
select is((select count(*)::int from public.media_items where id::text like '00000000-0000-7000-8000-0000000073e_'), 2, 'only that one left its album');
select is((select count(*)::int from public.files where drive_id = 'drive-73-1'), 0, 'its file too');
select is((select count(*)::int from public.media_comments where item = '00000000-0000-7000-8000-0000000073e1'), 0, 'and its comments');
select is((select l.actor from app.audit_log l where l.subject = 'media_items' and l.action = 'delete' and l.row_id = '00000000-0000-7000-8000-0000000073e1'),
  '00000000-0000-7000-8000-000000007301'::uuid, 'the audit log says who');

select * from finish();
rollback;
