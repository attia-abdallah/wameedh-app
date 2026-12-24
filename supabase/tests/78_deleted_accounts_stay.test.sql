-- pgTAP tests: a deleted account leaves everything it did (abdallah, 23 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000078' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'gone78'), ('02', 'admin78'), ('03', 'member78')) as u (n, name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000007802', t.id from public.titles t where t.builtin = 'app_admin';
insert into public.profile_answers (person, question, value)
select '00000000-0000-7000-8000-000000007801', q.id, '"2-1234"' from public.profile_questions q where q.key = 'student_id';
insert into public.files (drive_id, name, mime, size, purpose, owner) values
  ('own78', 'me.jpg', 'image/jpeg', 5, 'profile_photo', '00000000-0000-7000-8000-000000007801'),
  ('club78', 'club.jpg', 'image/jpeg', 5, 'media', '00000000-0000-7000-8000-000000007801');

select lives_ok($$delete from auth.users where id = '00000000-0000-7000-8000-000000007801'$$, 'the login is deleted');
select is((select full_name from public.profiles where id = '00000000-0000-7000-8000-000000007801'), 'gone78', 'the profile stays');
select ok((select deleted_at is not null and closed_at is not null from public.profiles where id = '00000000-0000-7000-8000-000000007801'), 'closed for good');
select is((select count(*)::int from public.profile_answers where person = '00000000-0000-7000-8000-000000007801'), 1, 'its answers stay');
select is((select count(*)::int from public.files where owner = '00000000-0000-7000-8000-000000007801'), 2, 'what it uploaded is still theirs');
select is((select actor from app.audit_log where subject = 'profiles' and row_id = '00000000-0000-7000-8000-000000007801' order by id desc limit 1),
  '00000000-0000-7000-8000-000000007801'::uuid, 'the log says who deleted it');
select lives_ok($$insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data) values
  ('00000000-0000-7000-8000-000000007804', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'gone78@example.com', '', now(), '{"full_name": "back78"}')$$,
  'the same email can open a new account');
select is((select count(*)::int from public.profiles where id in ('00000000-0000-7000-8000-000000007801', '00000000-0000-7000-8000-000000007804')), 2, 'beside the old one');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007802", "role": "authenticated"}';
select is(public.account_closing('00000000-0000-7000-8000-000000007801') ->> 'may', 'false', 'an admin isn''t offered to open it again');
select throws_ok($$select public.reopen_account('00000000-0000-7000-8000-000000007801')$$, '42501', null, 'and can''t');
select is(public.account_closing('00000000-0000-7000-8000-000000007803') ->> 'may', 'true', 'other accounts are as before');
select lives_ok($$select public.close_account('00000000-0000-7000-8000-000000007803', '')$$, 'and can still be closed');

select * from finish();
rollback;
