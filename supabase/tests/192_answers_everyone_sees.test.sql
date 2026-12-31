-- pgTAP tests for the answers everyone sees on a public profile (P0.41, P0.45).
begin;
create extension if not exists pgtap with schema extensions;
select plan(8);

-- 1 the person, 2 somebody else.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000192' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '192@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 2) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000192' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.profile_questions (key, kind, label, seen_by, position) values
  ('about192', 'long_text', '{"en": "About you"}', 'everyone', 900),
  ('cv192', 'file', '{"en": "Your CV"}', 'everyone', 901),
  ('secret192', 'short_text', '{"en": "Only for admins"}', 'admins', 902);
create temp table f192 as select public.task_file_add(pg_temp.p(1), '{"drive_id": "192a", "name": "cv.pdf", "mime": "application/pdf", "size": 9}') as id;
grant select on f192 to authenticated;

set local role authenticated;
select pg_temp.me(1);
do $$ begin perform public.save_profile(jsonb_build_object('about192', 'I like robots', 'secret192', 'shh', 'level', 'L3', 'cv192', (select id from f192))); end $$;
select pg_temp.me(2);
create function pg_temp.seen() returns jsonb language sql as $$ select public.public_profile(pg_temp.p(1)) $$;
select is((select array_agg(x ->> 'key') from jsonb_array_elements(pg_temp.seen() -> 'answers') x), array['about192', 'cv192'], 'only what everyone may see, in its order');
select is(pg_temp.seen() -> 'answers' -> 0 ->> 'value', 'I like robots', 'with the answer');
select is(pg_temp.seen() ->> 'level', 'L3', 'the level is in its line, not twice');
reset role;
select ok(public.task_file_opens(pg_temp.p(2), (select id from f192)), 'its file opens for everyone');
update public.profile_questions set seen_by = 'admins' where key in ('level', 'cv192');
select ok(not public.task_file_opens(pg_temp.p(2), (select id from f192)), 'and not once it is for admins');
set local role authenticated;
select is(pg_temp.seen() ->> 'level', null, 'a level for admins isn''t shown');
select is(jsonb_array_length(pg_temp.seen() -> 'answers'), 1, 'nor the file');
reset role;
update public.profile_questions set active = false where key = 'about192';
set local role authenticated;
select is(pg_temp.seen() -> 'answers', '[]', 'a removed question shows nothing');
reset role;
select * from finish();
rollback;
