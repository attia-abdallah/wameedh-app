-- pgTAP tests for power_names: every power and group names itself in three languages.
begin;
create extension if not exists pgtap with schema extensions;

select plan(4);

select is((select count(*)::int from public.powers where name ?& array['en', 'fr', 'ar']),
  (select count(*)::int from public.powers), 'every power has its name in en, fr and ar');
select is((select grp from public.powers where key = 'club_posts'), 'media', 'club page posts sit under Media, as P0.32 draws');
select throws_ok($$insert into public.powers (key, sort, grp, name) values ('x', 1, 'workshops', '{"en": "X"}')$$,
  '23514', null, 'a power without its three names is refused');

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000095', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'm@example.com', '', now(), '{"full_name": "M"}');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000095", "role": "authenticated"}';
select is((select count(*)::int from public.power_groups), 5, 'members read the group names');
reset role;

select * from finish();
rollback;
