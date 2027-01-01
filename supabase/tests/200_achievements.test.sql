-- pgTAP tests: Achievements (P6.03 to P6.05), 1 Jan 2027.
begin;
create extension if not exists pgtap with schema extensions;
select plan(53);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000200' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'writer200'), ('02', 'member200'), ('03', 'viewer200')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000200' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000200%s", "role": "authenticated"}', n), true) $$;
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.id('01'), 'club_posts', true, true), (pg_temp.id('03'), 'club_posts', true, false);

insert into public.media_albums (id, kind, name, day) values (pg_temp.id('a0'), 'competition', 'Roboko 200', '2026-11-21');
insert into public.files (id, drive_id, name, mime, size, purpose)
select pg_temp.id(n), 'drive200' || n, n || '.jpg', 'image/jpeg', 1000, 'media' from unnest(array['f1', 'f2']) n;
insert into public.media_items (id, album, file, kind, shared_with, rating, photographer_name) values
  (pg_temp.id('b1'), pg_temp.id('a0'), pg_temp.id('f1'), 'picture', 'album', 'A', 'Nour H'),
  (pg_temp.id('b2'), pg_temp.id('a0'), pg_temp.id('f2'), 'picture', 'board', 'A', null);
create function pg_temp.seen(person uuid, item uuid) returns boolean language sql security definer as $$
  select app.sees_media(seen.person, m) from public.media_items m where m.id = seen.item $$;
create function pg_temp.entry(n text, more jsonb default '{}') returns jsonb language sql as $$
  select jsonb_build_object('id', pg_temp.id(n), 'event', 'Roboko 2026', 'audience', '{"see": {"mode": "anyone", "groups": []}}'::jsonb) || more $$;
create function pg_temp.logged(what text) returns bigint language sql security definer as $$
  select count(*) from app.audit_log l where l.subject = 'achievements' and l.action = logged.what and l.actor = pg_temp.id('01') $$;
create function pg_temp.mine() returns bigint language sql as $$
  select count(*) from jsonb_array_elements(public.achievements_home() -> 'results') x where x ->> 'id' like '%-0000000200%' $$;
grant execute on all functions in schema pg_temp to authenticated, anon, service_role;

set local role authenticated;
select pg_temp.as_who('02');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1')) $$, '42501', null, 'a member writes no result');
select pg_temp.as_who('03');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1')) $$, '42501', null, 'seeing isn''t writing');

select pg_temp.as_who('01');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1', '{"event": "  "}')) $$, '22023', null, 'the competition needs its name');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c1')) $$, 'and only that');
select is(public.achievement_page(pg_temp.id('c1')) -> 'draft', 'true'::jsonb, 'a draft first');
select is(public.achievement_page(pg_temp.id('c1')) ? 'strong', false, 'what is empty isn''t there');
select is(pg_temp.mine(), 1::bigint, 'who writes sees the draft');
select pg_temp.as_who('03');
select is(pg_temp.mine(), 1::bigint, 'who has the power to see, too');
select pg_temp.as_who('02');
select is(pg_temp.mine(), 0::bigint, 'a member doesn''t');
select throws_ok($$ select public.achievement_page(pg_temp.id('c1')) $$, 'P0002', null, 'nor by its address');

-- Everything in it
select pg_temp.as_who('01');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1', jsonb_build_object('covers', jsonb_build_array(jsonb_build_object('item', pg_temp.id('b2')))))) $$,
  '22023', null, 'a picture kept for the board isn''t shown to all');
select is(pg_temp.seen(null, pg_temp.id('b1')), false, 'a visitor doesn''t see the album''s picture');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c1', jsonb_build_object('publish', true, 'result', '1st place', 'day', '2026-11-21',
  'location', 'ENP', 'strong', '38 teams', 'about', 'Every November', 'project', 'Nour', 'repository', 'https://github.com/wameedh-club/nour',
  'covers', jsonb_build_array(jsonb_build_object('item', pg_temp.id('b1'))),
  'moments', jsonb_build_array(jsonb_build_object('item', pg_temp.id('b1'), 'caption', ' The bus ')),
  'parts', '[{"kind": "text", "title": "The story", "body": [{"k": "p", "c": [{"t": "Five weeks"}]}]}, {"kind": "fact", "label": "Teams", "value": "38"}]'::jsonb,
  'team', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02'), 'part', 'Captain'), jsonb_build_object('name', 'Lina H'))))) $$, 'published, with everything');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1', '{"parts": [{"kind": "fact", "label": "", "value": "3"}]}')) $$, '22023', null, 'a fact has a name');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1', '{"parts": [{"kind": "link", "label": "x", "value": "javascript:alert(1)"}]}')) $$, '22023', null, 'a link is a web address');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1', jsonb_build_object('files', jsonb_build_array(jsonb_build_object('file', pg_temp.id('f1')))))) $$,
  '22023', null, 'its files are those sent for it');

