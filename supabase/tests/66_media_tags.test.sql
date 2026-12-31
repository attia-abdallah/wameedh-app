-- pgTAP tests for P5.05 Hidden, P5.06 Tag people and P5.09 Tags to confirm, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(32);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000066' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'media66', 'Media Sixtysix'), ('02', 'sees66', 'Sees Sixtysix'),
             ('03', 'member66', 'Member Sixtysix'), ('04', 'mehdi66', 'Zmehdi Saadix'),
             ('05', 'saraa66', 'Zsara Mezianex'), ('06', 'sarab66', 'Zsara Haddadx')) as u (n, name, full_name);
update public.profiles set phone = '+213555660066' where id = '00000000-0000-7000-8000-000000006604';
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000006601', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000006602', 'pictures', true, false);
insert into public.workshops (id, name, published_at, audience) values
  ('00000000-0000-7000-8000-0000000066a1', 'Embedded Systems 66', now(), '{"see": {"mode": "accounts"}}'),
  ('00000000-0000-7000-8000-0000000066a2', 'Open day 66', now(), '{"see": {"mode": "anyone"}}');
insert into public.workshop_sessions (id, workshop, position, day) values
  ('00000000-0000-7000-8000-0000000066b1', '00000000-0000-7000-8000-0000000066a1', 1, '2026-12-06');
insert into public.media_albums (id, kind, workshop) values
  ('00000000-0000-7000-8000-0000000066c1', 'workshop', '00000000-0000-7000-8000-0000000066a1'),
  ('00000000-0000-7000-8000-0000000066c2', 'workshop', '00000000-0000-7000-8000-0000000066a2')
  on conflict (workshop) do update set id = excluded.id;
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000000066d' || n)::uuid, 'drive-66-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 3) n;
insert into public.media_items (id, album, session, file, kind, rating, hidden)
select ('00000000-0000-7000-8000-0000000066e' || n)::uuid, ('00000000-0000-7000-8000-0000000066' || al)::uuid,
  s::uuid, ('00000000-0000-7000-8000-0000000066d' || n)::uuid, 'picture', 'A', h
from (values (1, 'c1', '00000000-0000-7000-8000-0000000066b1', false),
             (2, 'c1', '00000000-0000-7000-8000-0000000066b1', true),
             (3, 'c2', null, false)) as v (n, al, s, h);

-- A member tags, and doesn't see who is tagged.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006603", "role": "authenticated"}';
select is(jsonb_array_length(public.find_people('zsar')), 2, 'a member finds people by a part of the name');
select is(public.find_people('5556600'), '[]'::jsonb, 'not by a part of a phone');
select is(public.find_people('0555 66 00 66') #>> '{0,name}', 'Zmehdi Saadix', 'but by a whole one');
select is(public.find_people('mehdi66@exam'), '[]'::jsonb, 'nor by a part of an email');
select is(jsonb_array_length(public.find_people('mehdi66@example.com')), 1, 'but by a whole one');
select ok(not (public.find_people('0555 66 00 66') -> 0 ? 'phone'), 'and what matched isn''t sent');
select lives_ok($$ select public.tag_person('00000000-0000-7000-8000-0000000066e1', '00000000-0000-7000-8000-000000006604') $$, 'a member tags');
select lives_ok($$ select public.tag_person('00000000-0000-7000-8000-0000000066e1', '00000000-0000-7000-8000-000000006604') $$, 'twice is quiet');
select throws_ok($$ select public.tag_person('00000000-0000-7000-8000-0000000066e2', '00000000-0000-7000-8000-000000006604') $$,
  'P0002', null, 'not on a hidden picture');
select ok(not (public.media_item('00000000-0000-7000-8000-0000000066e1') ? 'people'), 'a member doesn''t see who is on it');
select throws_ok($$ select public.untag_person('00000000-0000-7000-8000-0000000066e1', '00000000-0000-7000-8000-000000006604') $$,
  '42501', null, 'nor takes anyone off');
select throws_ok($$ select public.media_names() $$, '42501', null, 'nor confirms names');
select throws_ok($$ select public.media_hidden() $$, '42501', null, 'nor sees Hidden');
select throws_ok($$ select * from public.media_tags $$, '42501', null, 'nobody reads the table itself');

-- A guest types a name.
set local role anon;
set local request.jwt.claims = '{"role": "anon"}';
select lives_ok($$ select public.tag_name('00000000-0000-7000-8000-0000000066e3', 'Zmehdi from the robotics team') $$, 'a guest types a name');
select lives_ok($$ select public.tag_name('00000000-0000-7000-8000-0000000066e3', 'Zsara M') $$, 'and another');
select lives_ok($$ select public.tag_name('00000000-0000-7000-8000-0000000066e3', 'the guy with the blue cap') $$, 'or a description');
select throws_ok($$ select public.tag_name('00000000-0000-7000-8000-0000000066e1', 'Zsara M') $$, 'P0002', null, 'not on what they can''t see');
select throws_ok($$ select public.find_people('zsar') $$, '42501', null, 'a guest finds nobody');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006601", "role": "authenticated"}';
select is(public.media_item('00000000-0000-7000-8000-0000000066e1') #>> '{people,0,name}', 'Zmehdi Saadix', 'the media team sees who is on it');
select is(jsonb_array_length(public.media_item('00000000-0000-7000-8000-0000000066e1') -> 'people'), 1, 'once');
select is((public.media_home() ->> 'tags')::int, 3, 'three names wait');
select is((select x #>> '{guess,name}' from jsonb_array_elements(public.media_names()) x where x ->> 'typed' like 'Zmehdi%'),
  'Zmehdi Saadix', 'the only one with that name');
select is((select x #>> '{guess,name}' from jsonb_array_elements(public.media_names()) x where x ->> 'typed' = 'Zsara M'),
  'Zsara Mezianex', 'the one whose other name starts that way');
select ok((select not (x ? 'guess') from jsonb_array_elements(public.media_names()) x where x ->> 'typed' like 'the guy%'), 'no guess for a description');
select lives_ok($$ select public.settle_name((select (x ->> 'id')::uuid from jsonb_array_elements(public.media_names()) x
  where x ->> 'typed' = 'Zsara M'), '00000000-0000-7000-8000-000000006605') $$, 'confirmed');
select is(public.media_item('00000000-0000-7000-8000-0000000066e3') #>> '{people,0,name}', 'Zsara Mezianex', 'and on the picture');
select lives_ok($$ select public.settle_name((select (x ->> 'id')::uuid from jsonb_array_elements(public.media_names()) x
  where x ->> 'typed' like 'the guy%')) $$, 'dropped');
select is(jsonb_array_length(public.media_names()), 1, 'one left');
reset role;
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000006601', id from public.titles where builtin = 'app_admin' on conflict do nothing;
set local role authenticated;
select is((select r ->> 'waiting' from jsonb_array_elements(public.powers_list()) r where r ->> 'key' = 'pictures'), '1',
  'and the Powers list says so');
select lives_ok($$ select public.untag_person('00000000-0000-7000-8000-0000000066e1', '00000000-0000-7000-8000-000000006604') $$, 'taken off');
select is((select count(*)::int from jsonb_array_elements(public.media_hidden()) g
  where g ->> 'name' = 'Embedded Systems 66' and (g ->> 'n')::int = 1 and jsonb_array_length(g -> 'items') = 1), 1,
  'Hidden, by album and session');

select * from finish();
rollback;
