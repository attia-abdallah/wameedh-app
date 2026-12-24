-- pgTAP tests: a paper's page, as the app and the server use it (P7.08).
begin;
create extension if not exists pgtap with schema extensions;

select plan(54);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000095' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'secretary95'), ('02', 'reader95'), ('03', 'nobody95'), ('04', 'writer95')) as u (n, name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000009501', t.id from public.titles t where t.builtin = 'secretary';
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009502', 'archive', true, false),
  ('00000000-0000-7000-8000-000000009504', 'archive', false, true);

create function pg_temp.file(d text) returns uuid language sql stable security definer as
$$ select f.id from public.files f where f.drive_id = d $$;
create function pg_temp.paper(n text) returns uuid language sql stable security definer as
$$ select p.id from public.papers p where p.title = n $$;
create function pg_temp.one(n text) returns jsonb language sql stable as
$$ select jsonb_path_query_first(public.papers_book(), '$.papers[*] ? (@.title == $n)', jsonb_build_object('n', n)) $$;
create function pg_temp.saves(id uuid, n text, followed boolean, drive text[] default '{}') returns uuid language sql volatile as
$$ select public.save_paper(jsonb_build_object('id', id, 'title', n, 'followed', followed, 'recipient', 'The director', 'day', '2026-12-07',
     'parts', '[{"kind": "date", "label": "Guests come", "value": "2026-12-15"}, {"kind": "file", "value": "x"}, {"kind": "text", "value": " "}]'::jsonb,
     'scans', (select coalesce(jsonb_agg(pg_temp.file(d)), '[]') from unnest(drive) d))) $$;

-- The server, as service_role.
set local role service_role;
select throws_ok('select * from public.paper_scans', '42501', null, 'the server reads the scans only through its functions');
select ok(public.paper_scan_may('00000000-0000-7000-8000-000000009501'), 'who changes papers may send a scan');
select ok(public.paper_scan_may('00000000-0000-7000-8000-000000009504'), 'and who only adds them');
select ok(not public.paper_scan_may('00000000-0000-7000-8000-000000009502'), 'not who only reads');
select is(public.paper_scan_add('00000000-0000-7000-8000-000000009502', '{"drive_id": "x95", "name": "x.pdf", "mime": "application/pdf", "size": 5}'),
  null::uuid, 'nor is one recorded');
select ok(public.paper_scan_add('00000000-0000-7000-8000-000000009501',
  jsonb_build_object('drive_id', d || '95', 'name', d || '.jpg', 'mime', 'image/jpeg', 'size', 400000)) is not null, d || ' is recorded')
from unnest(array['a', 'b', 'c', 'd']) d;
select ok(public.paper_scan_opens('00000000-0000-7000-8000-000000009501', pg_temp.file('a95')), 'who sent it opens it');
select ok(not public.paper_scan_opens('00000000-0000-7000-8000-000000009502', pg_temp.file('a95')), 'nobody else before it is saved');
select is(public.paper_scans_unused('00000000-0000-7000-8000-000000009501'), '[]'::jsonb, 'one just sent isn''t thrown away');

-- Adding.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009503", "role": "authenticated"}';
select throws_ok($$ select pg_temp.saves(null, 'No 95', true) $$, '42501', null, 'nobody else adds a paper');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009502", "role": "authenticated"}';
select throws_ok($$ select pg_temp.saves(null, 'No 95', true) $$, '42501', null, 'nor who only reads them');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009501", "role": "authenticated"}';
select throws_ok($$ select pg_temp.saves(null, ' ', true) $$, '22023', null, 'a paper needs a title');
select lives_ok($$ select pg_temp.saves(null, 'Guests 95', true, array['b95', 'a95']) $$, 'a paper is added with two scans');
select is(pg_temp.one('Guests 95') - array['id', 'scans', 'title_name'], '{"title": "Guests 95", "followed": true, "recipient": "The director",
  "day": "2026-12-07", "status": "waiting", "by": "secretary95", "title_builtin": "secretary",
  "parts": [{"kind": "date", "label": "Guests come", "value": "2026-12-15"}]}'::jsonb, 'it waits, says who sent it with their title, and keeps only parts that say something');
select is(pg_temp.one('Guests 95') -> 'scans', jsonb_build_array(
  jsonb_build_object('id', pg_temp.file('b95'), 'name', 'b.jpg', 'mime', 'image/jpeg'),
  jsonb_build_object('id', pg_temp.file('a95'), 'name', 'a.jpg', 'mime', 'image/jpeg')), 'its scans are in the order given');
select lives_ok($$ select pg_temp.saves(null, 'Kept 95', false) $$, 'one is only kept');
select ok(not pg_temp.one('Kept 95') ?| array['status', 'recipient', 'scans'], 'with no status, nobody it went to and no scan');

-- What they answered.
select throws_ok($$ select public.update_paper(pg_temp.paper('Kept 95'), 'accepted') $$, 'P0002', null, 'a kept paper has no answer');
select throws_ok($$ select public.update_paper(pg_temp.paper('Guests 95'), 'maybe') $$, '22023', null, 'waiting, accepted or refused');
select lives_ok($$ select public.update_paper(pg_temp.paper('Guests 95'), 'waiting', '  ') $$, 'nothing new');
select ok(not pg_temp.one('Guests 95') ? 'updates', 'writes nothing');
select lives_ok($$ select public.update_paper(pg_temp.paper('Guests 95'), 'accepted', ' Cards at the gate. ', array[pg_temp.file('c95')]) $$, 'they accepted');
select is(pg_temp.one('Guests 95') ->> 'status', 'accepted', 'the paper says so');
select is((pg_temp.one('Guests 95') #> '{updates,0}') - array['on', 'at'], jsonb_build_object('by', 'secretary95', 'status', 'accepted',
  'body', 'Cards at the gate.', 'scans', jsonb_build_array(jsonb_build_object('id', pg_temp.file('c95'), 'name', 'c.jpg', 'mime', 'image/jpeg'))),
  'with what they said and the answer''s scan');
