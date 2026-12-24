-- pgTAP tests: the contacts book (P7.04, R117, R118).
begin;
create extension if not exists pgtap with schema extensions;

select plan(32);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000090' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'admin90'), ('02', 'sponsor90'), ('03', 'relations90'), ('04', 'writer90'),
             ('05', 'shared90'), ('06', 'nobody90'), ('07', 'viewer90'), ('08', 'learning90')) as u (n, name);
insert into public.titles (id, name) values ('00000000-0000-7000-8000-0000000090f1', 'Writers 90');
insert into public.title_holders (person, title)
select ('00000000-0000-7000-8000-0000000090' || x.n)::uuid, t.id
from (values ('01', 'app_admin'), ('02', 'sponsoring'), ('03', 'external_relations'), ('08', 'learning')) as x (n, b)
join public.titles t on t.builtin = x.b;
insert into public.title_holders (person, title) values
  ('00000000-0000-7000-8000-000000009004', '00000000-0000-7000-8000-0000000090f1');
insert into public.contact_group_titles ("group", title, can_write)
select g.id, '00000000-0000-7000-8000-0000000090f1', true from public.contact_groups g where g.builtin = 'sponsoring';
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009007', 'contacts', true, false);

insert into public.contact_entries (id, kind, name, organisation, role, phone, added_by) values
  ('00000000-0000-7000-8000-0000000090a1', 'organisation', 'Brandt 90', null, null, null, '00000000-0000-7000-8000-000000009002'),
  ('00000000-0000-7000-8000-0000000090a2', 'person', 'Samir 90', '00000000-0000-7000-8000-0000000090a1', 'Partnerships', '0661 23 45 67', '00000000-0000-7000-8000-000000009004'),
  ('00000000-0000-7000-8000-0000000090a3', 'person', 'Lina 90', null, null, null, '00000000-0000-7000-8000-000000009003'),
  ('00000000-0000-7000-8000-0000000090a4', 'person', 'Nadia 90', null, null, null, '00000000-0000-7000-8000-000000009003');
insert into public.contact_entry_groups (entry, "group")
select x.e::uuid, g.id from (values
  ('00000000-0000-7000-8000-0000000090a1', 'sponsoring'), ('00000000-0000-7000-8000-0000000090a2', 'sponsoring'),
  ('00000000-0000-7000-8000-0000000090a3', 'external_relations'), ('00000000-0000-7000-8000-0000000090a4', 'speakers')) as x (e, b)
join public.contact_groups g on g.builtin = x.b;
insert into public.contact_years (entry, year, what) values
  ('00000000-0000-7000-8000-0000000090a1', 2025, '40 000 DA'), ('00000000-0000-7000-8000-0000000090a1', 2026, 'Sensors');
insert into public.contact_notes (entry, author, body) values
  ('00000000-0000-7000-8000-0000000090a2', '00000000-0000-7000-8000-000000009002', 'Wants a visit first.');
insert into public.contact_shares (entry, person, shared_by) values
  ('00000000-0000-7000-8000-0000000090a2', '00000000-0000-7000-8000-000000009005', '00000000-0000-7000-8000-000000009004');

set local role authenticated;

-- A title reads its own group and not the other's.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009002", "role": "authenticated"}';
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].name'), '["Samir 90", "Brandt 90"]'::jsonb,
  'Sponsoring reads its group');
