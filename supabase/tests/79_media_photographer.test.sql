-- pgTAP tests: any member as the photographer, and names typed before, 24 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000079' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media79', 'Media Seventynine'), ('02', 'karim79', 'Karim Seventynine'),
             ('03', 'closed79', 'Closed Seventynine')) as u (n, name, full_name);
update public.profiles set closed_at = now() where id = '00000000-0000-7000-8000-000000007903';
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000007901', 'pictures', null, true, true);
insert into public.media_albums (id, kind, name) values ('00000000-0000-7000-8000-0000000079a1', 'trip', 'Trip 79');

create function pg_temp.add(n text, who jsonb) returns uuid language sql as $$
  select public.media_add('00000000-0000-7000-8000-000000007901', jsonb_build_object(
    'album', '00000000-0000-7000-8000-0000000079a1', 'drive_id', 'drive-79-' || n, 'name', n || '.jpg',
    'mime', 'image/jpeg', 'size', 1000, 'kind', 'picture') || who);
$$;

select pg_temp.add('1', '{"photographer": "00000000-0000-7000-8000-000000007902"}');
select is((select i.photographer from public.media_items i join public.files f on f.id = i.file where f.drive_id = 'drive-79-1'),
  '00000000-0000-7000-8000-000000007902'::uuid, 'a member outside the media team is credited');
select throws_ok($$ select pg_temp.add('2', '{"photographer": "00000000-0000-7000-8000-000000007903"}') $$,
  '22023', null, 'a closed account is not');
select throws_ok($$ select pg_temp.add('3', '{"photographer": "00000000-0000-7000-8000-000000007999"}') $$,
  '22023', null, 'nor someone who doesn''t exist');

select pg_temp.add('4', '{"photographer_name": "karim t."}');
select pg_temp.add('5', '{"photographer_name": "Salim Seventynine"}');
select pg_temp.add('6', '{"photographer_name": "Karim T."}');
select pg_temp.add('7', '{}');
update public.media_items i set created_at = now() + make_interval(mins => right(f.drive_id, 1)::int)
  from public.files f where f.id = i.file and f.drive_id like 'drive-79-%';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007901", "role": "authenticated"}';
select is(public.media_upload_form() #>> '{names,0}', 'Karim T.', 'names typed before come back, the last used first');
select is(public.media_upload_form() #>> '{names,1}', 'Salim Seventynine', 'then the one before');
select is((select count(*) from jsonb_array_elements_text(public.media_upload_form() -> 'names') n where n ilike 'karim t.'),
  1::bigint, 'written twice, offered once');
select ok(not (public.media_upload_form() -> 'names') @> 'null'::jsonb, 'no name is not a name');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007902", "role": "authenticated"}';
select throws_ok($$ select public.media_upload_form() $$, '42501', null, 'being credited gives no power');

select * from finish();
rollback;
