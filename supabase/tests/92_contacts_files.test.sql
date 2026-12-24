-- pgTAP tests: a contact's files, as the server and the app use them (P7.05, P7.06).
begin;
create extension if not exists pgtap with schema extensions;

select plan(35);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000092' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('02', 'sponsor92'), ('03', 'relations92'), ('05', 'shared92'), ('06', 'nobody92')) as u (n, name);
insert into public.title_holders (person, title)
select ('00000000-0000-7000-8000-0000000092' || x.n)::uuid, t.id
from (values ('02', 'sponsoring'), ('03', 'external_relations')) as x (n, b)
join public.titles t on t.builtin = x.b;

create function pg_temp.grp(b text) returns text language sql stable security definer as
$$ select g.id::text from public.contact_groups g where g.builtin = b $$;
create function pg_temp.one(n text) returns jsonb language sql stable as
$$ select jsonb_path_query_first(public.contacts_book(), '$.entries[*] ? (@.name == $n)', jsonb_build_object('n', n)) $$;
create function pg_temp.file(d text) returns uuid language sql stable security definer as
$$ select f.id from public.files f where f.drive_id = d $$;
create function pg_temp.entry(n text) returns uuid language sql stable security definer as
$$ select e.id from public.contact_entries e where e.name = n $$;
-- What the form sends: a contact with these files.
create function pg_temp.saves(id uuid, n text, variadic drive text[]) returns uuid language sql volatile as
$$ select public.save_contact(jsonb_build_object('id', id, 'kind', 'person', 'name', n,
     'groups', jsonb_build_array(pg_temp.grp('sponsoring')),
     'parts', (select coalesce(jsonb_agg(jsonb_build_object('kind', 'file', 'label', 'CV', 'value', 'renamed.exe', 'file', pg_temp.file(d))), '[]') from unnest(drive) d))) $$;

-- The server, as service_role.
set local role service_role;
select throws_ok('select * from public.contact_files', '42501', null, 'the server reads the table only through its functions');
select ok(public.contact_file_may('00000000-0000-7000-8000-000000009202'), 'who writes contacts may send a file');
select ok(not public.contact_file_may('00000000-0000-7000-8000-000000009206'), 'nobody else');
select is(public.contact_file_add('00000000-0000-7000-8000-000000009206', '{"drive_id": "x92", "name": "x.pdf", "mime": "application/pdf", "size": 5}'),
  null::uuid, 'nor is one recorded');
select ok(public.contact_file_add('00000000-0000-7000-8000-000000009202',
  jsonb_build_object('drive_id', d || '92', 'name', d || '.pdf', 'mime', 'application/pdf', 'size', 2400000)) is not null, d || ' is recorded')
from unnest(array['a', 'b', 'c']) d;
select ok(public.contact_file_opens('00000000-0000-7000-8000-000000009202', pg_temp.file('a92')), 'who sent it opens it');
select ok(not public.contact_file_opens('00000000-0000-7000-8000-000000009203', pg_temp.file('a92')), 'nobody else before it is saved');
select is((select f.name from public.files f where f.id = pg_temp.file('a92') and f.purpose = 'contact_file'), 'a.pdf', 'the server finds it on the Drive');
select is(public.contact_files_unused('00000000-0000-7000-8000-000000009202'), '[]'::jsonb, 'one just sent isn''t thrown away');

-- Saving it with a contact.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009203", "role": "authenticated"}';
select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', 'Thief 92', 'groups', jsonb_build_array(pg_temp.grp('external_relations')),
  'parts', jsonb_build_array(jsonb_build_object('kind', 'file', 'value', 'a', 'file', pg_temp.file('a92'))))) $$, 'someone else''s file');
