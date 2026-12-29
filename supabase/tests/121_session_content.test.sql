-- pgTAP tests: formatted text as blocks, and a session's text and files (P1.15, P1.07).
begin;
create extension if not exists pgtap with schema extensions;

select plan(63);

-- What a text may hold.
create function pg_temp.ok(b text) returns boolean language sql stable security definer as
$$ select app.valid_blocks(b::jsonb) $$;
create function pg_temp.one(b text) returns boolean language sql stable security definer as
$$ select app.valid_blocks(jsonb_build_array(b::jsonb)) $$;
select ok(pg_temp.ok('[]'), 'an empty text');
select ok(pg_temp.ok('[{"k":"p","c":[{"t":"All registers are in "},{"t":"the datasheet","href":"https://www.ti.com/tmp102.pdf"}]},
  {"k":"ol","items":[[{"t":"Read register 0","b":true}],[{"t":"Print it"}]]},{"k":"ul","items":[[]]},
  {"k":"code","t":"uint8_t reg = 0x00;\n"},{"k":"table","rows":[[[{"t":"Who"}],[]],[[],[]]]},
  {"k":"picture","file":"00000000-0000-7000-8000-000000012101","name":"The board","gif":true},
  {"k":"video","file":"00000000-0000-7000-8000-000000012101"}]'), 'every kind of block');
select ok(not pg_temp.ok('{"k":"p","c":[]}'), 'not a list');
select ok(not pg_temp.ok('"<b>hello</b>"'), 'never HTML');
select ok(not pg_temp.ok('null'), 'nor null');
select ok(not pg_temp.one('{"k":"html","t":"<script>"}'), 'an unknown kind is refused');
select ok(not pg_temp.one('{"c":[]}'), 'and a block without one');
select ok(not pg_temp.one('"p"'), 'and what is no block');
select ok(not pg_temp.one('{"k":"p","c":[],"style":"x"}'), 'and anything more on a block');
select ok(not pg_temp.one('{"k":"p"}'), 'a paragraph has its pieces');
select ok(not pg_temp.one('{"k":"p","c":[{"t":"x","href":"javascript:alert(1)"}]}'), 'a link runs nothing');
select ok(not pg_temp.one('{"k":"ul","items":[[{"t":"x","href":"data:text/html,x"}]]}'), 'nor in a list');
select ok(not pg_temp.one('{"k":"table","rows":[[[{"t":"x","href":"file:///c:/x"}]]]}'), 'nor in a table');
select ok(pg_temp.one('{"k":"p","c":[{"t":"x","href":"mailto:a@b.dz"}]}'), 'an email address is a link');
select ok(not pg_temp.one('{"k":"ol","items":[]}'), 'a list has an item');
select ok(not pg_temp.one('{"k":"code","t":""}'), 'code isn''t empty');
select ok(not pg_temp.one('{"k":"table","rows":[[[],[]],[[]]]}'), 'a table''s rows are as wide');
select ok(not pg_temp.one('{"k":"table","rows":["x"]}'), 'and are rows');
select ok(not pg_temp.one('{"k":"picture","file":"https://x.dz/a.png"}'), 'a picture is one of ours');
select ok(not pg_temp.ok((select jsonb_agg('{"k":"p","c":[]}'::jsonb)::text from generate_series(1, 501))), '500 blocks at most');

create function pg_temp.at(f text) returns boolean language sql stable security definer as
$$ select app.valid_attached(jsonb_build_array(f::jsonb)) $$;
select ok(pg_temp.at('{"link":"https://github.com/wameedh/i2c","name":"i2c"}'), 'a GitHub link');
select ok(pg_temp.at('{"file":"00000000-0000-7000-8000-000000012101","pages":31}'), 'a file and its pages');
select ok(not pg_temp.at('{"link":"javascript:alert(1)"}'), 'only a web address');
select ok(not pg_temp.at('{"link":"mailto:a@b.dz"}'), 'an email isn''t something attached');
select ok(not pg_temp.at('{"file":"x"}'), 'a file has its id');
select ok(not pg_temp.at('{}'), 'and nothing is not a file');

-- A workshop, its session, and the people around it.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000121' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'maker121'), ('02', 'content121'), ('03', 'other121'), ('04', 'accepted121'), ('05', 'unsent121'), ('06', 'teacher121')) as u (n, name);
insert into public.workshops (id, name, created_by) values
  ('00000000-0000-7000-8000-0000000121a1', 'Draft 121', '00000000-0000-7000-8000-000000012101'),
  ('00000000-0000-7000-8000-0000000121a2', 'Other 121', '00000000-0000-7000-8000-000000012101');
insert into public.workshop_sessions (id, workshop, position, title) values
  ('00000000-0000-7000-8000-0000000121b1', '00000000-0000-7000-8000-0000000121a1', 1, 'First'),
  ('00000000-0000-7000-8000-0000000121b2', '00000000-0000-7000-8000-0000000121a1', 2, 'Second');
insert into public.workshop_tickets (workshop, part, person, sent_by) values
  ('00000000-0000-7000-8000-0000000121a1', 'content', '00000000-0000-7000-8000-000000012102', '00000000-0000-7000-8000-000000012101');
insert into public.workshop_applications (workshop, person, status, answered_at) values
  ('00000000-0000-7000-8000-0000000121a1', '00000000-0000-7000-8000-000000012104', 'accepted', now()),
  ('00000000-0000-7000-8000-0000000121a1', '00000000-0000-7000-8000-000000012105', 'accepted', null);
insert into public.workshop_team (workshop, person, role) values
  ('00000000-0000-7000-8000-0000000121a1', '00000000-0000-7000-8000-000000012106', 'instructor');

create function pg_temp.who(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000121' || n)::uuid $$;
create function pg_temp.f(d text) returns uuid language sql stable security definer as
$$ select f.id from public.files f where f.drive_id = d $$;
create function pg_temp.sends(who text, d text, w text default 'a1') returns uuid language sql volatile as
$$ select public.session_file_add(pg_temp.who(who), pg_temp.who(w), jsonb_build_object('drive_id', d, 'name', d || '.pdf', 'mime', 'application/pdf', 'size', 5)) $$;
create function pg_temp.opens(who text, d text) returns text language sql stable as
$$ select public.session_file_opens(pg_temp.who(who), pg_temp.f(d)) ->> 'file' $$;
create function pg_temp.missing() returns boolean language sql stable security definer as
$$ select 'content' = any (app.workshop_missing(w)) from public.workshops w where w.id = pg_temp.who('a1') $$;

set local role service_role;
select throws_ok('select * from public.session_files', '42501', null, 'the server reads the table only through its functions');
select is(public.session_file_place(pg_temp.who('01'), pg_temp.who('a1')) ->> 'name', 'Draft 121', 'who edits the sessions may send a file');
select is(public.session_file_place(pg_temp.who('02'), pg_temp.who('a1')) ->> 'name', 'Draft 121', 'and who was asked for the content');
select is(public.session_file_place(pg_temp.who('02'), pg_temp.who('a2')), null, 'for that workshop only');
select is(public.session_file_place(pg_temp.who('03'), pg_temp.who('a1')), null, 'nobody else');
select is(pg_temp.sends('03', 'no121'), null, 'without it nothing is recorded');
select ok(pg_temp.sends('02', 'slides121') is not null, 'the slides are recorded');
select ok(pg_temp.sends('01', 'board121') is not null, 'and a picture for the text');
select ok(pg_temp.sends('01', 'else121', 'a2') is not null, 'and a file of another workshop');
select is(pg_temp.opens('02', 'slides121'), 'slides121', 'who writes the content opens it before it is saved');
select is(pg_temp.opens('06', 'slides121'), null, 'the instructor not yet');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000012102", "role": "authenticated"}';
select throws_ok('select public.session_file_opens(null, null)', '42501', null, 'the app can''t ask as the server');
select throws_ok('select public.session_files_unused(null, null)', '42501', null, 'nor throw away as it');
select ok(pg_temp.missing(), 'the content is missing');
select throws_ok($$ select public.save_workshop_sessions(pg_temp.who('a1'), null, '[]') $$, '42501', null, 'the content''s ticket doesn''t edit the sessions');
select lives_ok($$ select public.save_session_content(pg_temp.who('a1'), pg_temp.who('b1'), jsonb_build_object(
  'body', jsonb_build_array('{"k":"p","c":[{"t":"Three steps:"}]}'::jsonb, jsonb_build_object('k', 'picture', 'file', pg_temp.f('board121'))),
  'files', jsonb_build_array(jsonb_build_object('file', pg_temp.f('slides121'), 'pages', 31), '{"link":"https://github.com/wameedh/i2c"}'::jsonb))) $$, 'but writes a session''s text and files');
select ok(not pg_temp.missing(), 'and the content is there');
select throws_ok($$ select public.save_session_content(pg_temp.who('a1'), pg_temp.who('b1'), jsonb_build_object('files', jsonb_build_array(jsonb_build_object('file', pg_temp.f('else121'))))) $$,
  '22023', null, 'another workshop''s file isn''t attached');
select throws_ok($$ select public.save_session_content(pg_temp.who('a1'), pg_temp.who('b1'), '{"body":[{"k":"html","t":"x"}]}') $$, '22023', null, 'an unknown block isn''t kept');
select throws_ok($$ select public.save_session_content(pg_temp.who('a1'), pg_temp.who('a2'), '{"body":[]}') $$, 'P0002', null, 'nor a session that isn''t the workshop''s');
select is(public.workshop_editor(pg_temp.who('a1')) #> '{sessions,0,files,0}', jsonb_build_object('file', pg_temp.f('slides121'), 'pages', 31, 'name', 'slides121.pdf', 'mime', 'application/pdf', 'size', 5),
  'the editor lists a file with its name and size');
select is(public.workshop_editor(pg_temp.who('a1')) #>> '{sessions,0,body,0,c,0,t}', 'Three steps:', 'and the text');
select is(public.workshop_editor(pg_temp.who('a1')) #>> '{filled,content}', 'true', 'and says the part is filled');
select ok(not (public.workshop_editor(pg_temp.who('a1')) #> '{sessions,1}') ? 'body', 'a session without a text has none');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000012103", "role": "authenticated"}';
select throws_ok($$ select public.save_session_content(pg_temp.who('a1'), pg_temp.who('b1'), '{"body":[]}') $$, '42501', null, 'nobody else writes it');

-- An app from before, which doesn't know the text, saves the sessions.
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000012101", "role": "authenticated"}';
select lives_ok($$ select public.save_workshop_sessions(pg_temp.who('a1'), null, jsonb_build_array(
  jsonb_build_object('id', pg_temp.who('b1'), 'title', 'First again'), jsonb_build_object('title', 'New', 'body', '[{"k":"code","t":"x"}]'::jsonb))) $$, 'the sessions are saved');
select is(public.workshop_editor(pg_temp.who('a1')) #>> '{sessions,0,body,0,c,0,t}', 'Three steps:', 'what isn''t said about a text leaves it');
select is(public.workshop_editor(pg_temp.who('a1')) #>> '{sessions,1,body,0,t}', 'x', 'a new session comes with its text');

set local role service_role;
select is(pg_temp.opens('06', 'slides121'), 'slides121', 'its instructor opens what is attached');
select is(pg_temp.opens('04', 'slides121'), null, 'a draft''s files aren''t for participants');
reset role;
update public.workshops set published_at = now() where id = pg_temp.who('a1');
set local role service_role;
select is(pg_temp.opens('04', 'board121'), 'board121', 'posted, who was accepted opens them');
select is(pg_temp.opens('05', 'board121'), null, 'not before they were told');
select is(pg_temp.opens('03', 'board121'), null, 'nor anybody else');
select is(public.session_files_unused(pg_temp.who('03'), pg_temp.who('a1')), null, 'nobody else throws one away');
select is(public.session_files_unused(pg_temp.who('01'), pg_temp.who('a1'), array[pg_temp.f('slides121'), pg_temp.f('board121')]), '[]'::jsonb, 'those a session has are never unused');

set local role authenticated;
select public.save_workshop_sessions(pg_temp.who('a1'), null, jsonb_build_array(jsonb_build_object('id', pg_temp.who('b1'), 'files', '[]'::jsonb)));
set local role service_role;
select is(public.session_files_unused(pg_temp.who('01'), pg_temp.who('a1'), array[pg_temp.f('slides121'), pg_temp.f('board121'), pg_temp.f('else121')]) #>> '{0,file}', 'slides121', 'taken off, one goes to the trash');
select is((select string_agg(x ->> 'file', ' ' order by x ->> 'file') from jsonb_array_elements(public.workshop_delete(pg_temp.who('01'), pg_temp.who('a1'), false)) x), 'board121 slides121', 'deleting the workshop takes its sessions'' files');

select * from finish();
rollback;
