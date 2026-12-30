-- pgTAP tests: meetings (P7.14): who calls one, who is invited and told, who sees it, what is
-- added, who came, closing it to everyone.
begin;
create extension if not exists pgtap with schema extensions;

select plan(58);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000142' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'caller142'), ('02', 'media142'), ('03', 'media142b'), ('04', 'board142'), ('05', 'visitor142'), ('06', 'member142')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000142' || n)::uuid $$;
create function pg_temp.t(b text) returns uuid language sql stable security definer as $$ select id from public.titles where builtin = b $$;
insert into public.title_holders (person, title) values
  (pg_temp.id('01'), pg_temp.t('chairman')), (pg_temp.id('02'), pg_temp.t('media_team')), (pg_temp.id('03'), pg_temp.t('media_team')),
  (pg_temp.id('04'), pg_temp.t('external_relations')), (pg_temp.id('06'), pg_temp.t('member'));
create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.id(who), 'role', 'authenticated')::text, true)
$$;
create function pg_temp.says(w text) returns jsonb language sql immutable as $$ select jsonb_build_array(jsonb_build_object('k', 'p', 'c', jsonb_build_array(jsonb_build_object('t', w)))) $$;
create table pg_temp.made (k text primary key, id uuid);
grant all on pg_temp.made to authenticated, service_role;
create function pg_temp.it(k text) returns uuid language sql stable as $$ select id from pg_temp.made m where m.k = it.k $$;
create function pg_temp.today(plus int default 0) returns text language sql stable as $$ select ((now() at time zone 'Africa/Algiers')::date + plus)::text $$;
create function pg_temp.one(plus jsonb default '{}') returns jsonb language sql stable as $$
  select jsonb_build_object('title', ' Media team ', 'day', pg_temp.today(3), 'time', '18:00', 'place', 'Club room',
    'to', jsonb_build_array(jsonb_build_object('title', pg_temp.t('media_team')))) || plus $$;
create function pg_temp.told(who text) returns text language sql stable security definer as $$
  select string_agg(n.data ->> 'what', ',' order by n.created_at) from public.inbox_notes n where n.person = pg_temp.id(who) and n.kind = 'meeting' and n.read_at is null $$;

set local role anon;
select throws_ok('select public.meetings_list()', '42501', null, 'nobody signed in has meetings');
reset role;
set local role authenticated;
select throws_ok('select * from public.meetings', '42501', null, 'nobody reads the table itself');

select pg_temp.i_am('06');
select is(public.meetings_list(), '{"call": false, "upcoming": [], "history": []}'::jsonb, 'a member calls none');
select throws_ok($$ select public.save_meeting(pg_temp.one()) $$, '42501', null, 'without the power');
select throws_ok('select public.meeting_titles()', '42501', null, 'nor lists who holds what');

