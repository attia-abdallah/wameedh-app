-- pgTAP tests for the application form (P1.19, 16 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004601', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'boss46@example.com', '', now(), '{"full_name": "Boss"}'),
  ('00000000-0000-7000-8000-000000004602', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'nobody46@example.com', '', now(), '{"full_name": "Nobody"}');
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004601', id from public.titles where builtin = 'app_admin';
insert into public.workshops (id, name) values ('00000000-0000-7000-8000-0000000046a1', 'Embedded Systems 46');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004601", "role": "authenticated"}';

select is(public.workshop_editor('00000000-0000-7000-8000-0000000046a1') -> 'filled' ->> 'form', 'false',
  'a new draft has no form');
select lives_ok($$ select public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', false,
  '[{"kind": "paragraph", "label": {"en": "Why do you want to join?", "fr": "Pourquoi veux-tu participer ?", "ar": "لماذا تريد الانضمام؟"}, "required": true},
    {"kind": "choice", "label": {"en": "Have you programmed a microcontroller before?"}, "required": true,
     "flag": {"answer": "yes"}, "settings": {"choices": [{"value": "yes", "en": "Yes", "fr": "Oui", "ar": "نعم"}, {"value": "no", "en": "No"}]}}]') $$, 'two questions save');
select is(jsonb_array_length(public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', false,
  public.workshop_editor('00000000-0000-7000-8000-0000000046a1') -> 'questions')), 2,
  'saving gives back the ids, in order');
select is(jsonb_array_length(public.workshop_editor('00000000-0000-7000-8000-0000000046a1') -> 'questions'), 2,
  'the editor lists them');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000046a1') -> 'filled' ->> 'form', 'true',
  'the part is filled');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000046a1') -> 'questions' -> 0 -> 'label' ->> 'ar',
  'لماذا تريد الانضمام؟', 'a question keeps its three languages');
select throws_ok($$ select public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', false,
  '[{"kind": "short", "label": {"fr": "Ton nom"}}]') $$, '22023', null, 'English is needed');
select throws_ok($$ select public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', false,
  '[{"kind": "choice", "label": {"en": "Pick"}, "settings": {"choices": [{"value": "a", "en": "Only one"}, {"value": "b", "en": " "}]}}]') $$,
  '22023', null, 'a choice question needs two choices');
select throws_ok($$ select public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', false,
  '[{"kind": "short", "label": {"en": " "}}]') $$, '22023', null, 'a question needs its words');
select lives_ok($$ select public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', true, '[]') $$,
  'no questions, one-tap apply');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004602", "role": "authenticated"}';
select throws_ok($$ select public.save_workshop_form('00000000-0000-7000-8000-0000000046a1', true, '[]') $$,
  '42501', null, 'someone without the power cannot change it');

select * from finish();
rollback;
