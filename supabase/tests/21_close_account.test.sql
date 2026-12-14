-- pgTAP tests for the close_account migration (P0.31b Close the account).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000003' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'rayan', 'Rayan Boudiaf'), ('03', 'rayanb', 'Rayan B'),
             ('04', 'pres', 'Yacine Ouali')) as u (n, name, full_name);
update public.profiles set username = 'rayan2005' where id = '00000000-0000-7000-8000-000000000302';
update public.profiles set username = 'rayan.b' where id = '00000000-0000-7000-8000-000000000303';

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000301', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000304', id from public.titles where builtin = 'president';
-- Rayan's two accounts hold the same student ID.
insert into public.profile_answers (person, question, value)
select p, q.id, to_jsonb('202431211504'::text)
from public.profile_questions q,
  unnest(array['00000000-0000-7000-8000-000000000302', '00000000-0000-7000-8000-000000000303']::uuid[]) p
where q.key = 'student_id';

-- The president suspends, but only the app admin closes.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000304", "role": "authenticated"}';
select throws_ok($$select public.close_account('00000000-0000-7000-8000-000000000302', 'x')$$,
  '42501', null, 'the president cannot close an account');
select is(public.account_closing('00000000-0000-7000-8000-000000000302'), '{"may": false}'::jsonb, 'nor sees what closing says');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000301", "role": "authenticated"}';
select is(public.account_closing('00000000-0000-7000-8000-000000000302') ->> 'other', 'rayan.b', 'the other account is named');
select throws_ok($$select public.close_account('00000000-0000-7000-8000-000000000301', 'x')$$,
  '42501', null, 'the app admin cannot close their own');
select lives_ok($$select public.close_account('00000000-0000-7000-8000-000000000302', 'Second account, same student ID')$$,
  'the app admin closes it');
select is(public.account_closing('00000000-0000-7000-8000-000000000302') ->> 'reason', 'Second account, same student ID',
  'the reason is kept');
reset role;
select ok((select banned_until > now() from auth.users where id = '00000000-0000-7000-8000-000000000302'), 'it cannot sign in');
select ok((select closed_at is null from public.profiles where id = '00000000-0000-7000-8000-000000000303'),
  'the other account is not touched');
set local role authenticated;
select lives_ok($$select public.reopen_account('00000000-0000-7000-8000-000000000302')$$, 'opened again');
reset role;
select ok((select banned_until is null from auth.users where id = '00000000-0000-7000-8000-000000000302')
  and (select closed_at is null from public.profiles where id = '00000000-0000-7000-8000-000000000302'), 'it can sign in again');

select * from finish();
rollback;
