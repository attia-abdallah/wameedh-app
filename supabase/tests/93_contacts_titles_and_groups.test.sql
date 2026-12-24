-- pgTAP tests: a contact shared with titles, and a group written in the form (P7.05, P7.06).
begin;
create extension if not exists pgtap with schema extensions;

select plan(52);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000093' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'admin93'), ('02', 'sponsor93'), ('03', 'holder93'), ('04', 'event93'), ('05', 'later93'), ('06', 'nobody93')) as u (n, name);
insert into public.titles (id, name) values
  ('00000000-0000-7000-8000-0000000093f1', 'Drivers 93'), ('00000000-0000-7000-8000-0000000093f2', 'Printers 93');
insert into public.title_holders (person, title)
select ('00000000-0000-7000-8000-0000000093' || x.n)::uuid, t.id
from (values ('01', 'app_admin'), ('02', 'sponsoring')) as x (n, b)
join public.titles t on t.builtin = x.b;
insert into public.title_holders (person, title) values
  ('00000000-0000-7000-8000-000000009303', '00000000-0000-7000-8000-0000000093f1');
insert into public.workshops (id, name) values ('00000000-0000-7000-8000-0000000093e1', 'Drones 93');
insert into public.title_holders (person, title, event) values
  ('00000000-0000-7000-8000-000000009304', '00000000-0000-7000-8000-0000000093f1', '00000000-0000-7000-8000-0000000093e1');

create function pg_temp.grp(b text) returns text language sql stable security definer as
$$ select g.id::text from public.contact_groups g where g.builtin = b or g.name = b $$;
create function pg_temp.one(n text) returns jsonb language sql stable as
$$ select jsonb_path_query_first(public.contacts_book(), '$.entries[*] ? (@.name == $n)', jsonb_build_object('n', n)) $$;
create function pg_temp.id(n text) returns uuid language sql stable security definer as
$$ select e.id from public.contact_entries e where e.name = n $$;
create function pg_temp.adds(n text, phone text, titles uuid[]) returns uuid language sql volatile as
$$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', n, 'phone', phone,
     'groups', jsonb_build_array(pg_temp.grp('sponsoring'))), '[]', '{}', titles) $$;
-- What the admin adds: a contact with groups to make.
create function pg_temp.makes(n text, made jsonb, more jsonb default '{}') returns uuid language sql volatile as
$$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', n, 'groups', '[]'::jsonb, 'new_groups', made) || more) $$;
create function pg_temp.named(n text) returns int language sql stable security definer as
$$ select count(*)::int from public.contact_groups g where lower(g.name) = lower(n) $$;

set local role authenticated;

-- Before.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009303", "role": "authenticated"}';
select is(public.my_powers() -> 'contacts', 'false'::jsonb, 'a title nothing is shared with doesn''t open Contacts');

-- Sharing.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009302", "role": "authenticated"}';
select ok(jsonb_path_exists(public.contacts_book(), '$.titles[*] ? (@.name == "Drivers 93")'), 'whoever writes is given the titles');
select ok(not jsonb_path_exists(public.contacts_book(), '$.titles[*] ? (@.builtin == "president" || @.builtin == "app_admin" || @.builtin == "mentor")'),
  'without those that read everything, or are of one workshop');
