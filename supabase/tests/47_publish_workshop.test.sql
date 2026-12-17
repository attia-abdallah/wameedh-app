-- pgTAP tests for publishing a workshop (P1.23, 17 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004701', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'boss47@example.com', '', now(), '{"full_name": "Boss"}'),
  ('00000000-0000-7000-8000-000000004702', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'nobody47@example.com', '', now(), '{"full_name": "Nobody"}');
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004701', id from public.titles where builtin = 'app_admin';
insert into public.workshops (id, name) values
  ('00000000-0000-7000-8000-0000000047a1', 'Systèmes Embarqués 47'),
  ('00000000-0000-7000-8000-0000000047a2', 'systemes embarques 47!'),
  ('00000000-0000-7000-8000-0000000047a3', 'الأنظمة المدمجة');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004702", "role": "authenticated"}';
select throws_ok($$ select public.publish_workshop('00000000-0000-7000-8000-0000000047a1') $$,
  '42501', null, 'someone without the power cannot publish');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004701", "role": "authenticated"}';
select is(public.publish_workshop('00000000-0000-7000-8000-0000000047a1') ->> 'slug', 'systemes-embarques-47',
  'the address comes from the name, accents dropped');
select is(public.publish_workshop('00000000-0000-7000-8000-0000000047a2') ->> 'slug', 'systemes-embarques-47-2',
  'a taken address gets a number');
select is(public.publish_workshop('00000000-0000-7000-8000-0000000047a3') ->> 'slug', 'workshop',
  'an Arabic name gets a plain address');
select ok((public.publish_workshop('00000000-0000-7000-8000-0000000047a1') ->> 'see')::int >= 2,
  'without an audience every account sees it');
select is(public.publish_workshop('00000000-0000-7000-8000-0000000047a1') ->> 'slug', 'systemes-embarques-47',
  'publishing again keeps the address');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000047a1') ->> 'published', 'true',
  'the editor says it is published');

select * from finish();
rollback;
