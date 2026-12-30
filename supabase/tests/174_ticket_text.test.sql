-- pgTAP tests: what tickets left out (P7.02, P7.03): formatted text, an album in a reply, and
-- people found with their title.
begin;
create extension if not exists pgtap with schema extensions;

select plan(24);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000992' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Opener Zerrouk174'), ('02', 'Media Zerrouk174'), ('03', 'Plain Zerrouk174')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000992' || n)::uuid $$;
create function pg_temp.t(b text) returns uuid language sql stable security definer as $$ select id from public.titles where builtin = b $$;
insert into public.title_holders (person, title) values
  (pg_temp.id('01'), pg_temp.t('member')), (pg_temp.id('02'), pg_temp.t('member')), (pg_temp.id('02'), pg_temp.t('media_team'));
create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.id(who), 'role', 'authenticated')::text, true)
$$;
create table pg_temp.made (k text primary key, id uuid);
grant all on pg_temp.made to authenticated;
create function pg_temp.it(k text) returns uuid language sql stable as $$ select id from pg_temp.made m where m.k = it.k $$;
-- A ticket to the media person, with these more fields.
create function pg_temp.ticket(more jsonb) returns jsonb language sql stable as $$
  select jsonb_build_object('title', 'Pictures', 'shown', false, 'follow', true, 'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02')))) || more
$$;
create function pg_temp.said() returns jsonb language sql immutable as $$
  select '[{"k": "p", "c": [{"t": "The podium, "}, {"t": "today", "b": true}]}, {"k": "ol", "items": [[{"t": "The team"}], [{"t": "The run"}]]},
    {"k": "table", "rows": [[[{"t": "Who"}], [{"t": "When"}]], [[{"t": "Sara"}], []]]}, {"k": "code", "t": "ls -l"}]'::jsonb
$$;

select is(app.blocks_text(pg_temp.said()), E'The podium, today\nThe team\nThe run\nWho, When\nSara\nls -l', 'the plain words, line by line');
select is(app.blocks_text('[]'), null, 'nothing written has none');
select is(app.blocks_text('[{"k": "p", "c": []}]'), null, 'nor an empty line');

-- Formatted text.
set local role authenticated;
select pg_temp.i_am('01');
insert into pg_temp.made select 'a', public.save_task(pg_temp.ticket(jsonb_build_object('said', pg_temp.said())));
select is(public.task_page(pg_temp.it('a')) -> 'said', pg_temp.said(), 'the text is kept as it was formatted');
select ok(public.task_page(pg_temp.it('a')) ->> 'body' like 'The podium, today%', 'and its words with it');
select throws_ok(format($$ select public.save_task(pg_temp.ticket('%s')) $$, '{"said": [{"k": "picture", "file": "00000000-0000-7000-8000-000000000001"}]}'), '22023', null, 'a picture is a part, not in the text');
select throws_ok(format($$ select public.save_task(pg_temp.ticket('%s')) $$, '{"said": [{"k": "p", "c": [{"t": "x", "href": "javascript:alert(1)"}]}]}'), '22023', null, 'a link is an address');
select lives_ok(format($$ select public.save_task(pg_temp.ticket(jsonb_build_object('id', '%s', 'body', app_body))) from (select public.task_page('%s') ->> 'body' as app_body) x $$, pg_temp.it('a'), pg_temp.it('a')), 'an app that knows only plain text saves it');
select is(public.task_page(pg_temp.it('a')) -> 'said', pg_temp.said(), 'and the formatting stays while the words are the same');
select public.save_task(pg_temp.ticket(jsonb_build_object('id', pg_temp.it('a'), 'body', 'Something else')));
select is(public.task_page(pg_temp.it('a')) -> 'said', null, 'other words replace it');
select is(public.task_page(pg_temp.it('a')) ->> 'body', 'Something else', 'and are what it says');
select public.save_task(pg_temp.ticket(jsonb_build_object('id', pg_temp.it('a'), 'said', '[]'::jsonb)));
select is(public.task_page(pg_temp.it('a')) ->> 'body', null, 'emptied, it says nothing');
insert into pg_temp.made select 'b', public.save_task(pg_temp.ticket(jsonb_build_object('parts', jsonb_build_array(jsonb_build_object('id', 'p1', 'kind', 'text', 'said', pg_temp.said())))));
select is(public.task_page(pg_temp.it('b')) #> '{parts,0,said}', pg_temp.said(), 'a text part is formatted too');
select throws_ok(format($$ select public.save_task(pg_temp.ticket('%s')) $$, '{"parts": [{"id": "p1", "kind": "text", "said": [{"k": "script"}]}]}'), '22023', null, 'and checked the same');

-- An album in a reply.
reset role;
insert into public.files (id, drive_id, name, mime, size, purpose) values
  (pg_temp.id('a1'), 'z174a1', 'one.jpg', 'image/jpeg', 10, 'media'), (pg_temp.id('a2'), 'z174a2', 'two.jpg', 'image/jpeg', 10, 'media');
insert into public.media_albums (id, kind, name, day) values (pg_temp.id('b1'), 'event', 'Roboko', '2026-12-01'), (pg_temp.id('b2'), 'event', 'Kept', '2026-12-02');
insert into public.media_items (album, file, kind, shared_with, rating) values
  (pg_temp.id('b1'), pg_temp.id('a1'), 'picture', 'album', 'A'), (pg_temp.id('b2'), pg_temp.id('a2'), 'picture', 'media', 'A');
set local role authenticated;
select pg_temp.i_am('02');
select is(public.task_reply(pg_temp.it('a'), '', '{}', pg_temp.id('b1')) #>> '{entries,-1,album,name}', 'Roboko', 'a reply can be only an album');
select is(public.task_page(pg_temp.it('a')) #>> '{entries,-1,album,pictures}', '1', 'with how many pictures the reader sees');
select is(public.tasks_list() #>> '{mine,0,last,album,name}', 'Roboko', 'and it is the last thing said in the list');
select throws_ok(format($$ select public.task_reply('%s', ' ') $$, pg_temp.it('a')), '22023', null, 'still not an empty one');
select pg_temp.i_am('01');
select throws_ok(format($$ select public.task_reply('%s', 'Here', '{}', '%s') $$, pg_temp.it('a'), pg_temp.id('b2')), 'P0002', null, 'nor an album they don''t see');
select is(public.task_page(pg_temp.it('a')) #>> '{entries,-1,album,pictures}', '1', 'another sees the shared one');
reset role;
delete from public.media_items where album = pg_temp.id('b1');
delete from public.media_albums where id = pg_temp.id('b1');
set local role authenticated;
select is(public.task_page(pg_temp.it('a')) #> '{entries,-1,album}', null, 'an album that is gone leaves the reply');

-- People found.
select is((select f ->> 'builtin' from jsonb_array_elements(public.find_people('zerrouk174')) f where f ->> 'id' = pg_temp.id('02')::text), 'media_team', 'someone found has their first title');
select is((select f ? 'title' from jsonb_array_elements(public.find_people('zerrouk174')) f where f ->> 'id' = pg_temp.id('03')::text), false, 'and none without one');
select is(jsonb_array_length(public.find_people('zerrouk174')), 3, 'whoever was found before still is');
reset role;

select * from finish();
rollback;