select lives_ok($$ select pg_temp.adds('Samir 93', '0661 23 45 93', array['00000000-0000-7000-8000-0000000093f1']::uuid[]) $$, 'a contact is saved shared with a title');
select is(pg_temp.one('Samir 93') #>> '{shared_titles,0,name}', 'Drivers 93', 'it says which');
select ok(not pg_temp.one('Samir 93') ? 'shared', 'apart from people');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009303", "role": "authenticated"}';
select is(public.my_powers() -> 'contacts', 'true'::jsonb, 'Contacts shows for who holds the title');
select is(jsonb_path_query_array(public.contacts_book(), '$.entries[*].name'), '["Samir 93"]'::jsonb, 'they see that contact and no other');
select is(pg_temp.one('Samir 93') -> 'edit', 'false'::jsonb, 'to read');
select ok(not public.contacts_book() ? 'titles', 'with no titles to pick from');
select throws_ok($$ select public.share_contact(pg_temp.id('Samir 93'), '{}', '{}') $$, 'P0002', null, 'they can''t change who reads it');
select throws_ok($$ select public.save_contact(jsonb_build_object('id', pg_temp.id('Samir 93'), 'name', 'Mine 93')) $$, '42501', null, 'nor the contact');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009304", "role": "authenticated"}';
select is(public.my_powers() -> 'contacts', 'false'::jsonb, 'the title held for one event doesn''t open Contacts');
select throws_ok('select public.contacts_book()', '42501', null, 'nor the book');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009306", "role": "authenticated"}';
select throws_ok('select public.contacts_book()', '42501', null, 'nobody without the title sees it');
select throws_ok('select * from public.contact_title_shares', '42501', null, 'the table isn''t read directly');
select throws_ok($$ insert into public.contact_title_shares (entry, title) select null, null $$, '42501', null, 'nor written');
select throws_ok($$ select app.share_contact(null, '{}', '{}', null) $$, '42501', null, 'nor through what is inside');

-- Files follow.
reset role;
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000093d1', 'd93', 'a.pdf', 'application/pdf', 10, 'contact_file', '00000000-0000-7000-8000-000000009302');
insert into public.contact_files (file, entry) values ('00000000-0000-7000-8000-0000000093d1', pg_temp.id('Samir 93'));
set local role service_role;
select ok(public.contact_file_opens('00000000-0000-7000-8000-000000009303', '00000000-0000-7000-8000-0000000093d1'), 'the holder opens its files');
select ok(not public.contact_file_opens('00000000-0000-7000-8000-000000009304', '00000000-0000-7000-8000-0000000093d1'), 'the one of an event doesn''t');
select throws_ok('select * from public.contact_title_shares', '42501', null, 'the server has no need of the table');

-- It follows the title.
reset role;
insert into public.title_holders (person, title) values ('00000000-0000-7000-8000-000000009305', '00000000-0000-7000-8000-0000000093f1');
delete from public.title_holders where person = '00000000-0000-7000-8000-000000009303';
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009305", "role": "authenticated"}';
select ok(pg_temp.one('Samir 93') is not null, 'a new holder sees it');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009303", "role": "authenticated"}';
select is(public.my_powers() -> 'contacts', 'false'::jsonb, 'who lost the title doesn''t any more');

-- Changing it.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009302", "role": "authenticated"}';
select lives_ok($$ select public.share_contact(id => pg_temp.id('Samir 93'), people => array['00000000-0000-7000-8000-000000009306']::uuid[]) $$, 'an app that knows no titles shares it');
select is(pg_temp.one('Samir 93') #>> '{shared_titles,0,name}', 'Drivers 93', 'and the titles stay');
select lives_ok($$ select public.save_contact(entry => jsonb_build_object('id', pg_temp.id('Samir 93'), 'name', 'Samir 93', 'phone', '0661 23 45 93',
  'groups', jsonb_build_array(pg_temp.grp('sponsoring'))), notes => '[]', people => '{}') $$, 'it saves it too');
select is(pg_temp.one('Samir 93') #>> '{shared_titles,0,name}', 'Drivers 93', 'and they stay again');
select is(pg_temp.adds('Samir 93', '0661 23 45 93', array['00000000-0000-7000-8000-0000000093f2']::uuid[]), pg_temp.id('Samir 93'), 'adding the same person completes it');
select is(jsonb_array_length(pg_temp.one('Samir 93') -> 'shared_titles'), 2, 'with the titles of both');
select lives_ok($$ select public.share_contact(pg_temp.id('Samir 93'), '{}', array[(select id from public.titles where builtin = 'president'),
  '00000000-0000-7000-8000-0000000093f2', '00000000-0000-7000-8000-0000000093ff']::uuid[]) $$, 'a title that reads everything, or isn''t there,');
select is(jsonb_path_query_array(pg_temp.one('Samir 93'), '$.shared_titles[*].name'), '["Printers 93"]'::jsonb, 'is left out, and what was unticked goes');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009305", "role": "authenticated"}';
select is(public.my_powers() -> 'contacts', 'false'::jsonb, 'its holders with it');

reset role;
delete from public.titles where id = '00000000-0000-7000-8000-0000000093f2';
select is((select count(*)::int from public.contact_title_shares), 0, 'a deleted title takes its shares with it');
select ok(pg_temp.id('Samir 93') is not null, 'and not the contact');

-- A group written in the form.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009302", "role": "authenticated"}';
select throws_ok($$ select pg_temp.makes('Lina 93', '["Alumni 93"]') $$, '42501', null, 'only the app admin makes a group');
select throws_ok($$ select pg_temp.makes('Lina 93', '["Speakers"]') $$, '42501', null, 'whatever it is called');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009301", "role": "authenticated"}';
select throws_ok($$ select pg_temp.makes('Lina 93', '["Alumni 93"]', '{"email": "lina@"}') $$, '22023', null, 'a save that fails');
select throws_ok($$ select pg_temp.makes('Lina 93', '["Alumni 93"]', '{"id": "00000000-0000-7000-8000-0000000093ff"}') $$, 'P0002', null, 'wherever it fails');
select throws_ok($$ select pg_temp.makes('Lina 93', '["Alumni 93"]', '{"years": [{"year": "x", "what": "y"}], "kind": "organisation"}') $$, null, null, 'even late');
select is(pg_temp.named('Alumni 93'), 0, 'leaves no group');
select ok(pg_temp.id('Lina 93') is null, 'and no contact');
select throws_ok($$ select pg_temp.makes('Lina 93', '["  "]') $$, '22023', null, 'a group needs a name');
select lives_ok($$ select pg_temp.makes('Lina 93', '[" Alumni 93 ", "SPEAKERS"]') $$, 'a contact in a new group, and in one that is there');
select is(pg_temp.named('Speakers') + pg_temp.named('Alumni 93'), 2, 'which isn''t made twice');
select is(pg_temp.one('Lina 93') -> 'groups', jsonb_build_array(pg_temp.grp('speakers'), pg_temp.grp('Alumni 93')), 'it is in both');
select is(jsonb_path_query_first(public.contacts_book(), '$.manage.groups[*] ? (@.name == "Alumni 93")') - 'id',
  '{"name": "Alumni 93", "write_all": false, "read": [], "write": []}'::jsonb, 'nobody''s title reads it yet');
select lives_ok($$ select pg_temp.makes('Nora 93', '["alumni 93"]') $$, 'the same name again');
select is(pg_temp.one('Nora 93') -> 'groups', jsonb_build_array(pg_temp.grp('Alumni 93')), 'is the same group');

-- The four it starts with are like any other.
select lives_ok($$ select public.save_contact_group(pg_temp.grp('speakers')::uuid, 'Guests 93', '{}', '{}') $$, 'a starting group is renamed');
select is(jsonb_path_query_first(public.contacts_book(), '$.groups[*] ? (@.builtin == "speakers").name') #>> '{}', 'Guests 93', 'in the book too');
select lives_ok($$ select public.delete_contact_group(g.id) from (select (jsonb_path_query(public.contacts_book(), '$.manage.groups[*] ? (exists(@.builtin)).id') #>> '{}')::uuid) g (id) $$, 'all four are deleted');
select is(jsonb_path_query_array(public.contacts_book(), '$.manage.groups[*].name'), '["Alumni 93"]'::jsonb, 'leaving the others');

reset role;
select * from finish();
rollback;
