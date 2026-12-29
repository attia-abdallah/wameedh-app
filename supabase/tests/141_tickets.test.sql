-- pgTAP tests: tasks and tickets (P7.01 to P7.03, P7.12, P7.13): who opens one to whom, who
-- reads it, replies, taking it, following, Club tickets, the rules.
begin;
create extension if not exists pgtap with schema extensions;

select plan(73);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000991' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'opener99'), ('02', 'media99'), ('03', 'media99b'), ('04', 'board99'), ('05', 'visitor99'), ('06', 'rules99')) as u (n, name);
create function pg_temp.id(n text) returns uuid language sql immutable as $$ select ('00000000-0000-7000-8000-0000000991' || n)::uuid $$;
create function pg_temp.t(b text) returns uuid language sql stable security definer as $$ select id from public.titles where builtin = b $$;
insert into public.title_holders (person, title) values
  (pg_temp.id('01'), pg_temp.t('member')), (pg_temp.id('02'), pg_temp.t('media_team')), (pg_temp.id('02'), pg_temp.t('member')),
  (pg_temp.id('03'), pg_temp.t('media_team')), (pg_temp.id('04'), pg_temp.t('vice_president'));
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.id('06'), 'ticket_rules', true, true);
create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.id(who), 'role', 'authenticated')::text, true)
$$;
create table pg_temp.made (k text primary key, id uuid);
grant all on pg_temp.made to authenticated, service_role;
create function pg_temp.it(k text) returns uuid language sql stable as $$ select id from pg_temp.made m where m.k = it.k $$;

set local role anon;
select throws_ok('select public.tasks_list()', '42501', null, 'nobody signed in has tasks');
reset role;
set local role authenticated;

-- Opening one.
select pg_temp.i_am('01');
insert into pg_temp.made select 'media', public.save_task(jsonb_build_object('title', ' Pictures for Roboko ', 'body', 'The podium.', 'shown', true, 'follow', false,
  'due', '2026-12-12', 'to', jsonb_build_array(jsonb_build_object('title', pg_temp.t('media_team'))),
  'parts', '[{"id": "a", "kind": "checklist", "label": "Shot list", "items": [{"text": "The podium"}, {"text": "The final run"}]}, {"id": "b", "kind": "link", "url": "https://drive.google.com/x"}]'::jsonb));
select is(public.task_page(pg_temp.it('media')) ->> 'title', 'Pictures for Roboko', 'a member opens one to the Media team');
select is(public.tasks_list() -> 'mine', '[]'::jsonb, 'not followed, it isn''t in their own list');
select is(jsonb_array_length(public.tasks_list() -> 'opened'), 1, 'but in those they opened');
select throws_ok(format($$ select public.save_task('{"title": "x", "to": [{"title": "%s"}]}') $$, pg_temp.t('president')), '42501', null, 'not to the President');
select throws_ok(format($$ select public.save_task('{"title": " ", "to": [{"title": "%s"}]}') $$, pg_temp.t('media_team')), '22023', null, 'a title is needed');
select throws_ok($$ select public.save_task('{"title": "x", "to": []}') $$, '22023', null, 'and someone to open it to');
select throws_ok(format($$ select public.save_task('{"title": "x", "to": [{"title": "%s"}], "parts": [{"id": "a", "kind": "link", "url": "javascript:alert(1)"}]}') $$, pg_temp.t('media_team')), '22023', null, 'a link is an address');
insert into pg_temp.made select 'note', public.save_task(jsonb_build_object('title', 'Back up the albums', 'shown', true, 'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('01')))));
select is(public.task_page(pg_temp.it('note')) ->> 'shown', 'false', 'a note to oneself is never in Club tickets');
select is(jsonb_array_length(public.tasks_list() -> 'mine'), 1, 'and is in one''s own list');
insert into pg_temp.made select 'private', public.save_task(jsonb_build_object('title', 'Private', 'shown', false, 'follow', true, 'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02')))));
select is(jsonb_array_length(public.ticket_targets() -> 'titles'), 2, 'the titles a member can choose, among those someone holds');
select is(public.ticket_targets() ->> 'person', 'true', 'and any one person');

