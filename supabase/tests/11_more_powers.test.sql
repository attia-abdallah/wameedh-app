-- pgTAP tests for more_powers: the app admin holds the new powers too.
begin;
create extension if not exists pgtap with schema extensions;

select plan(3);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000000091', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'wameedhapp@gmail.com', '', now(), '{"full_name": "Wameedh"}');

select ok((select bool_and(app.holds('00000000-0000-7000-8000-000000000091', key, true, null)) from public.powers),
  'the app admin holds every power, edit included');
select is((select grp from public.powers where key = 'change_email'), 'people', 'changing an email sits under People');
select ok(not app.holds('00000000-0000-7000-8000-000000000081', 'certificates', false, null),
  'someone without it does not hold it');

select * from finish();
rollback;
