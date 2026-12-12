-- pgTAP tests for the app_admin migration: the club account is the app admin.
begin;
create extension if not exists pgtap with schema extensions;

select plan(2);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000000071', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'WameedhApp@gmail.com', '', now(), '{"full_name": "Wameedh"}'),
  ('00000000-0000-7000-8000-000000000072', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
   'someone@example.com', '', now(), '{"full_name": "Someone"}');

select ok(app.is_app_admin('00000000-0000-7000-8000-000000000071'), 'the club account is the app admin as soon as it exists');
select ok(not app.is_app_admin('00000000-0000-7000-8000-000000000072'), 'nobody else is');

select * from finish();
rollback;
