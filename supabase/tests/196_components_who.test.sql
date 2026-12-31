-- pgTAP tests: who sees the public components (P9.11), 31 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(27);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000196' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'editor196'), ('02', 'accepted196'), ('03', 'nottold196'), ('04', 'nobody196'), ('05', 'counter196')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000019601', 'components', true, true),
  ('00000000-0000-7000-8000-000000019605', 'components', true, false);
insert into public.files (id, drive_id, thumb_drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000196f1', 'd196', 't196', 'a.jpg', 'image/jpeg', 10, 'item_photo', '00000000-0000-7000-8000-000000019601');
insert into public.item_categories (id, code, name) values ('00000000-0000-7000-8000-0000000196c1', 'A96', 'First 196');
delete from public.items;
insert into public.items (id, code, name, category, total, photo) values
  ('00000000-0000-7000-8000-0000000196a1', 'A96-001', 'Arduino 196', '00000000-0000-7000-8000-0000000196c1', 5, '00000000-0000-7000-8000-0000000196f1'),
  ('00000000-0000-7000-8000-0000000196a2', 'A96-002', 'Jetson 196', '00000000-0000-7000-8000-0000000196c1', 1, '00000000-0000-7000-8000-0000000196f1');
insert into public.workshops (id, name, published_at) values
  ('00000000-0000-7000-8000-0000000196b1', 'Robots 196', now()), ('00000000-0000-7000-8000-0000000196b2', 'Draft 196', null);
insert into public.workshop_applications (workshop, person, status, decided_at, answered_at) values
  ('00000000-0000-7000-8000-0000000196b1', '00000000-0000-7000-8000-000000019602', 'accepted', now(), now()),
  ('00000000-0000-7000-8000-0000000196b1', '00000000-0000-7000-8000-000000019603', 'accepted', now(), null);

create function pg_temp.as_who(n text) returns void language sql as $$
  select set_config('request.jwt.claims', format('{"sub": "00000000-0000-7000-8000-0000000196%s", "role": "authenticated"}', n), true) $$;
create function pg_temp.names() returns text language sql as $$
  select coalesce(string_agg(c ->> 'name', ', '), '') from jsonb_array_elements(public.public_components() -> 'components') c $$;
create function pg_temp.accepted(ids jsonb) returns jsonb language sql as $$
  select jsonb_build_object('see', jsonb_build_object('mode', 'conditions', 'groups', jsonb_build_array(jsonb_build_array(
    jsonb_build_object('on', 'workshop', 'op', 'one_of', 'value', ids)))), 'apply', '{"mode": "same", "groups": []}'::jsonb) $$;
grant execute on all functions in schema pg_temp to authenticated;

set local role authenticated;
select pg_temp.as_who('04');
select is(pg_temp.names(), 'Arduino 196, Jetson 196', 'nothing chosen: every account sees the list');
select ok(public.sees_components(), 'and has the way in');
select throws_ok($$ select public.components_who_save(null, null) $$, '42501', null, 'who sees it is for the power');

select pg_temp.as_who('05');
select throws_ok($$ select public.components_who_save(null, null) $$, '42501', null, 'to change, not only to see');

select pg_temp.as_who('01');
select is(public.audience_subjects() -> 'workshops', '[{"id": "00000000-0000-7000-8000-0000000196b1", "name": "Robots 196"}]'::jsonb,
  'a rule can be about a posted workshop, not a draft');
select throws_ok($$ select public.components_who_save(null, '{"see": {"mode": "anyone"}}') $$, '22023', null, 'not without an account');
select lives_ok($$ select public.components_who_save(null, pg_temp.accepted('["any"]')) $$, 'whoever was accepted in a workshop');
select is(public.public_components(true) #>> '{who,see,groups,0,0,on}', 'workshop', 'the managing page has the rule');
select is(pg_temp.names(), 'Arduino 196, Jetson 196', 'whoever changes it still sees it all');

select pg_temp.as_who('02');
select is(pg_temp.names(), 'Arduino 196, Jetson 196', 'accepted in one: sees it');
select ok(not (public.public_components() ? 'who'), 'without the rule');
select pg_temp.as_who('03');
select is(pg_temp.names(), '', 'accepted but not told yet: nothing, the list doesn''t say it first');
select ok(not public.sees_components(), 'nor the way in');
select pg_temp.as_who('04');
select is(pg_temp.names(), '', 'not in a workshop: nothing');
select pg_temp.as_who('05');
select is(pg_temp.names(), 'Arduino 196, Jetson 196', 'who may see how many sees it whatever the rule');

select pg_temp.as_who('01');
select lives_ok($$ select public.components_who_save('00000000-0000-7000-8000-0000000196a1', '{"see": {"mode": "accounts"}}') $$, 'one of them for every account');
select lives_ok($$ select public.components_who_save('00000000-0000-7000-8000-0000000196a2', pg_temp.accepted('["00000000-0000-7000-8000-0000000196b2"]')) $$, 'another for one workshop');
select lives_ok($$ select public.component_save('00000000-0000-7000-8000-0000000196a1', true, '', 'A note') $$, 'its note changed');
select pg_temp.as_who('04');
select is(pg_temp.names(), 'Arduino 196', 'its own rule wins over the list''s, and stays after a change');
select ok(public.sees_components(), 'one is enough for the way in');
select pg_temp.as_who('02');
select is(pg_temp.names(), 'Arduino 196', 'another workshop''s isn''t theirs');

reset role;
select isnt(public.item_photo_file('00000000-0000-7000-8000-000000019604', '00000000-0000-7000-8000-0000000196a1'), null, 'the photo of one they see');
select is(public.item_photo_file('00000000-0000-7000-8000-000000019604', '00000000-0000-7000-8000-0000000196a2'), null, 'not of one they don''t');
select is((select count(*)::int from app.audit_log where subject = 'components' and row_id = 'who'), 1, 'the list''s rule is in the audit log');
select is((select string_agg(coalesce(e ->> 'place', 'the list'), ', ' order by e ->> 'place') from jsonb_array_elements(app.audit_json(null)) e where e ->> 'kind' = 'components_who'),
  'Arduino 196, Jetson 196, the list', 'and its page says which');

set local role authenticated;
select pg_temp.as_who('01');
select lives_ok($$ select public.components_who_save('00000000-0000-7000-8000-0000000196a2', null) $$, 'like the list again');
select ok(not exists (select 1 from jsonb_array_elements(public.public_components(true) -> 'components') c
                       where c ->> 'name' = 'Jetson 196' and c ? 'who'), 'without its own rule');

select * from finish();
rollback;