set local role anon;
select set_config('request.jwt.claims', '{"role": "anon"}', true);
select is(pg_temp.mine(), 1::bigint, 'a visitor sees it');
select is(public.achievement_page(pg_temp.id('c1')) #>> '{covers,0,item}', pg_temp.id('b1')::text, 'with its cover');
select is(public.achievement_page(pg_temp.id('c1')) #>> '{moments,0,caption}', 'The bus', 'a moment and its words');
select is(public.achievement_page(pg_temp.id('c1')) #>> '{moments,0,by}', 'Nour H', 'and who took it');
select is(public.achievement_page(pg_temp.id('c1')) #>> '{team,0,name}', 'member200', 'the team');
select is(public.achievement_page(pg_temp.id('c1')) #> '{team,0}' ? 'id', false, 'without opening profiles to visitors');
select is(public.achievement_page(pg_temp.id('c1')) ? 'audience', false, 'and nothing of the editor''s');
select is(pg_temp.seen(null, pg_temp.id('b1')), true, 'its picture is seen with it');
select throws_ok($$ select public.save_achievement(pg_temp.entry('c1')) $$, '42501', null, 'a visitor writes nothing');

set local role authenticated;
select pg_temp.as_who('02');
select is(public.achievement_page(pg_temp.id('c1')) #>> '{team,0,id}', pg_temp.id('02')::text, 'signed in, a profile opens');
select is(public.public_profile(pg_temp.id('02')) #>> '{results,0,event}', 'Roboko 2026', 'and the profile has the result');

-- The same competition, another year; and who sees it
select pg_temp.as_who('01');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c2', '{"event": "Roboko 2025", "result": "3rd place", "day": "2025-11-22", "publish": true,
  "audience": {"see": {"mode": "accounts", "groups": []}}}')) $$, 'last year''s');
select is(jsonb_array_length(public.achievement_page(pg_temp.id('c1')) -> 'others'), 2, 'the club''s results there, both years');
select is(public.achievements_home() #>> '{results,0,event}', 'Roboko 2026', 'the latest first');
set local role anon;
select set_config('request.jwt.claims', '{"role": "anon"}', true);
select is(pg_temp.mine(), 1::bigint, 'one for accounts isn''t a visitor''s');
select is(jsonb_array_length(public.achievement_page(pg_temp.id('c1')) -> 'others'), 1, 'nor told beside another');

-- Choosing from Media, and asking for more
set local role authenticated;
select pg_temp.as_who('02');
select throws_ok($$ select public.achievement_media_choices() $$, '42501', null, 'a member chooses nothing');
select throws_ok($$ select public.ask_achievement_pictures(pg_temp.id('c1'), 'Roboko 2026', 'Pictures', 'The podium', null) $$, '42501', null, 'nor asks');
select pg_temp.as_who('01');
select is((select jsonb_agg(x -> 'id') from jsonb_array_elements(public.achievement_media_choices() -> 'items') x where x ->> 'album' = pg_temp.id('a0')::text),
  jsonb_build_array(pg_temp.id('b1')), 'only what members see');
select is((select x ->> 'name' from jsonb_array_elements(public.achievement_media_choices() -> 'albums') x where x ->> 'id' = pg_temp.id('a0')::text), 'Roboko 200', 'its album');
select lives_ok($$ select public.ask_achievement_pictures(pg_temp.id('c1'), 'Roboko 2026', 'Pictures of Roboko 2026', 'The podium', '2027-02-12') $$, 'a ticket to the Media team');
select is(public.achievement_page(pg_temp.id('c1')) #> '{asked,mine}', 'true'::jsonb, 'and the page says so');

-- Saved again, it stays published; asked pictures
set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c2', '{"event": "Roboko 2025", "day": "2025-11-22"}')) $$, 'changed');
select is(public.achievement_page(pg_temp.id('c2')) ? 'draft', false, 'it stays published');
select lives_ok($$ select public.save_task(jsonb_build_object('title', 'Pictures', 'about', jsonb_build_object('kind', 'achievement', 'id', pg_temp.id('c1'), 'name', 'Roboko 2026'),
  'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('01'))))) $$, 'a ticket about it');
select is(public.achievement_page(pg_temp.id('c1')) #> '{asked,mine}', 'true'::jsonb, 'who writes sees that pictures were asked');
select pg_temp.as_who('02');
select is(public.achievement_page(pg_temp.id('c1')) ? 'asked', false, 'nobody else');

-- Files, the server's side
reset role;
select is(public.achievement_file_place(pg_temp.id('02'), pg_temp.id('c1')), null, 'a member sends no file');
create temp table sent as select public.achievement_file_add(pg_temp.id('01'), pg_temp.id('c1'), null,
  '{"drive_id": "drive200p", "name": "plan.pdf", "mime": "application/pdf", "size": 10}') as f;
grant select on sent to authenticated;
select is(public.achievement_file_opens(null, (select f from sent)), null, 'sent and not in it yet: nobody opens it');
select is(jsonb_array_length(public.achievement_files_unused(pg_temp.id('01'), pg_temp.id('c1'), array[(select f from sent)])), 1, 'it could go');
set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.save_achievement(pg_temp.entry('c1', jsonb_build_object('files', jsonb_build_array(jsonb_build_object('file', (select f from sent)))))) $$, 'in it');
reset role;
select is(public.achievement_file_opens(null, (select f from sent)) ->> 'file', 'drive200p', 'a visitor opens it');
select is(public.achievement_files_unused(pg_temp.id('01'), pg_temp.id('c1'), array[(select f from sent)]), '[]'::jsonb, 'and it stays');

-- Deleted
select is(public.achievement_delete(pg_temp.id('02'), pg_temp.id('c1'), true), null, 'a member deletes nothing');
select is(jsonb_array_length(public.achievement_delete(pg_temp.id('01'), pg_temp.id('c1'))), 1, 'its files first');
select public.achievement_delete(pg_temp.id('01'), pg_temp.id('c1'), true);
select is((select count(*) from public.achievements where id = pg_temp.id('c1')) + (select count(*) from public.files where drive_id = 'drive200p')
  - (select count(*) from public.media_items where id = pg_temp.id('b1')), -1::bigint, 'gone, and Media keeps its picture');
select is(pg_temp.logged('insert') || ' ' || pg_temp.logged('delete'), '2 1', 'the log has who wrote and who deleted');
select * from finish();
rollback;