select is(public.contacts_book() -> 'limited', 'false'::jsonb, 'and isn''t limited to what they added');
select ok(not public.contacts_book() ? 'manage', 'groups are not theirs to manage');
select is(jsonb_path_query_first(public.contacts_book(), '$.entries[*] ? (@.name == "Samir 90").organisation_name') #>> '{}', 'Brandt 90', 'a person comes with where they work');
select is(jsonb_path_query_first(public.contacts_book(), '$.entries[*] ? (@.name == "Brandt 90").years[0].year')::int, 2026, 'the latest year first');
select is(jsonb_path_query_first(public.contacts_book(), '$.entries[*] ? (@.name == "Samir 90").notes[0].by') #>> '{}', 'sponsor90', 'a note says who wrote it');
select is(jsonb_path_query_first(public.contacts_book(), '$.groups[*] ? (@.builtin == "speakers").write'), 'true'::jsonb, 'whoever writes contacts writes in Speakers');
select is(public.my_powers() -> 'contacts', 'true'::jsonb, 'Contacts shows for them');
select is(public.my_powers() #> '{powers,contacts,view}', 'false'::jsonb, 'without the club-wide power');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009003", "role": "authenticated"}';
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].name'), '["Nadia 90", "Lina 90"]'::jsonb, 'External relations reads its group and what they added themselves');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009008", "role": "authenticated"}';
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].name'), '["Nadia 90"]'::jsonb, 'the Learning department reads Speakers');
select is(jsonb_path_query_first(public.contacts_book(), '$.groups[*] ? (@.builtin == "speakers").write'), 'false'::jsonb, 'and doesn''t write there');

-- Writing without reading.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009004", "role": "authenticated"}';
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].name'), '["Samir 90"]'::jsonb, 'a writer sees what they added');
select is(public.contacts_book() -> 'limited', 'true'::jsonb, 'and is told so');
select ok(not public.contacts_book() #> '{entries,0}' ? 'organisation'
  and public.contacts_book() #>> '{entries,0,organisation_name}' = 'Brandt 90', 'the organisation is named, not opened');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009005", "role": "authenticated"}';
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].name'), '["Samir 90"]'::jsonb, 'one shared with them is there');
select is(public.my_powers() -> 'contacts', 'true'::jsonb, 'and Contacts shows');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009007", "role": "authenticated"}';
select is(jsonb_array_length(public.contacts_book() -> 'entries'), 4, 'the club-wide power reads every group');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009006", "role": "authenticated"}';
select throws_ok('select public.contacts_book()', '42501', null, 'nobody else opens it');
select is(public.my_powers() -> 'contacts', 'false'::jsonb, 'nor sees it');
select throws_ok('select * from public.contact_entries', '42501', null, 'the table itself is closed');

-- Groups are the app admin's.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009002", "role": "authenticated"}';
select throws_ok($$ select public.save_contact_group(null, 'Mine 90', '{}', '{}') $$, '42501', null, 'only the app admin makes a group');
select throws_ok($$ select public.delete_contact_group(null) $$, '42501', null, 'or deletes one');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009001", "role": "authenticated"}';
select is(jsonb_array_length(public.contacts_book() -> 'entries'), 4, 'the app admin reads everything');
select is(jsonb_array_length(public.contacts_book() #> '{manage,groups}'), 4, 'and manages the four groups');
select throws_ok($$ select public.save_contact_group(null, '  ', '{}', '{}') $$, '22023', null, 'a group needs a name');
select throws_ok($$ select public.save_contact_group(null, ' sponsoring ', '{}', '{}') $$, '23505', null, 'of its own');
select throws_ok($$ select public.save_contact_group('00000000-0000-7000-8000-0000000090ff', 'Gone', '{}', '{}') $$, 'P0002', null, 'one that is gone isn''t saved');
select lives_ok($$ select public.save_contact_group(null, 'Alumni 90', array['00000000-0000-7000-8000-0000000090f1']::uuid[], '{}') $$, 'a group with who reads it');
select is(jsonb_path_query_first(public.contacts_book(), '$.manage.groups[*] ? (@.name == "Alumni 90")') - 'id',
  '{"name": "Alumni 90", "write_all": false, "read": ["00000000-0000-7000-8000-0000000090f1"], "write": []}'::jsonb, 'is kept as written');
select lives_ok($$ select public.delete_contact_group((jsonb_path_query_first(public.contacts_book(),
  '$.manage.groups[*] ? (@.builtin == "speakers").id') #>> '{}')::uuid) $$, 'a group is deleted');
select is(jsonb_array_length(public.contacts_book() -> 'entries'), 4, 'and its contacts stay');

reset role;
select * from finish();
rollback;