-- About a contact, and to several people.
reset role;
insert into public.contact_entries (id, kind, name, added_by) values (pg_temp.id('77'), 'person', 'Samir Haddad', pg_temp.id('03'));
insert into public.contact_shares (entry, person) values (pg_temp.id('77'), pg_temp.id('02'));
set local role authenticated;
insert into pg_temp.made select 'contact', public.save_task(jsonb_build_object('title', 'Components list', 'shown', false, 'follow', true,
  'about', jsonb_build_object('kind', 'contact', 'id', pg_temp.id('77'), 'name', 'Samir Haddad'),
  'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02')), jsonb_build_object('person', pg_temp.id('04')))));
select is(jsonb_array_length(public.task_page(pg_temp.it('contact')) -> 'to'), 2, 'one ticket goes to two people');
select is(public.task_page(pg_temp.it('contact')) -> 'about' ->> 'closed', 'true', 'the contact is named, and not opened by who doesn''t see it');
select pg_temp.i_am('02');
select is(public.task_page(pg_temp.it('contact')) -> 'about' -> 'closed', null, 'but by who does');
select is(public.tickets_about('contact', pg_temp.id('77')) -> 0 ->> 'title', 'Components list', 'the contact''s page lists it');
select pg_temp.i_am('05');
select is(public.tickets_about('contact', pg_temp.id('77')), '[]'::jsonb, 'only to who sees the ticket');
select pg_temp.i_am('01');
select lives_ok(format($$ select public.delete_task('%s') $$, pg_temp.it('contact')), 'deleted by who opened it');
select is(public.tickets_about('contact', pg_temp.id('77')), '[]'::jsonb, 'and gone from there');

-- An account without a title.
select pg_temp.i_am('05');
select is(public.ticket_targets() ->> 'person', 'false', 'without a title, no one person');
select throws_ok(format($$ select public.save_task('{"title": "x", "to": [{"person": "%s"}]}') $$, pg_temp.id('02')), '42501', null, 'nor by writing it');
select lives_ok(format($$ select public.save_task('{"title": "Hello", "to": [{"title": "%s"}]}') $$, pg_temp.t('board_member')), 'but the board');
select throws_ok(format($$ select public.task_page('%s') $$, pg_temp.it('media')), 'P0002', null, 'and reads nobody else''s');
select throws_ok('select public.club_tickets()', '42501', null, 'nor Club tickets');

-- The Media team.
select pg_temp.i_am('02');
select is((select count(*)::int from public.my_inbox() i, jsonb_array_elements(i -> 'notes') n where n ->> 'kind' = 'ticket'), 2, 'both tickets came to the Inbox');
select is(jsonb_array_length(public.tasks_list() -> 'mine'), 2, 'and are in the list');
select is(public.tasks_list() -> 'mine' -> 0 ->> 'unseen', 'true', 'not opened yet');
select lives_ok(format($$ select public.task_seen('%s') $$, pg_temp.it('media')), 'opening it');
select is((select count(*)::int from public.my_inbox() i, jsonb_array_elements(i -> 'notes') n where n ->> 'kind' = 'ticket' and not (n ->> 'read')::boolean), 1, 'reads its note');
select is(public.task_do(pg_temp.it('media'), 'take') ->> 'status', 'doing', 'taking it starts it');
select is(public.task_page(pg_temp.it('media')) -> 'taken' -> 0 ->> 'name', 'media99', 'by name');
select is(public.task_tick(pg_temp.it('media'), 'a', 1, true) -> 'parts' -> 0 -> 'items' -> 1 ->> 'on', 'true', 'ticks an item');
select throws_ok(format($$ select public.task_tick('%s', 'b', 0, true) $$, pg_temp.it('media')), '22023', null, 'a link has none');
select is(jsonb_array_length(public.task_reply(pg_temp.it('media'), 'Tonight') -> 'entries'), 2, 'a reply after "took it"');
select throws_ok(format($$ select public.task_reply('%s', '  ') $$, pg_temp.it('media')), '22023', null, 'not an empty one');
select throws_ok(format($$ select public.save_task('{"id": "%s", "title": "Mine now"}') $$, pg_temp.it('media')), '42501', null, 'changing it is for who opened it');
select throws_ok(format($$ select public.task_do('%s', 'hide') $$, pg_temp.it('media')), '42501', null, 'and hiding it');
select is(jsonb_array_length(public.task_add_people(pg_temp.it('private'), array[pg_temp.id('03')]) -> 'people'), 3, 'adds someone');

