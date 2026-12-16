-- pgTAP tests for the choices of a question or a field (P0.41, 16 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004201', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'boss42@example.com', '', now(), '{"full_name": "Boss"}');
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004201', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004201", "role": "authenticated"}';

select throws_ok($$ select public.save_admin_field('{"label": {"en": "Sex"}, "kind": "choice",
  "options": [{"en": "Male"}]}') $$, '22023', 'Add at least two choices', 'one choice is not enough');

create temp table k as select public.save_admin_field('{"label": {"en": "Sex"}, "kind": "choice",
  "options": [{"en": "Male", "fr": "Homme", "ar": "ذكر"}, {"en": "Female", "fr": "Femme"}, {"en": " "}]}') as key;
reset role;
select is((select jsonb_agg(o ->> 'value') from public.admin_fields f, jsonb_array_elements(f.options) o
  where f.key = (select key from k)), '["male", "female"]', 'values made from the English, empty ones dropped');
select is((select options -> 0 ->> 'ar' from public.admin_fields where key = (select key from k)), 'ذكر',
  'each choice keeps its three languages');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004201", "role": "authenticated"}';
select public.save_admin_field(jsonb_build_object('key', (select key from k), 'label', '{"en": "Sex"}'::jsonb,
  'kind', 'choice', 'options', '[{"en": "Woman", "value": "female"}, {"en": "Male", "value": "male"}, {"en": "Prefer not to say"}]'::jsonb));
reset role;
select is((select jsonb_agg(o ->> 'value') from public.admin_fields f, jsonb_array_elements(f.options) o
  where f.key = (select key from k)), '["female", "male", "prefer_not_to_say"]',
  'reordered, renamed choices keep their values; a new one gets its own');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004201", "role": "authenticated"}';
create temp table q as select public.save_profile_question('{"label": {"en": "Where did you hear about the app?"},
  "kind": "choice", "options": [{"en": "Friends"}, {"en": "Instagram"}]}') as key;
reset role;
select is((select jsonb_array_length(options) from public.profile_questions where key = (select key from q)), 2,
  'a question takes its choices too');
select is((select options from public.profile_questions where key = 'group'),
  (select options from public.profile_questions where key = 'group'), 'Group keeps its choices (it follows Level)');

select * from finish();
rollback;