-- Calling one.
select pg_temp.i_am('01');
select is(public.meetings_list() ->> 'call', 'true', 'the Chairman calls meetings');
select ok(public.meeting_titles() @> jsonb_build_array(jsonb_build_object('builtin', 'media_team')), 'and sees the titles to invite');
select throws_ok($$ select public.save_meeting(pg_temp.one('{"place": " "}')) $$, '22023', null, 'a place is needed');
select throws_ok($$ select public.save_meeting(pg_temp.one('{"to": []}')) $$, '22023', null, 'and people');
select throws_ok($$ select public.save_meeting(pg_temp.one('{"day": "x"}')) $$, '22023', null, 'and a real day');
select throws_ok($$ select public.save_meeting(pg_temp.one(jsonb_build_object('day', pg_temp.today(-1)))) $$, '22023', null, 'that isn''t over');
insert into pg_temp.made select 'media', public.save_meeting(pg_temp.one());
select is(public.meetings_list() #>> '{upcoming,0,title}', 'Media team', 'called, it is to come');
select is(public.meetings_list() #>> '{upcoming,0,invited}', '2', 'for the two who hold the title');
select is(public.meeting_page(pg_temp.it('media')) #>> '{to,0,people}', '2', 'said with the title');
select is(pg_temp.told('02'), 'invited', 'they are told');
select is(pg_temp.told('01'), null, 'the one who called it isn''t');

-- Who sees it.
select pg_temp.i_am('02');
select is(jsonb_array_length(public.meetings_list() -> 'upcoming'), 1, 'someone invited sees it');
select throws_ok(format($$ select public.save_meeting(pg_temp.one('{"id": "%s"}')) $$, pg_temp.it('media')), '42501', null, 'but doesn''t change it');
select throws_ok(format($$ select public.meeting_shown_to('%s', 'members') $$, pg_temp.it('media')), '42501', null, 'nor who sees it');
select throws_ok(format($$ select public.delete_meeting('%s') $$, pg_temp.it('media')), '42501', null, 'nor cancels it');
select pg_temp.i_am('04');
select throws_ok(format($$ select public.meeting_page('%s') $$, pg_temp.it('media')), 'P0002', null, 'the board doesn''t, at first');
select pg_temp.i_am('01');
select public.meeting_shown_to(pg_temp.it('media'), 'board');
select pg_temp.i_am('04');
select is(public.meeting_page(pg_temp.it('media')) ->> 'title', 'Media team', 'then it does');
select throws_ok(format($$ select public.meeting_add('%s', pg_temp.says('x')) $$, pg_temp.it('media')), '42501', null, 'without adding to it');
select pg_temp.i_am('06');
select throws_ok(format($$ select public.meeting_page('%s') $$, pg_temp.it('media')), 'P0002', null, 'a member not yet');
select pg_temp.i_am('01');
select public.meeting_shown_to(pg_temp.it('media'), 'members');
select pg_temp.i_am('06');
select lives_ok(format($$ select public.meeting_page('%s') $$, pg_temp.it('media')), 'every member now');
select pg_temp.i_am('05');
select throws_ok(format($$ select public.meeting_page('%s') $$, pg_temp.it('media')), 'P0002', null, 'never someone with no title');

-- Changing it.
select pg_temp.i_am('01');
select public.save_meeting(pg_temp.one(jsonb_build_object('id', pg_temp.it('media'), 'place', 'Room B12')));
select is(pg_temp.told('02'), 'invited', 'an invitation not read yet stays one');
reset role;
select is((select data ->> 'place' from public.inbox_notes where person = pg_temp.id('02') and kind = 'meeting'), 'Room B12', 'with the new place');
update public.inbox_notes set read_at = now() where person = pg_temp.id('02');
set local role authenticated;
select public.save_meeting(pg_temp.one(jsonb_build_object('id', pg_temp.it('media'), 'place', 'Club room',
  'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02')), jsonb_build_object('person', pg_temp.id('04'))))));
select is(pg_temp.told('02'), 'moved', 'read, it says it moved');
select is(pg_temp.told('04'), 'invited', 'someone new is invited');
select is(pg_temp.told('03'), null, 'and nothing is left for who isn''t any more');

