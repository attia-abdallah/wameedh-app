-- pgTAP tests: adding, changing, sharing and deleting a contact (P7.05, P7.06).
begin;
create extension if not exists pgtap with schema extensions;

select plan(52);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000091' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('02', 'sponsor91'), ('03', 'relations91'), ('04', 'writer91'), ('05', 'shared91'),
             ('06', 'nobody91'), ('07', 'viewer91')) as u (n, name);
insert into public.titles (id, name) values ('00000000-0000-7000-8000-0000000091f1', 'Writers 91');
insert into public.title_holders (person, title)
select ('00000000-0000-7000-8000-0000000091' || x.n)::uuid, t.id
from (values ('02', 'sponsoring'), ('03', 'external_relations')) as x (n, b)
join public.titles t on t.builtin = x.b;
insert into public.title_holders (person, title) values
  ('00000000-0000-7000-8000-000000009104', '00000000-0000-7000-8000-0000000091f1');
insert into public.contact_group_titles ("group", title, can_write)
select g.id, '00000000-0000-7000-8000-0000000091f1', true from public.contact_groups g where g.builtin = 'sponsoring';
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009107', 'contacts', true, false);

-- Fixed ids for the groups' own, and what a person sees of one entry.
create function pg_temp.grp(b text) returns text language sql stable security definer as
$$ select g.id::text from public.contact_groups g where g.builtin = b $$;
create function pg_temp.one(n text) returns jsonb language sql stable as
$$ select jsonb_path_query_first(public.contacts_book(), '$.entries[*] ? (@.name == $n)', jsonb_build_object('n', n)) $$;
-- Deleting goes through the server, which says who asks; true once it is gone.
create function pg_temp.del(id uuid) returns boolean language sql volatile security definer as
$$ select public.contact_delete((current_setting('request.jwt.claims')::jsonb ->> 'sub')::uuid, id, '{}') is not null $$;
create function pg_temp.id(n text) returns uuid language sql stable as $$ select (pg_temp.one(n) ->> 'id')::uuid $$;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009102", "role": "authenticated"}';

select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', '  Samir 91 ',
  'organisation_name', 'Brandt 91', 'role', 'Partnerships', 'phone', '0661 23 45 67', 'email', 's.haddad@brandt.dz',
  'groups', jsonb_build_array(pg_temp.grp('sponsoring')),
  'parts', '[{"kind": "text", "label": "Speaks", "value": "Tamazight"}, {"kind": "link", "label": "", "value": "brandt.dz"}, {"kind": "text", "label": "Empty", "value": "  "}]'::jsonb),
  '[{"body": "Wants a visit first."}, {"body": "  "}]', array['00000000-0000-7000-8000-000000009105']::uuid[]) $$,
  'a person is added');
select is(pg_temp.one('Samir 91') ->> 'role', 'Partnerships', 'with what was written, the name trimmed');
select is(pg_temp.one('Samir 91') -> 'parts',
  '[{"kind": "text", "label": "Speaks", "value": "Tamazight"}, {"kind": "link", "label": "", "value": "brandt.dz"}]'::jsonb,
  'an empty part isn''t kept');
select is(jsonb_array_length(pg_temp.one('Samir 91') -> 'notes'), 1, 'nor an empty note');
select is(pg_temp.one('Samir 91') #>> '{notes,0,by}', 'sponsor91', 'the note is signed');
select is(pg_temp.one('Samir 91') #> '{notes,0,mine}', 'true'::jsonb, 'and theirs');
select is(pg_temp.one('Samir 91') #>> '{shared,0,name}', 'shared91', 'it is shared');
select is(pg_temp.one('Samir 91') ->> 'organisation_name', 'Brandt 91', 'the organisation is a name');
select ok(not pg_temp.one('Samir 91') ? 'organisation', 'until the book has it');
select is(pg_temp.one('Samir 91') -> 'edit', 'true'::jsonb, 'they may change it');
select is(jsonb_path_query_first(public.contacts_book(), '$.groups[*] ? (@.builtin == "sponsoring").own'), 'true'::jsonb,
  'their department''s group is their own');

select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'organisation', 'name', 'Brandt 91',
  'about', 'Home appliances', 'groups', jsonb_build_array(pg_temp.grp('sponsoring')),
  'years', '[{"year": 2025, "what": "40 000 DA"}, {"year": 2026, "what": "Sensors"}]'::jsonb)) $$, 'an organisation is added');
select is(jsonb_path_query_array(pg_temp.one('Brandt 91'), '$.years[*].year'), '[2026, 2025]'::jsonb, 'with its years');
select is(pg_temp.one('Samir 91') ->> 'organisation', pg_temp.one('Brandt 91') ->> 'id', 'and its people are in it');

-- What isn't right is refused.
select throws_ok($$ select public.save_contact('{"kind": "person", "name": " "}') $$, '22023', null, 'a contact needs a name');
select throws_ok($$ select public.save_contact('{"kind": "person", "name": "No group 91"}') $$, '22023', null, 'and a group');
select throws_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', 'Bad 91', 'email', 's.haddad@brandt',
  'groups', jsonb_build_array(pg_temp.grp('sponsoring')))) $$, '22023', null, 'an email without its ending');
select throws_ok($$ select public.save_contact(jsonb_build_object('kind', 'organisation', 'name', 'Bad 91',
  'years', '[{"year": 26, "what": "Sensors"}]'::jsonb, 'groups', jsonb_build_array(pg_temp.grp('sponsoring')))) $$, '22023', null, 'a year that isn''t one');
select throws_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', 'Other 91',
  'groups', jsonb_build_array(pg_temp.grp('external_relations')))) $$, '42501', null, 'a group they don''t write in');

