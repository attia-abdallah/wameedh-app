-- pgTAP tests for the certificate designs (P4.01, P4.10).
begin;
create extension if not exists pgtap with schema extensions;
select plan(41);

-- 1 has nothing, 2 looks, 3 edits.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000109' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '109@example.com', '', now(),
       jsonb_build_object('full_name', case n when 1 then 'Abderrahmane Benmohamed-Bouzid El Mokrani' else 'Person ' || n end)
  from generate_series(1, 3) n;
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  ('00000000-0000-7000-8000-0000000109a1', 'Python 109', 'python-109', '{"see": {"mode": "accounts"}}', now(), 12),
  ('00000000-0000-7000-8000-0000000109a2', 'Other 109', 'other-109', '{"see": {"mode": "accounts"}}', now(), 12);
insert into public.person_powers (person, power, event, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000010902', 'certificate_designs', null, true, false),
  ('00000000-0000-7000-8000-000000010903', 'certificate_designs', null, true, true);

create temp table made (k text primary key, id uuid);
grant all on made to service_role, authenticated;
create function pg_temp.id(which text) returns uuid language sql as $$ select id from made where k = which $$;
create function pg_temp.zones(extra jsonb) returns jsonb language sql as $$
  select jsonb_build_object('zones', jsonb_build_array(jsonb_build_object('id', 'z1', 'kind', 'name', 'x', 64, 'y', 194, 'w', 440, 'h', 106,
    'font', 'plex_sans', 'weight', 600, 'size', 44, 'colour', '#F4F4EF', 'align', 'start', 'long', 'both', 'leading', 110, 'smallest', 32) || extra)) $$;

select ok(app.is_certificate_layout('{"zones": []}'), 'no zone yet');
select ok(app.is_certificate_layout(pg_temp.zones('{}')), 'a name field');
select ok(not app.is_certificate_layout(pg_temp.zones('{"x": "21"}')), 'a place is a number');
select ok(not app.is_certificate_layout(pg_temp.zones('{"size": 4000}')), 'a size has an end');
select ok(not app.is_certificate_layout(pg_temp.zones('{"colour": "red"}')), 'a colour is #RRGGBB');
select ok(not app.is_certificate_layout(pg_temp.zones('{"font": "../etc"}')), 'a font is one of ours');
select ok(not app.is_certificate_layout(pg_temp.zones('{"kind": "image"}')), 'an image zone has its picture');
select ok(not app.is_certificate_layout(pg_temp.zones('{"kind": "text"}')), 'a text zone has its words');
select ok(app.is_certificate_layout(pg_temp.zones('{"kind": "text", "runs": [{"text": "took part in "}, {"text": "{workshop}", "bold": true, "size": 18, "spacing": 0}]}')), 'words of different looks');
select ok(not app.is_certificate_layout(pg_temp.zones('{"kind": "text", "runs": [{"text": "x", "size": "big"}]}')), 'and nothing else in them');
select ok(not app.is_certificate_layout((select jsonb_build_object('zones', (pg_temp.zones('{}') -> 'zones') || (pg_temp.zones('{"id": "z2"}') -> 'zones')))), 'one name on a certificate');
select ok(not app.is_certificate_layout('[]') and not app.is_certificate_layout(null), 'nor anything that is no layout');

set local role anon;
select throws_ok($$select public.certificate_designs()$$, '42501', null, 'signed in only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010901", "role": "authenticated"}';
select throws_ok($$select public.certificate_designs()$$, '42501', null, 'not without the power');
select throws_ok($$select public.certificate_editor('00000000-0000-7000-8000-0000000109a1')$$, '42501', null, 'nor the editor');
select throws_ok($$select public.certificate_design_add('00000000-0000-7000-8000-000000010903', 'x', '{}')$$, '42501', null, 'only the server adds a file');
select throws_ok($$select 1 from public.certificate_designs$$, '42501', null, 'the table is closed');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010902", "role": "authenticated"}';
select is(public.certificate_editor('00000000-0000-7000-8000-0000000109a1') -> 'design', null, 'a workshop starts with the standard one');
select is(public.certificate_editor('00000000-0000-7000-8000-0000000109a1') ->> 'may_edit', 'false', 'looking isn''t editing');
select is(public.certificate_editor('00000000-0000-7000-8000-0000000109a1') ->> 'longest', 'Abderrahmane Benmohamed-Bouzid El Mokrani', 'the longest name to make room for');
select is(public.certificate_editor('00000000-0000-7000-8000-0000000109a1') ->> 'president', null, 'no president yet');
reset role;
insert into public.title_holders (person, title) select '00000000-0000-7000-8000-000000010903', id from public.titles where builtin = 'president';
set local role authenticated;
select is(public.certificate_editor('00000000-0000-7000-8000-0000000109a1') ->> 'president', 'Person 3', 'the club''s president, for a zone that names them');
select throws_ok($$select public.certificate_editor('00000000-0000-7000-8000-0000000109af')$$, 'P0002', null, 'no such workshop');

set local role service_role;
select is(public.certificate_design_add('00000000-0000-7000-8000-000000010902', 'x', '{"drive_id": "d0", "name": "a.pdf", "mime": "application/pdf", "size": 5, "width": 3508, "height": 2480}'), null, 'who only looks uploads nothing');
insert into made select 'design', (public.certificate_design_add('00000000-0000-7000-8000-000000010903', 'Python 109',
  '{"drive_id": "d1", "thumb": "t1", "name": "python.pdf", "mime": "application/pdf", "size": 2400000, "width": 3508, "height": 2480}',
  '00000000-0000-7000-8000-0000000109a1') ->> 'design')::uuid;
select isnt(pg_temp.id('design'), null, 'a design is recorded');
insert into made select 'font', (public.certificate_font_add('00000000-0000-7000-8000-000000010903', 'Amiri', 400, false,
  '{"drive_id": "f1", "name": "Amiri-Regular.ttf", "mime": "font/ttf", "size": 9}') ->> 'font')::uuid;
select is(public.certificate_font_add('00000000-0000-7000-8000-000000010903', 'Amiri', 400, false,
  '{"drive_id": "f2", "name": "Amiri-Regular.ttf", "mime": "font/ttf", "size": 9}'),
  jsonb_build_object('font', pg_temp.id('font'), 'old', '["f1"]'::jsonb), 'the same style again replaces the file, not the font');
insert into made select 'image', public.certificate_image_add('00000000-0000-7000-8000-000000010903',
  '{"drive_id": "i1", "thumb": "i1t", "name": "logo.png", "mime": "image/png", "size": 9}');
select is(public.certificate_part('00000000-0000-7000-8000-000000010902', 'font', pg_temp.id('font')) ->> 'file', 'f2', 'who looks gets a font');
select is(public.certificate_part('00000000-0000-7000-8000-000000010901', 'design', pg_temp.id('design')), null, 'who has no power gets no file');
select is(public.certificate_part('00000000-0000-7000-8000-000000010903', 'image', null), null, 'nothing for nothing');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010903", "role": "authenticated"}';
select is(public.certificate_editor('00000000-0000-7000-8000-0000000109a1') #>> '{design,by}', 'Person 3', 'the workshop has it at once');
select is(public.certificate_designs() #> '{designs,0,used_by}', '["Python 109"]'::jsonb, 'and the list says who uses it');
select lives_ok($$select public.save_certificate_design(pg_temp.id('design'), ' Python, dark ', pg_temp.zones(jsonb_build_object('font', pg_temp.id('font'))))$$, 'the zones are saved');
select is(public.certificate_editor(null, pg_temp.id('design')) #>> '{design,name}', 'Python, dark', 'under its own name');
select throws_ok($$select public.save_certificate_design(pg_temp.id('design'), 'x', pg_temp.zones('{"font": "00000000-0000-7000-8000-0000000109ff"}'))$$, '22023', null, 'not with a font that is gone');
select throws_ok($$select public.save_certificate_design(pg_temp.id('design'), 'x', '{"zones": 3}')$$, '22023', null, 'nor zones that can''t be drawn');
select lives_ok($$select public.choose_certificate_design('00000000-0000-7000-8000-0000000109a2', pg_temp.id('design'))$$, 'another workshop uses it too');
select lives_ok($$select public.choose_certificate_design('00000000-0000-7000-8000-0000000109a1')$$, 'and the first goes back to the standard one');
select is(public.certificate_designs() #> '{designs,0,used_by}', '["Other 109"]'::jsonb, 'the list follows');

set local role service_role;
select is(public.certificate_design_add('00000000-0000-7000-8000-000000010903', '', 
  '{"drive_id": "d2", "thumb": "t2", "name": "new.png", "mime": "image/png", "size": 7, "width": 1920, "height": 1080, "fitted": true}', null, pg_temp.id('design')) -> 'old',
  '["d1", "t1"]'::jsonb, 'Replace answers the files that go');
set local role authenticated;
select is(jsonb_array_length(public.certificate_editor(null, pg_temp.id('design')) #> '{design,layout,zones}'), 1, 'and keeps the zones');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010902", "role": "authenticated"}';
select throws_ok($$select public.choose_certificate_design('00000000-0000-7000-8000-0000000109a2')$$, '42501', null, 'who looks chooses nothing');
select * from finish();
rollback;
