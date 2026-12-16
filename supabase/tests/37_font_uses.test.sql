-- pgTAP tests for the font_uses migration (P0.44, upload a font file).
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000037' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss37', 'Boss'), ('02', 'amina37', 'Amina')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003701', id from public.titles where builtin = 'app_admin';
insert into public.files (id, drive_id, name, mime, size, purpose, owner)
values ('00000000-0000-7000-8000-0000000037f1', 'drive-amiri-37', 'Amiri-Regular.ttf', 'font/ttf', 2400000, 'font',
        '00000000-0000-7000-8000-000000003701');
insert into public.fonts (id, family, file, format, added_by)
values ('00000000-0000-7000-8000-0000000037a1', 'Amiri', '00000000-0000-7000-8000-0000000037f1', 'truetype',
        '00000000-0000-7000-8000-000000003701');

select is(public.font_settings() -> 'fonts' -> 0 -> 'kinds', '["club_name", "large_titles", "headings", "body", "buttons", "labels", "codes"]'::jsonb,
  'until its uses are set, a new font is offered for every kind of text');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003702", "role": "authenticated"}';
select throws_ok($$select public.set_font_uses('00000000-0000-7000-8000-0000000037a1', '{arabic}', '{body}')$$,
  '42501', null, 'a member can''t set a font''s uses');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003701", "role": "authenticated"}';
select throws_ok($$select public.set_font_uses('00000000-0000-7000-8000-0000000037a1', '{}', '{body}')$$,
  '22023', null, 'at least one language');
select throws_ok($$select public.set_font_uses('00000000-0000-7000-8000-0000000037a1', '{arabic}', '{}')$$,
  '22023', null, 'and one kind of text');
select lives_ok($$select public.set_font_uses('00000000-0000-7000-8000-0000000037a1', '{arabic}', '{headings,body}')$$,
  'the app admin ticks Arabic, headings and body text');
select is(public.font_settings() -> 'fonts' -> 0 -> 'scripts', '["arabic"]'::jsonb, 'everyone sees its languages');
select throws_ok($$select public.save_fonts('[{"kind": "body", "script": "latin", "font": "00000000-0000-7000-8000-0000000037a1"}]')$$,
  '22023', null, 'it can''t be applied to Latin text');
select lives_ok($$select public.save_fonts('[{"kind": "body", "script": "arabic", "font": "00000000-0000-7000-8000-0000000037a1"}]')$$,
  'it can for Arabic body text');
reset role;

select * from finish();
rollback;