select pg_temp.i_am('03');
select is(public.tasks_list() -> 'mine' -> 1 ->> 'new', '1', 'the other of the team sees a new reply');
select is(public.task_page(pg_temp.it('private')) -> 'entries' -> 0 -> 'person' ->> 'name', 'media99b', 'and who added them to the private one');
select is(public.task_do(pg_temp.it('private'), 'unfollow') ->> 'follows', 'false', 'unfollows it');

-- The board.
select pg_temp.i_am('04');
select is((select jsonb_agg(x ->> 'title') from jsonb_array_elements(public.club_tickets()) x), '["Pictures for Roboko"]'::jsonb, 'Club tickets: the shown one, not the private one');
select throws_ok(format($$ select public.task_page('%s') $$, pg_temp.it('private')), 'P0002', null, 'which isn''t there for them');
select throws_ok(format($$ select public.task_reply('%s', 'Hi') $$, pg_temp.it('media')), '42501', null, 'reading isn''t being on it');
select is(public.task_do(pg_temp.it('media'), 'offer') ->> 'offered', 'true', 'offers to help');
select is(public.task_do(pg_temp.it('media'), 'withdraw') ->> 'offered', null, 'takes it back');
select is(public.task_do(pg_temp.it('media'), 'join') ->> 'on', 'true', 'joins it');
select is(public.task_status(pg_temp.it('media'), 'done') ->> 'done', to_char(now() at time zone 'Africa/Algiers', 'YYYY-MM-DD'), 'marks it done');
select is(jsonb_array_length(public.club_tickets(true)), 1, 'then it is under Done');

select pg_temp.i_am('01');
select is(jsonb_array_length(public.tasks_list() -> 'opened'), 3, 'three opened');
select is((select count(*)::int from public.my_inbox() i, jsonb_array_elements(i -> 'notes') n where n -> 'data' ->> 'what' = 'offer'), 1, 'who opened it heard of the offer');

-- Files.
reset role;
set local role service_role;
insert into pg_temp.made select 'file', public.task_file_add(pg_temp.id('01'), '{"drive_id": "d99a", "name": "podium.jpg", "mime": "image/jpeg", "size": 2100000}');
insert into pg_temp.made select 'part', public.task_file_add(pg_temp.id('01'), '{"drive_id": "d99b", "name": "Shot list.pdf", "mime": "application/pdf", "size": 180000}');
select is(public.task_file_opens(pg_temp.id('01'), pg_temp.it('file')), true, 'who sent a file opens it');
select is(public.task_file_opens(pg_temp.id('02'), pg_temp.it('file')), false, 'nobody else yet');
reset role;
set local role authenticated;
select pg_temp.i_am('02');
select throws_ok(format($$ select public.task_reply('%s', '', array['%s']::uuid[]) $$, pg_temp.it('media'), pg_temp.it('file')), '22023', null, 'nor sends it as theirs');
select pg_temp.i_am('01');
select is(public.task_reply(pg_temp.it('media'), '', array[pg_temp.it('file')]) -> 'entries' -> -1 -> 'files' -> 0 ->> 'name', 'podium.jpg', 'a reply can be only a file');
select lives_ok(format($$ select public.save_task('{"id": "%s", "title": "Pictures", "parts": [{"id": "f", "kind": "file", "file": "%s"}]}') $$, pg_temp.it('media'), pg_temp.it('part')), 'a file as a part');
select is(public.task_page(pg_temp.it('media')) -> 'parts' -> 0 -> 'of' ->> 'size', '180000', 'with its size');
select throws_ok(format($$ select public.task_file_opens('%s', '%s') $$, pg_temp.id('01'), pg_temp.it('file')), '42501', null, 'only the server asks about files');
reset role;
set local role service_role;
select is(public.task_file_opens(pg_temp.id('02'), pg_temp.it('file')), true, 'then the ticket''s people open it');
select is(public.task_file_opens(pg_temp.id('05'), pg_temp.it('file')), false, 'and nobody else');
reset role;
set local role authenticated;
select pg_temp.i_am('01');