select ok(not pg_temp.one('Thief 92') ? 'parts', 'isn''t theirs to add');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009202", "role": "authenticated"}';
select lives_ok($$ select pg_temp.saves(null, 'Samir 92', 'a92', 'b92') $$, 'a contact is saved with two files');
select is(pg_temp.one('Samir 92') #> '{parts,0}', jsonb_build_object('kind', 'file', 'label', 'CV', 'value', 'a.pdf', 'file', pg_temp.file('a92'), 'size', 2400000),
  'each with the name and size it has');
select lives_ok($$ select public.share_contact(pg_temp.entry('Samir 92'), array['00000000-0000-7000-8000-000000009205']::uuid[]) $$, 'it is shared');
select throws_ok('select public.contact_file_opens(null, null)', '42501', null, 'the app can''t ask as the server');
select throws_ok('select public.contact_delete(null, null)', '42501', null, 'nor delete as it');

set local role service_role;
select ok(public.contact_file_opens('00000000-0000-7000-8000-000000009205', pg_temp.file('a92')), 'who it is shared with opens its files');
select ok(not public.contact_file_opens('00000000-0000-7000-8000-000000009206', pg_temp.file('a92')), 'nobody else does');
select is(public.contact_files_unused('00000000-0000-7000-8000-000000009202', array[pg_temp.file('a92')]), '[]'::jsonb, 'a contact''s file isn''t thrown away');
select is(public.contact_files_unused('00000000-0000-7000-8000-000000009202', array[pg_temp.file('a92')], true), '[]'::jsonb, 'not even when asked');
select ok(pg_temp.file('a92') is not null, 'it stays');

-- One is taken off, one was never saved.
set local role authenticated;
select lives_ok($$ select pg_temp.saves(pg_temp.entry('Samir 92'), 'Samir 92', 'b92') $$, 'a file is taken off');
set local role service_role;
select ok(not public.contact_file_opens('00000000-0000-7000-8000-000000009202', pg_temp.file('a92')), 'it opens no more');
select is(public.contact_files_unused('00000000-0000-7000-8000-000000009203', array[pg_temp.file('c92')]),
  jsonb_build_array(jsonb_build_object('id', pg_temp.file('a92'), 'file', 'a92')), 'it goes to the trash, whoever asks; not what someone else just sent');
select is(jsonb_array_length(public.contact_files_unused('00000000-0000-7000-8000-000000009202', array[pg_temp.file('c92')])), 2, 'and theirs, never saved');
select is(public.contact_files_unused('00000000-0000-7000-8000-000000009202', array[pg_temp.file('a92'), pg_temp.file('c92')], true), '[]'::jsonb, 'once there');
select ok(pg_temp.file('a92') is null and pg_temp.file('c92') is null, 'both are forgotten');

-- A deleted account keeps what it added.
reset role;
delete from auth.users where id = '00000000-0000-7000-8000-000000009202';
select ok(pg_temp.file('b92') is not null and pg_temp.entry('Samir 92') is not null, 'an account deleted: its contacts and their files stay');
insert into public.person_powers (person, power, can_view, can_edit) values ('00000000-0000-7000-8000-000000009206', 'contacts', true, true);

-- Deleting a contact.
set local role service_role;
select is(public.contact_delete('00000000-0000-7000-8000-000000009205', pg_temp.entry('Samir 92')), null::jsonb, 'who only reads it can''t delete it');
select is(public.contact_delete('00000000-0000-7000-8000-000000009206', pg_temp.entry('Samir 92')),
  jsonb_build_array(jsonb_build_object('id', pg_temp.file('b92'), 'file', 'b92')), 'its files are said first');
select ok(pg_temp.entry('Samir 92') is not null, 'nothing is deleted yet');
select is(public.contact_delete('00000000-0000-7000-8000-000000009206', pg_temp.entry('Samir 92'), array[pg_temp.file('b92')]), '[]'::jsonb, 'then it goes');
select ok(pg_temp.entry('Samir 92') is null and pg_temp.file('b92') is null, 'with its files');

reset role;
select * from finish();
rollback;
