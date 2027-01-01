-- pgTAP tests: News (P6.23), 1 Jan 2027.
begin;
create extension if not exists pgtap with schema extensions;
select plan(27);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000203' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'writer203'), ('02', 'member203'), ('03', 'guest203')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000203' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000203%s", "role": "authenticated"}', n), true) $$;
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.id('01'), 'club_posts', true, true);
insert into public.title_holders (person, title) select pg_temp.id('02'), id from public.titles where builtin = 'member' on conflict do nothing;
create function pg_temp.entry(n text, more jsonb default '{}') returns jsonb language sql as $$
  select jsonb_build_object('id', pg_temp.id(n), 'title', 'Post ' || n, 'see', 'anyone', 'body', '[{"k": "p", "c": [{"t": "Hello"}]}]'::jsonb) || more $$;
create function pg_temp.posts() returns text language sql as $$
  select string_agg(right(x ->> 'id', 2), ' ' order by n) from jsonb_array_elements(public.news_page() -> 'posts') with ordinality w (x, n)
   where x ->> 'id' like '%-0000000203%' $$;
create function pg_temp.said(n text) returns text language sql security definer as $$
  select string_agg(e ->> 'kind', ' ' order by (e ->> 'id')::bigint) from jsonb_array_elements(app.audit_json(null)) e where e ->> 'place' = 'Post ' || n $$;
grant execute on all functions in schema pg_temp to authenticated, anon, service_role;
-- What the server records once the Drive has it.
create function pg_temp.sent(news text, mime text, file text) returns uuid language sql security definer as $$
  select public.news_file_add(pg_temp.id('01'), pg_temp.id(news), null, jsonb_build_object('drive_id', 'drive203' || file, 'name', file, 'mime', mime, 'size', 10)) $$;
create temp table f (k text primary key, id uuid);
grant all on f to authenticated, anon;
insert into f select k, pg_temp.sent(n, m, k) from (values ('top', 'c1', 'image/jpeg'), ('clip', 'c1', 'video/mp4'), ('other', 'c2', 'image/png')) v (k, n, m);

set local role authenticated;
select pg_temp.as_who('02');
select throws_ok($$ select public.save_news(pg_temp.entry('c1')) $$, '42501', null, 'a member posts nothing');
select is(public.news_page() ? 'edits', false, 'and isn''t offered to');

select pg_temp.as_who('01');
select is(public.news_page() -> 'edits', 'true', 'whoever has the club''s posts is');
select throws_ok($$ select public.save_news(pg_temp.entry('c1', '{"title": " "}')) $$, '22023', null, 'a post needs a title');
select throws_ok($$ select public.save_news(pg_temp.entry('c1', '{"see": "nobody"}')) $$, '22023', null, 'and who sees it');
select throws_ok($$ select public.save_news(pg_temp.entry('c1', jsonb_build_object('picture', (select id from f where k = 'other')))) $$, '22023', null, 'another post''s picture isn''t its own');
select throws_ok($$ select public.save_news(pg_temp.entry('c1', jsonb_build_object('picture', (select id from f where k = 'clip')))) $$, '22023', null, 'the one on top is a picture');
select lives_ok($$ select public.save_news(pg_temp.entry('c1', jsonb_build_object('picture', (select id from f where k = 'top'),
  'body', jsonb_build_array(jsonb_build_object('k', 'video', 'file', (select id from f where k = 'clip')))))) $$, 'posted with a picture and a video');
select lives_ok($$ select public.save_news(pg_temp.entry('c2', '{"see": "members"}')) $$, 'one for the members');
reset role;
update public.news set posted_at = now() - interval '2 days' where id = pg_temp.id('c1');
set local role authenticated;
select is(pg_temp.posts(), 'c2 c1', 'the latest on top');
select lives_ok($$ select public.save_news(pg_temp.entry('c1', jsonb_build_object('title', 'Post c1', 'picture', (select id from f where k = 'top')))) $$, 'changed');
select is(pg_temp.posts(), 'c2 c1', 'it keeps its day');

select pg_temp.as_who('02');
select is(pg_temp.posts(), 'c2 c1', 'a member sees both');
select pg_temp.as_who('03');
select is(pg_temp.posts(), 'c1', 'an account that isn''t a member sees what is for everyone');
set local role anon;
select set_config('request.jwt.claims', '', true);
select is(pg_temp.posts(), 'c1', 'a visitor too');
select is(jsonb_path_exists(public.news_page(), '$.posts[*].see'), false, 'who sees it is for who writes');

reset role;
select is(public.news_file_opens(null, (select id from f where k = 'top')) ->> 'mime', 'image/jpeg', 'a visitor opens its picture');
select is(public.news_file_opens(null, (select id from f where k = 'clip')), null, 'not what was taken out of it');
select isnt(public.news_file_opens(pg_temp.id('01'), (select id from f where k = 'clip')), null, 'who writes does');
select is(public.news_file_place(pg_temp.id('02'), pg_temp.id('c1')), null, 'a member sends no files');
select is(public.news_file_place(pg_temp.id('01'), pg_temp.id('c1')) ->> 'name', 'Post c1', 'they go in the post''s folder');
select is(jsonb_array_length(public.news_files_unused(pg_temp.id('01'), pg_temp.id('c1'), (select array_agg(id) from f))), 1, 'only what the post doesn''t have goes to the trash');
select is(public.news_delete(pg_temp.id('02'), pg_temp.id('c1')), null, 'a member deletes nothing');
select is(jsonb_array_length(public.news_delete(pg_temp.id('01'), pg_temp.id('c1'))), 2, 'its files go first');
select is(public.news_delete(pg_temp.id('01'), pg_temp.id('c1'), true), '[]', 'then the post');
select is((select count(*) from public.files where id in (select id from f where k in ('top', 'clip'))), 0::bigint, 'nothing of it is left');
select is(pg_temp.said('c1'), 'news_posted news_changed news_changed news_deleted', 'the log says so');

select * from finish();
rollback;