-- The same person again completes the first.
select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', 'samir 91',
  'phone', '+213661234567', 'speciality', 'Industrial electronics', 'groups', jsonb_build_array(pg_temp.grp('speakers'))),
  '[{"body": "Met again."}]') $$, 'the same person, added again');
select is(jsonb_array_length(jsonb_path_query_array(public.contacts_book(), '$.entries[*] ? (@.kind == "person")')), 1, 'is one contact');
select is(pg_temp.one('Samir 91') ->> 'speciality', 'Industrial electronics', 'with what was new');
select is(pg_temp.one('Samir 91') ->> 'role', 'Partnerships', 'what was there');
select is(jsonb_array_length(pg_temp.one('Samir 91') -> 'groups'), 2, 'both groups');
select is(jsonb_array_length(pg_temp.one('Samir 91') -> 'notes'), 2, 'both notes');
select is(jsonb_array_length(pg_temp.one('Samir 91') -> 'shared'), 1, 'and still shared');
select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', 'Samir 91',
  'groups', jsonb_build_array(pg_temp.grp('sponsoring')))) $$, 'a namesake without the same phone or email');
select is(jsonb_array_length(jsonb_path_query_array(public.contacts_book(), '$.entries[*] ? (@.name == "Samir 91")')), 2, 'is another person');
select ok(pg_temp.del((select (e ->> 'id')::uuid from jsonb_array_elements(public.contacts_book() -> 'entries') e
  where e ->> 'name' = 'Samir 91' and not e ? 'phone')), 'and can be deleted');

-- Changing one: the form says it all.
select lives_ok($$ select public.save_contact(jsonb_build_object('id', pg_temp.id('Samir 91'), 'kind', 'organisation', 'name', 'Samir H 91',
  'phone', '0661 23 45 67', 'groups', jsonb_build_array(pg_temp.grp('sponsoring'))),
  jsonb_build_array(jsonb_build_object('id', pg_temp.one('Samir 91') #>> '{notes,0,id}', 'body', 'Wants a visit.'))) $$, 'a contact is changed');
select is(pg_temp.one('Samir H 91') ->> 'kind', 'person', 'a person stays a person');
select ok(not pg_temp.one('Samir H 91') ? 'role' and not pg_temp.one('Samir H 91') ? 'parts', 'what was taken out is gone');
select is(jsonb_path_query_array(pg_temp.one('Samir H 91'), '$.notes[*].body'), '["Wants a visit."]'::jsonb, 'their notes as they are now');
select ok(not pg_temp.one('Samir H 91') ? 'shared', 'and nobody else');
select throws_ok($$ select public.save_contact('{"id": "00000000-0000-7000-8000-0000000091ff", "name": "Gone"}') $$, 'P0002', null, 'one that is gone isn''t saved');

select lives_ok($$ select public.share_contact(pg_temp.id('Samir H 91'),
  array['00000000-0000-7000-8000-000000009105', '00000000-0000-7000-8000-000000009103']::uuid[]) $$, 'it is shared from its page');
select is(pg_temp.one('Samir H 91') #>> '{shared,0,builtin}', 'external_relations', 'with their title');
select lives_ok($$ select public.add_contact_note(pg_temp.id('Samir H 91'), ' Call in March. ') $$, 'a note is added');
select throws_ok($$ select public.add_contact_note(pg_temp.id('Samir H 91'), '  ') $$, '22023', null, 'an empty one isn''t');

-- Shared with them: they read it, and can't change it.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009103", "role": "authenticated"}';
select is(pg_temp.one('Samir H 91') -> 'edit', 'false'::jsonb, 'who it is shared with only reads');
select throws_ok($$ select public.add_contact_note(pg_temp.id('Samir H 91'), 'Hello') $$, 'P0002', null, 'no note');
select throws_ok($$ select public.share_contact(pg_temp.id('Samir H 91'), '{}') $$, 'P0002', null, 'no sharing');
select ok(not pg_temp.del(pg_temp.id('Samir H 91')), 'no deleting');

-- Writing without reading: only what they added.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009104", "role": "authenticated"}';
select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'organisation', 'name', 'Brandt 91',
  'groups', jsonb_build_array(pg_temp.grp('sponsoring')))) $$, 'a writer adds one they can''t see is there');
select ok(not pg_temp.one('Brandt 91') ? 'about', 'and learns nothing of the other');
select is(pg_temp.one('Brandt 91') -> 'edit', 'true'::jsonb, 'theirs is theirs to change');
select ok(pg_temp.del(pg_temp.id('Brandt 91')), 'or delete');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009107", "role": "authenticated"}';
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].edit'), '[false, false]'::jsonb, 'reading everything changes nothing');
select throws_ok($$ select public.save_contact('{"kind": "person", "name": "Mine 91"}') $$, '42501', null, 'nor adds');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009106", "role": "authenticated"}';
select throws_ok($$ select public.save_contact('{"kind": "person", "name": "Mine 91"}') $$, '42501', null, 'nobody else adds');

-- An organisation goes, its people stay with its name.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009102", "role": "authenticated"}';
select public.save_contact(jsonb_build_object('id', pg_temp.id('Samir H 91'), 'name', 'Samir H 91', 'organisation_name', 'brandt 91',
  'groups', jsonb_build_array(pg_temp.grp('sponsoring'))));
select ok(pg_temp.del(pg_temp.id('Brandt 91')), 'an organisation is deleted');
select ok(not pg_temp.one('Samir H 91') ? 'organisation' and pg_temp.one('Samir H 91') ->> 'organisation_name' = 'Brandt 91', 'its people keep its name');

reset role;
select * from finish();
rollback;
