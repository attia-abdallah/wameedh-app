-- pgTAP tests: what the server functions read and write themselves, as service_role, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(16);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000077' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'photo77')) as u (n, name);
set local role service_role;

-- P0.19: a photo, then another.
select lives_ok($$insert into public.files (id, drive_id, thumb_drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000077f1', 'p1', 't1', 'a.jpg', 'image/jpeg', 5, 'profile_photo', '00000000-0000-7000-8000-000000007701')$$,
  'a photo is recorded');
select lives_ok($$update public.profiles set photo = '00000000-0000-7000-8000-0000000077f1' where id = '00000000-0000-7000-8000-000000007701'$$,
  'and is the person''s');
select is((select f.thumb_drive_id from public.profiles p join public.files f on f.id = p.photo
            where p.id = '00000000-0000-7000-8000-000000007701'), 't1', 'the server finds it to show it');
select lives_ok($$insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000077f2', 'p2', 'b.jpg', 'image/jpeg', 5, 'profile_photo', '00000000-0000-7000-8000-000000007701')$$,
  'another one');
select lives_ok($$update public.profiles set photo = '00000000-0000-7000-8000-0000000077f2' where id = '00000000-0000-7000-8000-000000007701'$$,
  'takes its place');
select lives_ok($$delete from public.files where owner = '00000000-0000-7000-8000-000000007701' and purpose = 'profile_photo'
  and id <> '00000000-0000-7000-8000-0000000077f2'$$, 'the one before is forgotten');
select is((select p.photo::text from public.profiles p where p.id = '00000000-0000-7000-8000-000000007701'),
  '00000000-0000-7000-8000-0000000077f2', 'and the new one stays');

-- P1.04 and P0.44.
select lives_ok($$insert into public.files (drive_id, name, mime, size, purpose, owner) values
  ('c1', 'cv.pdf', 'application/pdf', 5, 'application_file', '00000000-0000-7000-8000-000000007701')$$, 'an applicant''s file is recorded');
select lives_ok($$insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000077f3', 'f1', 'Amiri.ttf', 'font/ttf', 5, 'font', '00000000-0000-7000-8000-000000007701')$$, 'a font''s file too');
select lives_ok($$insert into public.fonts (family, file, format, added_by) values
  ('Amiri', '00000000-0000-7000-8000-0000000077f3', 'truetype', '00000000-0000-7000-8000-000000007701')$$, 'and the font');
select is((select f.name from public.fonts x join public.files f on f.id = x.file where x.family = 'Amiri'), 'Amiri.ttf', 'which the server finds');

-- P5.04: Download asks which file a picture is.
select lives_ok($$select i.id, f.drive_id, f.name from public.media_items i join public.files f on f.id = i.file$$, 'a picture''s file is found for Download');

-- P0.21.
select lives_ok($$select username from public.profiles where id = '00000000-0000-7000-8000-000000007701'$$, 'Delete account checks the username');

-- Nothing else.
select throws_ok($$select full_name from public.profiles$$, '42501', null, 'the rest of a profile stays closed to it');
select throws_ok($$update public.profiles set username = 'x'$$, '42501', null, 'and can''t be changed');
select throws_ok($$delete from public.media_items$$, '42501', null, 'pictures are deleted by media_delete alone');

select * from finish();
rollback;
