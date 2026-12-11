-- pgTAP tests for the files migration: only the server functions write files and photos.
begin;
create extension if not exists pgtap with schema extensions;

select plan(5);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000021', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
  'nour@example.com', '', now(), '{"full_name": "Nour"}');

insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
values ('drive-1', 'drive-1-small', 'me.jpg', 'image/jpeg', 1000, 'profile_photo', '00000000-0000-7000-8000-000000000021');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000021", "role": "authenticated"}';

select throws_ok('select * from public.files', '42501', null, 'a member cannot read the files table');
select throws_ok($$insert into public.files (drive_id, name, mime, size, purpose) values ('x', 'x', 'image/png', 1, 'profile_photo')$$,
  '42501', null, 'a member cannot add a file');
select throws_ok($$update public.profiles set photo = (select app.uuid_v7())$$, '42501', null,
  'a member cannot set their own photo');
select is((select photo from public.profiles), null, 'a member reads their photo (none yet)');

reset role;
set local role anon;
select throws_ok('select * from public.files', '42501', null, 'a visitor cannot read the files table');
reset role;

select * from finish();
rollback;
