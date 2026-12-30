-- pgTAP tests for which answer keeps somebody from applying (P1.03, 55:2088).
begin;
create extension if not exists pgtap with schema extensions;
select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000018401', '00000000-0000-0000-0000-000000000000', 'authenticated',
        'authenticated', 'one184@example.com', '', now(), '{"full_name": "Outside 184"}');
insert into public.profile_answers (person, question, value)
select '00000000-0000-7000-8000-000000018401', q.id, v.value
  from (values ('igee_student', 'false'::jsonb), ('level', '"L1"'::jsonb)) v (key, value)
  join public.profile_questions q on q.key = v.key;
create function pg_temp.missed(groups jsonb, mode text default 'conditions') returns jsonb language sql as $$
  select app.audience_missed('00000000-0000-7000-8000-000000018401',
    jsonb_build_object('see', '{"mode": "accounts"}'::jsonb, 'apply', jsonb_build_object('mode', mode, 'groups', groups))) $$;

select is(pg_temp.missed('[[{"on": "question", "key": "igee_student", "op": "is", "value": true}]]') - 'label',
  '{"key": "igee_student", "op": "is", "want": [true], "mine": [false]}'::jsonb, 'not an IGEE student');
select is(pg_temp.missed('[[{"on": "question", "key": "level", "op": "one_of", "value": ["L2", "L3"]}]]') -> 'want', '["L2", "L3"]'::jsonb, 'what was asked for');
select ok(pg_temp.missed('[[{"on": "question", "key": "level", "op": "one_of", "value": ["L2"]}]]') ? 'options', 'with the words of its choices');
select is(pg_temp.missed('[[{"on": "question", "key": "level", "op": "is", "value": "L1"}, {"on": "question", "key": "igee_student", "op": "is", "value": true}]]') ->> 'key',
  'igee_student', 'the answer that fits is passed over');
select ok(not pg_temp.missed('[[{"on": "question", "key": "heard_from", "op": "is", "value": "A friend"}]]') ? 'mine', 'no answer yet');
select is(pg_temp.missed('[[{"on": "question", "key": "level", "op": "is", "value": "L2"}], [{"on": "question", "key": "igee_student", "op": "is", "value": true}]]'),
  null, 'joined by or: none is the one');
select is(pg_temp.missed('[[{"on": "question", "key": "level", "op": "is", "value": "L2"}, {"on": "power", "op": "edit", "value": "workshops"}]]'),
  null, 'a power is missed too: the profile wouldn''t fix it');
select is(pg_temp.missed('[]', 'members'), null, 'members only says so by itself');

insert into public.workshops (id, name, slug, published_at, closes, closes_at, audience) values
  ('00000000-0000-7000-8000-0000000184a1', 'IGEE 184', 'igee-184', now(), 'date', now() + interval '30 days',
   '{"see": {"mode": "accounts"}, "apply": {"mode": "conditions", "groups": [[{"on": "question", "key": "igee_student", "op": "is", "value": true}]]}}');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000018401", "role": "authenticated"}';
select is(public.workshop_page('igee-184') -> 'missed' ->> 'key', 'igee_student', 'the page says which');
select is(public.workshop_page('igee-184') ->> 'status', 'chosen', 'and that they can''t apply');
select * from finish();
rollback;