select is(jsonb_array_length(pg_temp.one('Guests 95') -> 'scans'), 2, 'which isn''t the paper''s own');

-- Who adds without reading the archive.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009504", "role": "authenticated"}';
select throws_ok($$ select pg_temp.saves(pg_temp.paper('Guests 95'), 'Mine now', true) $$, 'P0002', null, 'someone else''s paper isn''t theirs to change');
select throws_ok($$ select public.update_paper(pg_temp.paper('Guests 95'), 'refused') $$, 'P0002', null, 'nor to answer');
select lives_ok($$ select pg_temp.saves(null, 'Own 95', true, array['d95']) $$, 'they add their own');
select ok(not pg_temp.one('Own 95') ? 'scans', 'without a scan someone else sent');
select throws_ok('select public.paper_scan_opens(null, null)', '42501', null, 'the app can''t ask as the server');
select throws_ok('select public.paper_delete(null, null)', '42501', null, 'nor delete as it');
select throws_ok('select * from public.paper_scans', '42501', null, 'the table itself is closed');

-- Who opens a scan.
set local role service_role;
select ok(public.paper_scan_opens('00000000-0000-7000-8000-000000009502', pg_temp.file('a95')), 'who reads the archive opens a scan');
select ok(not public.paper_scan_opens('00000000-0000-7000-8000-000000009504', pg_temp.file('a95')), 'who only adds opens none of the others');
select ok(not public.paper_scan_opens('00000000-0000-7000-8000-000000009503', pg_temp.file('c95')), 'and nobody else does');
select is(public.paper_scans_unused('00000000-0000-7000-8000-000000009501', array[pg_temp.file('a95'), pg_temp.file('c95')], true), '[]'::jsonb, 'a paper''s scan isn''t thrown away');
select ok(pg_temp.file('a95') is not null and pg_temp.file('c95') is not null, 'they stay');

-- Changing it.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009501", "role": "authenticated"}';
select lives_ok($$ select pg_temp.saves(pg_temp.paper('Guests 95'), 'Guests 95', true, array['a95']) $$, 'a scan is taken off');
select is(pg_temp.one('Guests 95') #>> '{scans,0,name}' || ' ' || (pg_temp.one('Guests 95') ->> 'status') || ' ' || jsonb_array_length(pg_temp.one('Guests 95') #> '{updates,0,scans}'),
  'a.jpg accepted 1', 'the other stays, with the answer and its scan');
set local role service_role;
select is(public.paper_scans_unused('00000000-0000-7000-8000-000000009504'),
  jsonb_build_array(jsonb_build_object('id', pg_temp.file('b95'), 'file', 'b95')), 'the one taken off goes to the trash');
select is(public.paper_scans_unused('00000000-0000-7000-8000-000000009504', array[pg_temp.file('b95'), pg_temp.file('d95')], true), '[]'::jsonb, 'once there');
select ok(pg_temp.file('b95') is null and pg_temp.file('d95') is not null, 'it is forgotten, not what someone else just sent');

-- Who added a paper opens its scan while they hold the power, not after.
select ok(public.paper_scan_add('00000000-0000-7000-8000-000000009504',
  '{"drive_id": "e95", "name": "e.jpg", "mime": "image/jpeg", "size": 400000}') is not null, 'who only adds sends a scan');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009504", "role": "authenticated"}';
do $$ begin perform pg_temp.saves(null, 'Later 95', true, array['e95']); end $$;
set local role service_role;
select ok(public.paper_scan_opens('00000000-0000-7000-8000-000000009504', pg_temp.file('e95')), 'and opens it in the paper they added');
reset role;
delete from public.person_powers where person = '00000000-0000-7000-8000-000000009504';
set local role service_role;
select ok(not public.paper_scan_opens('00000000-0000-7000-8000-000000009504', pg_temp.file('e95')), 'not once the power is taken away');

-- A deleted account keeps its papers and their scans.
reset role;
delete from auth.users where id = '00000000-0000-7000-8000-000000009501';
select ok(pg_temp.file('a95') is not null and pg_temp.paper('Guests 95') is not null, 'an account deleted: its papers and scans stay');
insert into public.person_powers (person, power, can_view, can_edit) values ('00000000-0000-7000-8000-000000009503', 'archive', true, true);

-- Deleting a paper.
set local role service_role;
select is(public.paper_delete('00000000-0000-7000-8000-000000009502', pg_temp.paper('Guests 95')), null::jsonb, 'who only reads it can''t delete it');
select is(jsonb_array_length(public.paper_delete('00000000-0000-7000-8000-000000009503', pg_temp.paper('Guests 95'))), 2, 'its scans are said first, the answer''s too');
select ok(pg_temp.paper('Guests 95') is not null, 'nothing is deleted yet');
select is(public.paper_delete('00000000-0000-7000-8000-000000009503', pg_temp.paper('Guests 95'), array[pg_temp.file('a95'), pg_temp.file('c95')]), '[]'::jsonb, 'then it goes');
select ok(pg_temp.paper('Guests 95') is null and pg_temp.file('a95') is null and pg_temp.file('c95') is null, 'with its scans');

reset role;
select * from finish();
rollback;
