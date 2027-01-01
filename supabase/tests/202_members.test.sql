-- pgTAP tests: Members (P6.22) and the team of a title (P0.34), 1 Jan 2027.
begin;
create extension if not exists pgtap with schema extensions;
select plan(20);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000202' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Zed Head202'), ('02', 'Ali Member202'), ('03', 'Guest202'), ('04', 'Admin202'), ('05', 'Bob Media202')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000202' || n)::uuid $$;
create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000202%s", "role": "authenticated"}', n), true) $$;
create function pg_temp.title(k text) returns uuid language sql security definer as $$ select id from public.titles where builtin = k $$;
delete from public.title_holders h where h.person::text like '%-0000000202%';
insert into public.title_holders (person, title) select pg_temp.id(n), pg_temp.title(k)
  from (values ('01', 'head_of_media'), ('01', 'member'), ('02', 'member'), ('04', 'app_admin'), ('05', 'media_team'), ('05', 'member')) v (n, k);
insert into public.profile_answers (person, question, value) select pg_temp.id('02'), q.id, '"KiCad, STM32"' from public.profile_questions q where q.key = 'skills';
-- Who is in a team, of the people made here: the last two of their ids.
create function pg_temp.team(k text) returns text language sql as $$
  select string_agg(right(p ->> 'id', 2), ' ' order by n) from jsonb_array_elements(public.members_page() -> 'teams') m,
    jsonb_array_elements(m -> 'people') with ordinality x (p, n) where m ->> 'builtin' = k and p ->> 'id' like '%-0000000202%' $$;
create function pg_temp.one(n text) returns jsonb language sql as $$
  select p from jsonb_array_elements(public.members_page() -> 'people') p where p ->> 'id' = pg_temp.id(n)::text $$;
grant execute on all functions in schema pg_temp to authenticated, anon;

set local role authenticated;
select pg_temp.as_who('03');
select is(public.members_page(), null, 'an account that isn''t a member sees no members');
select is(has_function_privilege('anon', 'public.members_page()', 'execute'), false, 'nor a visitor');

select pg_temp.as_who('02');
select is(pg_temp.team('media'), '01 05', 'who leads the team is first');
select is(pg_temp.team('board'), '01', 'the board is who holds its titles');
select is(pg_temp.one('02') ->> 'skills', 'KiCad, STM32', 'what somebody says they can do');
select is(pg_temp.one('01') ->> 'builtin', 'head_of_media', 'their title, before Member');
select is(pg_temp.one('02') ->> 'builtin', 'member', 'Member when they have no other');
select is(pg_temp.one('03'), null, 'an account without a title isn''t in the list');
select is(pg_temp.one('04'), null, 'nor App admin alone');
select throws_ok($$ select public.save_title(null, 'Photographer202', false, '[]', null, null, 'media') $$, '42501', null, 'a title''s team is the app admin''s');

reset role;
update public.profile_questions set seen_by = 'admins' where key = 'skills';
set local role authenticated;
select is(pg_temp.one('02') ->> 'skills', null, 'the skills only admins see stay out');

select pg_temp.as_who('04');
select isnt(public.members_page(), null, 'the app admin sees them');
select lives_ok($$ select public.save_title(null, 'Photographer202', false, '[]', null, null, (select id::text from public.teams where builtin = 'media')) $$, 'a title in Media');
select is((select m.builtin from public.titles t join public.teams m on m.id = t.team where t.name = 'Photographer202'), 'media', 'is in Media');
select lives_ok($$ select public.save_title((select id from public.titles where name = 'Photographer202'), 'Photographer202', false, '[]', null, null) $$, 'an older app says nothing of it');
select is((select m.builtin from public.titles t join public.teams m on m.id = t.team where t.name = 'Photographer202'), 'media', 'and it stays');
select lives_ok($$ select public.save_title((select id from public.titles where name = 'Photographer202'), 'Photographer202', false, '[]', null, null, 'Design202') $$, 'a team of its own');
select is((select m.name from public.titles t join public.teams m on m.id = t.team where t.name = 'Photographer202'), 'Design202', 'is made');
select lives_ok($$ select public.save_title((select id from public.titles where name = 'Photographer202'), 'Photographer202', false, '[]', null, null, '') $$, 'taken off');
select is((select count(*) from public.teams where name = 'Design202'), 0::bigint, 'the team nobody is in goes');

select * from finish();
rollback;