-- Deleting it.
select lives_ok(format($$ select public.delete_task('%s') $$, pg_temp.it('media')), 'who opened it deletes it');
select is((select count(*)::int from public.my_inbox() i, jsonb_array_elements(i -> 'notes') n where n ->> 'kind' = 'ticket' and n -> 'data' ->> 'task' = pg_temp.it('media')::text), 0, 'with its notes');
select throws_ok(format($$ select public.delete_task('%s') $$, pg_temp.it('media')), 'P0002', null, 'once');

reset role;
set local role service_role;
select is(jsonb_array_length(public.task_files_unused(pg_temp.id('05'))), 2, 'its files go to the trash');
select public.task_files_unused(pg_temp.id('05'), array[pg_temp.it('file'), pg_temp.it('part')], true);
select is(jsonb_array_length(public.task_files_unused(pg_temp.id('05'))), 0, 'once');
reset role;
set local role authenticated;
select pg_temp.i_am('01');

-- The rules.
select throws_ok('select public.ticket_rules()', '42501', null, 'the rules need their power');
select pg_temp.i_am('06');
select is(jsonb_array_length(public.ticket_rules() -> 'targets'), 8, 'the titles tickets go to');
select throws_ok(format($$ select public.save_ticket_rules('{}', '[{"opener": null, "target": "%s"}]') $$, pg_temp.t('president')), '22023', null, 'only to one of them');
select lives_ok(format($$ select public.save_ticket_rules(array['%s']::uuid[], '[{"opener": null, "target": "%s"}, {"opener": null, "target": null}]') $$, pg_temp.t('president'), pg_temp.t('president')), 'changes them');
select is(jsonb_array_length(public.ticket_rules() -> 'rules'), 2, 'and only these are left');
select pg_temp.i_am('05');
select is(public.ticket_targets() ->> 'person', 'true', 'at once');
reset role;

-- An album in a ticket says how many of its pictures the reader sees, not how many there are.
insert into public.person_powers (person, power, can_view, can_edit) values (pg_temp.id('02'), 'pictures', true, true);
insert into public.files (id, drive_id, name, mime, size, purpose) values
  (pg_temp.id('a1'), 'drive-99a1', '1.jpg', 'image/jpeg', 10, 'media'), (pg_temp.id('a2'), 'drive-99a2', '2.jpg', 'image/jpeg', 10, 'media');
insert into public.media_albums (id, kind, name, day) values (pg_temp.id('b1'), 'event', 'Roboko', '2026-12-01');
insert into public.media_items (album, file, kind, shared_with, rating) values
  (pg_temp.id('b1'), pg_temp.id('a1'), 'picture', 'album', 'A'), (pg_temp.id('b1'), pg_temp.id('a2'), 'picture', 'media', 'A');
set local role authenticated;
select pg_temp.i_am('02');
insert into pg_temp.made select 'album', public.save_task(jsonb_build_object('title', 'Captions', 'shown', false, 'to', jsonb_build_array(jsonb_build_object('person', pg_temp.id('02'))),
  'parts', jsonb_build_array(jsonb_build_object('id', 'a', 'kind', 'pictures', 'album', pg_temp.id('b1'), 'name', 'Roboko'))));
select is(public.task_page(pg_temp.it('album')) #>> '{parts,0,pictures}', '2', 'the media team sees both');
select public.task_add_people(pg_temp.it('album'), array[pg_temp.id('01')]);
select pg_temp.i_am('01');
select is(public.task_page(pg_temp.it('album')) #>> '{parts,0,pictures}', '1', 'another only the one shared with everyone');
reset role;

select * from finish();
rollback;
