-- pgTAP tests for adding someone to a workshop's applications (P2.02, 24 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(18);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001050' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '105@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 5) n;
-- Closed already, and only for its organisers.
insert into public.workshops (id, name, slug, audience, published_at, closes, closes_at) values
  ('00000000-0000-7000-8000-0000000105a1', 'Add 105', 'add-105', '{"see": {"mode": "accounts"}, "apply": {"mode": "members"}}', now() - interval '9 days', 'date', now() - interval '1 day');
insert into public.workshop_questions (id, workshop, position, kind, label, required, flag) values
  ('00000000-0000-7000-8000-0000000105b1', '00000000-0000-7000-8000-0000000105a1', 1, 'paragraph', '{"en": "Why?"}', true, null),
  ('00000000-0000-7000-8000-0000000105b2', '00000000-0000-7000-8000-0000000105a1', 2, 'yes_no', '{"en": "At IGEE?"}', false, '{"answer": "no"}'),
  ('00000000-0000-7000-8000-0000000105b3', '00000000-0000-7000-8000-0000000105a1', 3, 'file', '{"en": "CV"}', true, null);
-- 1 decides for this workshop, 2 only looks.
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000010501', 'workshops', '00000000-0000-7000-8000-0000000105a1', true, true),
  ('00000000-0000-7000-8000-000000010502', 'workshops', '00000000-0000-7000-8000-0000000105a1', true, false);

set local role anon;
select throws_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010503')$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010502", "role": "authenticated"}';
select throws_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010503')$$, '42501', null, 'only who decides');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010501", "role": "authenticated"}';
select lives_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010503')$$, 'added without the form, after closing');
select throws_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010503')$$, '23505', null, 'once');
select throws_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-0000000105ff')$$, 'P0002', null, 'someone who has an account');
select throws_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010504', '{}')$$, '22023', null, 'the form''s required answers');
select lives_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010504',
  '{"00000000-0000-7000-8000-0000000105b1": "Asked me", "00000000-0000-7000-8000-0000000105b2": "no"}')$$, 'with the form filled in, its file left to them');

create temporary table seen as
  select x from jsonb_array_elements(public.workshop_applications_list('00000000-0000-7000-8000-0000000105a1') -> 'people') x;
select is((select x ->> 'without_form' from seen where x ->> 'name' = 'Person 3'), 'true', 'the reviewers read there is no form');
select is((select x ->> 'added_by' from seen where x ->> 'name' = 'Person 3'), 'Person 1', 'and who added them');
select ok((select not x ? 'without_form' from seen where x ->> 'name' = 'Person 4'), 'not for the filled one');
select is((select x ->> 'flagged' from seen where x ->> 'name' = 'Person 4'), 'true', 'the form''s own flag counts');
select is((select x -> 'answers' ->> '00000000-0000-7000-8000-0000000105b1' from seen where x ->> 'name' = 'Person 4'), 'Asked me', 'its answers are kept');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010503", "role": "authenticated"}';
select is(public.my_application('00000000-0000-7000-8000-0000000105a1') ->> 'status', 'sent', 'for them it is as if they applied');
select is(public.withdraw_application('00000000-0000-7000-8000-0000000105a1') ->> 'status', 'withdrawn', 'they can withdraw');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010501", "role": "authenticated"}';
select lives_ok($$select public.add_applicant('00000000-0000-7000-8000-0000000105a1', '00000000-0000-7000-8000-000000010503')$$, 'and be added again');

reset role;
select is((select count(*)::int from app.audit_log l where l.subject = 'workshop_applications' and l.actor = '00000000-0000-7000-8000-000000010501'
            and l.new ->> 'added' = 'true' and l.person = '00000000-0000-7000-8000-000000010503'), 2, 'the log says who added whom');
update public.workshops set closes_at = now() + interval '9 days', audience = '{"see": {"mode": "accounts"}}' where id = '00000000-0000-7000-8000-0000000105a1';
delete from public.workshop_questions where id = '00000000-0000-7000-8000-0000000105b3';
update public.workshop_applications set status = 'withdrawn' where person = '00000000-0000-7000-8000-000000010503';
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010503", "role": "authenticated"}';
select is(public.send_application('00000000-0000-7000-8000-0000000105a1', '{"00000000-0000-7000-8000-0000000105b1": "Myself"}') ->> 'status', 'sent', 'they apply themselves');
reset role;
select is((select a.added_by from public.workshop_applications a where a.person = '00000000-0000-7000-8000-000000010503'), null, 'then nobody added them');

select * from finish();
rollback;
