-- pgTAP tests: About Wameedh and the first-year guide (P6.02, P6.17), 1 Jan 2027.
begin;
create extension if not exists pgtap with schema extensions;
select plan(31);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000199' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'writer199'), ('02', 'member199'), ('03', 'viewer199')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000199' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000199%s", "role": "authenticated"}', n), true) $$;
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.id('01'), 'club_pages', true, true), (pg_temp.id('03'), 'club_pages', true, false);
insert into public.titles (name, name_fr, on_board, sort) values ('Lamp keeper 199', 'Gardien 199', true, 1), ('Helper 199', null, false, 2);
insert into public.title_holders (person, title) select pg_temp.id('02'), t.id from public.titles t where t.name in ('Lamp keeper 199', 'Helper 199');
insert into public.title_holders (person, title, event) select pg_temp.id('03'), t.id, pg_temp.id('ee') from public.titles t where t.name = 'Lamp keeper 199';

insert into public.media_albums (id, kind, name, day) values (pg_temp.id('a0'), 'trip', 'Open day 199', '2026-11-20');
insert into public.files (id, drive_id, name, mime, size, purpose)
select pg_temp.id(n), 'drive199' || n, n || '.jpg', 'image/jpeg', 1000, 'media' from unnest(array['f1', 'f2', 'f3']) n;
insert into public.media_items (id, album, file, kind, shared_with, rating) values
  (pg_temp.id('b1'), pg_temp.id('a0'), pg_temp.id('f1'), 'picture', 'album', 'A'),
  (pg_temp.id('b2'), pg_temp.id('a0'), pg_temp.id('f2'), 'picture', 'album', 'A'),
  (pg_temp.id('b3'), pg_temp.id('a0'), pg_temp.id('f3'), 'picture', 'board', 'A');
create function pg_temp.seen(person uuid, item uuid) returns boolean language sql security definer as $$
  select app.sees_media(seen.person, m) from public.media_items m where m.id = seen.item $$;
create function pg_temp.logged(what text) returns bigint language sql security definer as $$
  select count(*) from app.audit_log l where l.subject = what and l.actor = pg_temp.id('01') $$;
create function pg_temp.board(field text) returns text language sql as $$
  select string_agg(x ->> board.field, ', ') from jsonb_array_elements(public.about_page() -> 'board') x where x ->> 'name' like '%199' $$;
grant execute on all functions in schema pg_temp to authenticated, anon;

-- Before anything is written
set local role anon;
select set_config('request.jwt.claims', '{"role": "anon"}', true);
select is(public.about_page() -> 'text', '{}'::jsonb, 'a visitor opens About, with the app''s own text');
select is(public.about_page() -> 'edits', 'false'::jsonb, 'and doesn''t write it');
select is(pg_temp.board('name'), 'member199', 'the board: who has a title shown on it, for the whole club');
select is(pg_temp.board('fr'), 'Gardien 199', 'with the title''s French name');
select is(public.club_guide() -> 'parts', '{"what": {}, "why": {}, "when": {}, "videos": {}}'::jsonb, 'and the guide');
select throws_ok($$ select public.save_club_text('about', 'en', null, '[]') $$, '42501', null, 'a visitor writes nothing');

set local role authenticated;
select pg_temp.as_who('02');
select is(public.club_guide() -> 'edits', 'false'::jsonb, 'a member reads it');
select throws_ok($$ select public.save_club_text('what', 'en', 'A club', '[]') $$, '42501', null, 'and doesn''t write');
select throws_ok($$ select public.save_about_pictures('{}') $$, '42501', null, 'nor chooses pictures');
select pg_temp.as_who('03');
select throws_ok($$ select public.save_club_text('what', 'en', 'A club', '[]') $$, '42501', null, 'seeing isn''t writing');

-- Writing
select pg_temp.as_who('01');
select is(public.club_guide() -> 'edits', 'true'::jsonb, 'who has the club''s pages writes');
select lives_ok($$ select public.save_club_text('when', 'fr', ' Quand rejoindre ', '[{"k": "p", "c": [{"t": "En octobre"}]}]') $$, 'a part in French');
select is(public.club_guide() #>> '{parts,when,fr,title}', 'Quand rejoindre', 'its title without the blanks');
select ok(public.club_guide() #> '{parts,when,en}' is null, 'the other languages stay the app''s');
select lives_ok($$ select public.save_club_text('videos', 'en', 'Videos', '[{"k": "clip", "at": "youtube", "id": "dQw4w9WgXcQ", "name": "Two minutes"}]') $$, 'a video by its address');
select is(public.club_guide() #>> '{parts,videos,en,body,0,id}', 'dQw4w9WgXcQ', 'is in the text');
select throws_ok($$ select public.save_club_text('videos', 'en', 'Videos', '[{"k": "clip", "at": "instagram", "id": "C9xabcdef"}]') $$, '22023', null, 'from YouTube or Drive only');
select throws_ok($$ select public.save_club_text('videos', 'en', 'Videos', '[{"k": "clip", "at": "youtube", "id": "x\"onload=1"}]') $$, '22023', null, 'and a real id');
select throws_ok($$ select public.save_club_text('what', 'en', ' ', '[]') $$, '22023', null, 'a part has a title');
select lives_ok($$ select public.save_club_text('about', 'en', null, '[{"k": "p", "c": [{"t": "We build things"}]}]') $$, 'About has none');
select lives_ok($$ select public.save_club_text('about', 'en', null, '[{"k": "p", "c": [{"t": "We build things"}]}]') $$, 'the same again');
select is(pg_temp.logged('club_texts'), 3::bigint, 'each change is in the audit log, and nothing for no change');

-- Pictures
select throws_ok($$ select public.save_about_pictures(array[pg_temp.id('b3')]) $$, '22023', null, 'one for the board isn''t for everyone');
select lives_ok($$ select public.save_about_pictures(array[pg_temp.id('b2'), pg_temp.id('b1')]) $$, 'two shared with members');
select is(public.about_page() -> 'pictures', jsonb_build_array(pg_temp.id('b2'), pg_temp.id('b1')), 'in their order');
select ok(pg_temp.seen(null, pg_temp.id('b1')), 'a visitor sees them now');
select ok(not pg_temp.seen(null, pg_temp.id('b3')), 'and not the others');
reset role;
update public.media_items set hidden = true where id = pg_temp.id('b1');
set local role anon;
select set_config('request.jwt.claims', '{"role": "anon"}', true);
select is(public.about_page() -> 'pictures', jsonb_build_array(pg_temp.id('b2')), 'one hidden in Media leaves About');
select ok(not pg_temp.seen(null, pg_temp.id('b1')), 'and nobody else sees it');
set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.save_about_pictures('{}') $$, 'none at all');
select is(public.about_page() -> 'pictures', '[]'::jsonb, 'and About has none');

select * from finish();
rollback;
