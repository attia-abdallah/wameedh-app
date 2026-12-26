-- pgTAP tests: who opens a file sent with an application (P2.03).
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000001620' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '162@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 6) n;
-- 1 and 2 applied, 3 made the workshop, 4 looks at this one only, 5 at another one, 6 holds nothing.
insert into public.workshops (id, name, slug, audience, published_at, created_by) values
  ('00000000-0000-7000-8000-0000000162a1', 'Files 162', 'files-162', '{"see": {"mode": "accounts"}}', now(), '00000000-0000-7000-8000-000000016203'),
  ('00000000-0000-7000-8000-0000000162a2', 'Other 162', 'other-162', '{"see": {"mode": "accounts"}}', now(), null);
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000162f1', 'one162', 'cv.pdf', 'application/pdf', 5, 'application_file', '00000000-0000-7000-8000-000000016201'),
  ('00000000-0000-7000-8000-0000000162f2', 'two162', 'left.pdf', 'application/pdf', 5, 'application_file', '00000000-0000-7000-8000-000000016201'),
  ('00000000-0000-7000-8000-0000000162f3', 'three162', 'gone.pdf', 'application/pdf', 5, 'application_file', '00000000-0000-7000-8000-000000016202'),
  ('00000000-0000-7000-8000-0000000162f4', 'four162', 'face.jpg', 'image/jpeg', 5, 'profile_photo', '00000000-0000-7000-8000-000000016201');
insert into public.workshop_applications (workshop, person, status, sent_at, answers) values
  ('00000000-0000-7000-8000-0000000162a1', '00000000-0000-7000-8000-000000016201', 'sent', now(),
   '{"q": ["00000000-0000-7000-8000-0000000162f1", "00000000-0000-7000-8000-0000000162f4"]}'),
  ('00000000-0000-7000-8000-0000000162a1', '00000000-0000-7000-8000-000000016202', 'withdrawn', now(),
   '{"q": ["00000000-0000-7000-8000-0000000162f3"]}');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000016204', 'workshops', '00000000-0000-7000-8000-0000000162a1', true, false),
  ('00000000-0000-7000-8000-000000016205', 'workshops', '00000000-0000-7000-8000-0000000162a2', true, true);

create function pg_temp.opens(n int, f text) returns boolean language sql stable as
$$ select public.application_file_opens(('00000000-0000-7000-8000-00000001620' || n)::uuid, ('00000000-0000-7000-8000-0000000162' || f)::uuid) $$;

set local role authenticated;
select throws_ok('select public.application_file_opens(null, null)', '42501', null, 'the app can''t ask as the server');
set local role service_role;
select ok(pg_temp.opens(4, 'f1'), 'who sees the applications opens their files');
select ok(pg_temp.opens(3, 'f1'), 'who made the workshop too');
select ok(pg_temp.opens(1, 'f1'), 'and who sent it');
select ok(not pg_temp.opens(5, 'f1'), 'not the organiser of another workshop');
select ok(not pg_temp.opens(6, 'f1'), 'nor anybody else');
select ok(not pg_temp.opens(2, 'f1'), 'nor another applicant');
select ok(not pg_temp.opens(4, 'f2'), 'a file no application has stays closed');
select ok(not pg_temp.opens(4, 'f3'), 'a withdrawn application''s too');
select ok(not pg_temp.opens(4, 'f4'), 'and one that isn''t an application''s file');

select * from finish();
rollback;
