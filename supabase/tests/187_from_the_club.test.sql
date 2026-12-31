-- pgTAP tests: From the club on Edit profile (P0.19, R58), 31 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(14);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000001870' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'p187' || n || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Admin'), ('02', 'Person'), ('03', 'Other')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000187001', 'people', true, true);
update public.admin_fields set person_sees = false where key not in ('gender', 'no_posts');
update public.admin_fields set person_sees = true, person_changes = true where key = 'no_posts';
insert into public.admin_fields (key, kind, label, person_sees, person_changes, asks_reason, position) values
  ('t187_shirt', 'short_text', '{"en": "Shirt size"}', true, true, true, 900),
  ('t187_hidden', 'short_text', '{"en": "Hidden"}', false, false, false, 901),
  ('t187_empty', 'short_text', '{"en": "Empty"}', true, false, false, 902);

create function pg_temp.set(who text, key text, v text, why text default null) returns void language sql as $$
  select public.set_admin_answer(('00000000-0000-7000-8000-0000001870' || who)::uuid, key, to_jsonb(v), why);
$$;
create function pg_temp.me(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', '00000000-0000-7000-8000-0000001870' || who, 'role', 'authenticated')::text, true);
$$;
create function pg_temp.field(k text) returns jsonb language sql as $$
  select f from jsonb_array_elements(public.my_club_fields()) f where f ->> 'key' = k;
$$;

set local role authenticated;
select pg_temp.me('01');
select lives_ok($$select pg_temp.set('02', 'gender', 'female')$$, 'an admin fills in a field');
select lives_ok($$select pg_temp.set('02', 't187_shirt', 'M', 'a secret why')$$, 'and one with a reason');
select lives_ok($$select pg_temp.set('02', 't187_hidden', 'x')$$, 'and one the person doesn''t see');
select is(jsonb_array_length((select public.person_page('00000000-0000-7000-8000-000000187002') -> 'admin')) > 3, true, 'the admin''s page still has them');

select pg_temp.me('02');
select is(pg_temp.field('gender') - 'label' - 'options', '{"key": "gender", "kind": "choice", "value": "female", "changes": false}'::jsonb, 'the person sees what the club wrote');
select is(pg_temp.field('t187_shirt') ->> 'changes', 'true', 'and what they can change');
select is((select count(*)::int from jsonb_array_elements(public.my_club_fields()) f where f ->> 'key' in ('t187_hidden', 't187_empty', 'no_posts')), 0,
  'never a hidden one, an empty one, nor "Doesn''t want to appear in posts"');
select is(public.my_club_fields()::text like '%secret%', false, 'the reason stays in the log');
select is((select count(*)::int from public.admin_answers), 0, 'and can''t be read from the table either');
select lives_ok($$select pg_temp.set('02', 't187_shirt', 'L', 'bought a new one')$$, 'they change their own');
select is(pg_temp.field('t187_shirt') ->> 'value', 'L', 'and it is saved');
select throws_ok($$select pg_temp.set('02', 'gender', 'male')$$, '42501', null, 'not one that is locked');
select throws_ok($$select pg_temp.set('02', 'no_posts', 'true', 'x')$$, '42501', null, 'nor the posts one');
select throws_ok($$select pg_temp.set('03', 't187_shirt', 'S', 'x')$$, '42501', null, 'nor somebody else''s');
reset role;
select * from finish();
rollback;
