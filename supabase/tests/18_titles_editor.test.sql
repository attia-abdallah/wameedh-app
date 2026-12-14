-- pgTAP tests for the titles_editor migration (P0.34 Titles).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000001' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('81', 'boss', 'Boss'), ('82', 'amina', 'Amina Belkacem'), ('83', 'yacine', 'Yacine Ouali')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000181', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000182', id from public.titles where builtin = 'media_team';
-- Yacine gives titles but titles themselves are the app admin's.
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000183', 'titles', true, true);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000183", "role": "authenticated"}';
select throws_ok($$select public.titles_overview()$$, '42501', null, 'a delegate does not edit titles');
select throws_ok($$select public.save_title(null, 'Robotics team', false, '[]')$$, '42501', null, 'nor creates one');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000181", "role": "authenticated"}';
select ok(not (public.titles_overview()::text like '%"app_admin"%'), 'App admin is not listed');
select is((select (r ->> 'holder') from jsonb_array_elements(public.titles_overview()) r where r ->> 'builtin' = 'media_team'),
  'Amina Belkacem', 'one holder is named');
select throws_ok($$select public.save_title(null, '  ', false, '[]')$$, '22023', null, 'a title needs a name');
select lives_ok($$select public.save_title(null, 'Robotics team', true,
    '[{"key": "inventory", "view": true, "edit": false}, {"key": "points", "view": false, "edit": false}]')$$,
  'the admin creates a title with its powers');
select is((select count(*)::int from public.title_powers tp join public.titles t on t.id = tp.title
           where t.name = 'Robotics team'), 1, 'only ticked powers are kept');
select is((select (public.save_title((select id from public.titles where builtin = 'media_team'), 'Media team', false,
    '[{"key": "pictures", "view": true, "edit": true}]') ->> 'holders')::int), 1, 'saving says how many hold it');
select throws_ok($$select public.delete_title((select id from public.titles where builtin = 'member'))$$,
  '42501', null, 'Member is never deleted');
select lives_ok($$select public.delete_title((select id from public.titles where name = 'Robotics team'))$$,
  'a custom title is deleted');
reset role;

select * from finish();
rollback;
