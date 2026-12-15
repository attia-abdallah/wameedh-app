-- pgTAP tests for the fonts migration (P0.44 Fonts).
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000009' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'amina', 'Amina')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000901', id from public.titles where builtin = 'app_admin';
insert into public.files (id, drive_id, name, mime, size, purpose, owner)
values ('00000000-0000-7000-8000-0000000009f1', 'drive-amiri', 'Amiri-Regular.ttf', 'font/ttf', 2400000, 'font',
        '00000000-0000-7000-8000-000000000901');
insert into public.fonts (id, family, file, format, added_by)
values ('00000000-0000-7000-8000-0000000009a1', 'Amiri', '00000000-0000-7000-8000-0000000009f1', 'truetype',
        '00000000-0000-7000-8000-000000000901');

set local role anon;
select is(jsonb_array_length(public.font_settings() -> 'fonts'), 1, 'the app reads the fonts before signing in');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000902", "role": "authenticated"}';
select throws_ok($$select public.save_fonts('[]')$$, '42501', null, 'a member can''t change fonts');
select throws_ok($$select public.reset_fonts()$$, '42501', null, 'nor reset them');
select throws_ok($$select * from public.fonts$$, '42501', null, 'the fonts table is read through font_settings only');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000901", "role": "authenticated"}';
select lives_ok($$select public.save_fonts('[{"kind": "body", "script": "arabic", "font": "00000000-0000-7000-8000-0000000009a1"}]')$$,
  'the app admin picks Amiri for Arabic body text');
select is(public.font_settings() -> 'choices' -> 0 ->> 'font', '00000000-0000-7000-8000-0000000009a1', 'and everyone gets it');
select throws_ok($$select public.save_fonts('[{"kind": "body", "script": "latin", "font": "wordmark"}]')$$,
  '22023', null, 'the drawn wordmark is only for the club name');
select lives_ok($$select public.reset_fonts()$$, 'reset all');
select is(jsonb_array_length(public.font_settings() -> 'fonts'), 1, 'uploaded fonts stay after a reset');
reset role;

select * from finish();
rollback;
