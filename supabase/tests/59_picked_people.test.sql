-- pgTAP tests for picked people in audience rules and the set list (P0.43, P1.03, 22 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005901', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one59@example.com', '', now(), '{"full_name": "Picked 59"}'),
  ('00000000-0000-7000-8000-000000005902', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two59@example.com', '', now(), '{"full_name": "Other 59"}');

select ok(app.condition_matches('00000000-0000-7000-8000-000000005901',
  '{"on": "person", "op": "one_of", "value": ["00000000-0000-7000-8000-000000005901"]}'),
  'a picked person matches');
select ok(not app.condition_matches('00000000-0000-7000-8000-000000005902',
  '{"on": "person", "op": "one_of", "value": ["00000000-0000-7000-8000-000000005901"]}'),
  'someone not picked does not');
select ok(not app.condition_ready('{"on": "person", "op": "one_of", "value": []}'),
  'nobody picked is unfinished');
select is(app.picked_only('{"see": {"mode": "accounts"}, "apply": {"mode": "conditions", "groups":
  [[{"on": "person", "op": "one_of", "value": ["a", "b"]}], [{"on": "person", "op": "one_of", "value": ["b", "c"]}]]}}'),
  3, 'a set list counts each person once');
select is(app.picked_only('{"see": {"mode": "accounts"}, "apply": {"mode": "conditions", "groups":
  [[{"on": "person", "op": "one_of", "value": ["a"]}], [{"on": "title", "op": "is", "value": "t"}]]}}'),
  null, 'with a title too it is not only a set list');

insert into public.workshops (id, name, slug, published_at, closes, closes_at, audience) values
  ('00000000-0000-7000-8000-0000000059a1', 'Set 59', 'set-59', now(), 'date', now() + interval '30 days',
   '{"see": {"mode": "accounts"}, "apply": {"mode": "conditions", "groups":
     [[{"on": "person", "op": "one_of", "value": ["00000000-0000-7000-8000-000000005901"]}]]}}');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005902", "role": "authenticated"}';
select is(public.workshop_page('set-59') ->> 'picked', '1', 'the page says how many were picked');
select is(public.workshop_page('set-59') ->> 'status', 'set', 'and that the reader is not on the list');

select * from finish();
rollback;
