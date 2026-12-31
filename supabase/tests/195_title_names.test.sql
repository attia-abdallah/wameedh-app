-- pgTAP tests for the title_names migration (P0.34: a title's name in three languages).
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000001' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('81', 'boss', 'Boss'), ('82', 'amina', 'Amina Belkacem')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000181', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000182", "role": "authenticated"}';
select throws_ok($$select public.save_title(null, 'Robotics team', false, '[]', 'Robotique', '')$$, '42501', null, 'a member creates none');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000181", "role": "authenticated"}';
select lives_ok($$select public.save_title(null, 'Robotics team', false, '[]', ' Équipe robotique ', '  ')$$, 'English and French are enough');
select is((select name_fr from public.titles where name = 'Robotics team'), 'Équipe robotique', 'the French name is kept, trimmed');
select is((select name_ar from public.titles where name = 'Robotics team'), null, 'an empty one is none');
select lives_ok($$select public.save_title((select id from public.titles where name = 'Robotics team'), 'Robotics team', true, '[]')$$,
  'an app not updated yet saves as before');
select is((select name_fr from public.titles where name = 'Robotics team'), 'Équipe robotique', 'and leaves the names alone');
select lives_ok($$select public.save_title((select id from public.titles where name = 'Robotics team'), 'Robotics', true, '[]', '', 'فريق الروبوتات')$$,
  'renamed in every language');
select is((select name || ',' || coalesce(name_fr, '-') || ',' || name_ar from public.titles where name = 'Robotics'),
  'Robotics,-,فريق الروبوتات', 'an emptied name is taken off');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000182", "role": "authenticated"}';
select is((select name_ar from public.titles where name = 'Robotics'), 'فريق الروبوتات', 'everyone signed in reads them');

select * from finish();
rollback;