-- Adding to it.
select pg_temp.i_am('02');
select throws_ok(format($$ select public.meeting_add('%s', '[]') $$, pg_temp.it('media')), '22023', null, 'nothing isn''t added');
select is(public.meeting_add(pg_temp.it('media'), pg_temp.says('Bus prices')) #>> '{added,0,body,0,c,0,t}', 'Bus prices', 'someone invited adds to it');
select pg_temp.i_am('04');
select throws_ok(format($$ select public.meeting_take_off('%s') $$, public.meeting_page(pg_temp.it('media')) #>> '{added,0,id}'), '42501', null, 'another doesn''t take it off');
select throws_ok(format($$ select public.meeting_came('%s', '{}') $$, pg_temp.it('media')), '22023', null, 'nobody came before it begins');
select throws_ok(format($$ select public.meeting_report('%s', pg_temp.says('x')) $$, pg_temp.it('media')), '22023', null, 'nor is there a report');
reset role;
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values (pg_temp.id('f1'), 'drive-142', 'prices.pdf', 'application/pdf', 10, 'task_file', pg_temp.id('02'));
insert into public.task_files (file) values (pg_temp.id('f1'));
set local role authenticated;
select pg_temp.i_am('02');
select is(public.meeting_add(pg_temp.it('media'), '[]', array[pg_temp.id('f1')]) #>> '{added,1,files,0,name}', 'prices.pdf', 'and a file');
reset role;
set local role service_role;
select ok(public.task_file_opens(pg_temp.id('04'), pg_temp.id('f1')), 'opened by who reads the meeting');
select ok(not public.task_file_opens(pg_temp.id('05'), pg_temp.id('f1')), 'and by nobody else');
select is(public.task_files_unused(pg_temp.id('02'), array[pg_temp.id('f1')]), '[]'::jsonb, 'it isn''t loose');
reset role;

-- Held.
update public.meetings set day = pg_temp.today(-1)::date where id = pg_temp.it('media');
set local role authenticated;
select pg_temp.i_am('02');
select is(jsonb_path_query_array(public.meeting_came(pg_temp.it('media'), array[pg_temp.id('04')]), '$.people[*] ? (@.came == true).name'), '["board142"]'::jsonb, 'someone invited says who came');
select throws_ok(format($$ select public.meeting_report('%s', '[]') $$, pg_temp.it('media')), '22023', null, 'a report needs words');
select throws_ok(format($$ select public.meeting_report('%s', '[{"k": "nothing"}]') $$, pg_temp.it('media')), '22023', null, 'that the app knows');
select is(public.meeting_report(pg_temp.it('media'), pg_temp.says('The bus is booked')) #>> '{report,0,c,0,t}', 'The bus is booked', 'someone invited writes the report');
select is(jsonb_path_query_array(public.meeting_page(pg_temp.it('media')), '$.people[*] ? (@.came == true).name'), '["board142"]'::jsonb, 'without a word on who came, that stays');
select is(jsonb_array_length(jsonb_path_query_array(public.meeting_report(pg_temp.it('media'), pg_temp.says('The bus is booked'), '{}'), '$.people[*] ? (@.came == true)')), 0, 'and with one it follows');
select ok(public.meeting_page(pg_temp.it('media')) ->> 'report_on' is not null, 'with when it was written');
select is((select x ->> 'words' from jsonb_array_elements(public.meetings_list() -> 'history' || (public.meetings_list() -> 'upcoming')) x where x ->> 'id' = pg_temp.it('media')::text), 'The bus is booked', 'its words are found from the list');
select ok((public.meetings_list() -> 'history' || (public.meetings_list() -> 'upcoming')) @> '[{"reported": true}]', 'which says there is one');
select is(public.meeting_came(pg_temp.it('media'), array[pg_temp.id('04')]) ->> 'reported', 'true', 'changing who came keeps the report');
select is(jsonb_array_length(public.meetings_list() -> 'history'), 1, 'over, it is in the history');
select pg_temp.i_am('01');
select throws_ok(format($$ select public.delete_meeting('%s') $$, pg_temp.it('media')), '22023', null, 'where it stays');

-- Closed to everyone.
select is(public.meeting_shown_to(pg_temp.it('media'), 'nobody') #>> '{closed_by,name}', 'caller142', 'closed, it says by whom');
select is(public.meeting_page(pg_temp.it('media')) -> 'people', null, 'and nothing else of what is in it');
select pg_temp.i_am('02');
select throws_ok(format($$ select public.meeting_page('%s') $$, pg_temp.it('media')), 'P0002', null, 'also to who came');
select is(jsonb_array_length(public.meetings_list() -> 'history'), 0, 'nor is it in their list');
select pg_temp.i_am('01');
select is(public.meeting_shown_to(pg_temp.it('media'), 'invited') -> 'closed_by', null, 'opened again');

-- Cancelled.
insert into pg_temp.made select 'next', public.save_meeting(pg_temp.one());
select public.delete_meeting(pg_temp.it('next'));
select is(pg_temp.told('03'), 'cancelled', 'its people are told');
reset role;

select * from finish();
rollback;
