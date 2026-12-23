-- pgTAP tests: all the workshops as boxes (P1.01), and deleting a posted one (P1.12), 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(33);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000074' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'maker74'), ('02', 'went74'), ('03', 'other74')) as u (n, name);
insert into public.workshops (id, name, summary, description, audience, created_by, published_at)
select ('00000000-0000-7000-8000-0000000074a' || n)::uuid, name, 'In short', 'At length', audience::jsonb, '00000000-0000-7000-8000-000000007401', published
from (values (1, 'Later 74', null, now()), (2, 'Soon 74', null, now()), (3, 'Over 74', null, now()), (4, 'Someday 74', null, now()),
             (5, 'Draft 74', null, null)) as v (n, name, audience, published);
insert into public.workshop_sessions (id, workshop, position, day, starts) values
  ('00000000-0000-7000-8000-0000000074b1', '00000000-0000-7000-8000-0000000074a1', 1, current_date + 9, '10:00'),
  ('00000000-0000-7000-8000-0000000074b2', '00000000-0000-7000-8000-0000000074a2', 1, current_date - 2, '14:00'),
  ('00000000-0000-7000-8000-0000000074b3', '00000000-0000-7000-8000-0000000074a2', 2, current_date + 3, '14:00'),
  ('00000000-0000-7000-8000-0000000074b4', '00000000-0000-7000-8000-0000000074a3', 1, current_date - 5, '14:00');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007403", "role": "authenticated"}';
select is(jsonb_path_query_array(public.workshops_all(), '$[*].name ? (@ like_regex " 74$")'),
  '["Soon 74", "Later 74", "Someday 74", "Over 74"]'::jsonb, 'next first, no day after, what is over last');
select is(jsonb_path_query_first(public.workshops_all(), '$[*] ? (@.name == "Soon 74").sessions.size()'), '2'::jsonb, 'with its sessions');
select is(jsonb_path_query_first(public.workshops_all(), '$[*] ? (@.name == "Over 74").status'), '"past"'::jsonb, 'and where it stands');
select ok(not jsonb_path_exists(public.workshops_all(), '$[*].description'), 'the description waits for its page');
reset role;
update public.workshops set archived = true, in_past = false where id = '00000000-0000-7000-8000-0000000074a3';
insert into public.workshop_applications (workshop, person, answers) values
  ('00000000-0000-7000-8000-0000000074a2', '00000000-0000-7000-8000-000000007402',
   '{"q1": ["00000000-0000-7000-8000-0000000074d1"], "q2": "00000000-0000-7000-8000-0000000074d2", "q3": "4"}');
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000074d1', 'cv-74', 'cv.pdf', 'application/pdf', 10, 'application_file', '00000000-0000-7000-8000-000000007402'),
  -- Someone else's file, only named in an answer.
  ('00000000-0000-7000-8000-0000000074d2', 'theirs-74', 'theirs.pdf', 'application/pdf', 10, 'application_file', '00000000-0000-7000-8000-000000007403'),
  ('00000000-0000-7000-8000-0000000074d3', 'picture-74', 'a.jpg', 'image/jpeg', 10, 'media', null);
insert into public.media_items (id, album, session, file, kind)
select '00000000-0000-7000-8000-0000000074e1', a.id, '00000000-0000-7000-8000-0000000074b2', '00000000-0000-7000-8000-0000000074d3', 'picture'
  from public.media_albums a where a.workshop = '00000000-0000-7000-8000-0000000074a2';

set local role authenticated;
select ok(not jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Over 74")'), 'not one hidden from Past');
select ok(not public.workshop_page('00000000-0000-7000-8000-0000000074a2') ? 'pictures', 'its page waits for a picture to be reviewed');
reset role;
update public.media_items set rating = 'A' where id = '00000000-0000-7000-8000-0000000074e1';
set local role authenticated;
select is(public.workshop_page('00000000-0000-7000-8000-0000000074a2') -> 'pictures',
  '{"n": 1, "videos": 0, "strip": [{"id": "00000000-0000-7000-8000-0000000074e1", "kind": "picture"}]}'::jsonb, 'its page shows its pictures');
select ok(not public.workshop_page('00000000-0000-7000-8000-0000000074a1') ? 'pictures', 'and nothing when it has none');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007402", "role": "authenticated"}';
select is(jsonb_path_query_first(public.workshops_all(), '$[*] ? (@.name == "Soon 74").applied'), '"sent"'::jsonb, 'and whether I applied');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007401", "role": "authenticated"}';
select is(public.workshop_editor('00000000-0000-7000-8000-0000000074a2') ->> 'applied', '1', 'the editor says how many applied');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000074a2') ->> 'pictures', '1', 'and how many pictures it has');
-- A ticket already sent goes to one more person: only they are told.
select lives_ok($$ select public.send_workshop_tickets('00000000-0000-7000-8000-0000000074a5',
  '[{"part": "artwork", "people": ["00000000-0000-7000-8000-000000007402"]}]') $$, 'a ticket to one person');
select lives_ok($$ select public.send_workshop_tickets('00000000-0000-7000-8000-0000000074a5',
  '[{"part": "artwork", "people": ["00000000-0000-7000-8000-000000007402", "00000000-0000-7000-8000-000000007403"]}]') $$, 'then to someone else too');
reset role;
select is((select jsonb_object_agg(right(person::text, 2), n) from (select person, count(*) n from public.inbox_notes
  where kind = 'workshop_ticket' and data ->> 'workshop' = '00000000-0000-7000-8000-0000000074a5' group by person) x),
  '{"02": 1, "03": 1}'::jsonb, 'who had it isn''t told twice');
set local role authenticated;
select public.send_workshop_tickets('00000000-0000-7000-8000-0000000074a5',
  '[{"part": "artwork", "people": ["00000000-0000-7000-8000-000000007402", "00000000-0000-7000-8000-000000007403"]}]');
reset role;
select is((select count(*)::int from public.inbox_notes
  where kind = 'workshop_ticket' and data ->> 'workshop' = '00000000-0000-7000-8000-0000000074a5'), 4, 'sent again, both are');
set local role authenticated;
select throws_ok($$ select public.workshop_delete('00000000-0000-7000-8000-000000007401', '00000000-0000-7000-8000-0000000074a2', true) $$,
  '42501', null, 'only the server deletes');
set local role anon;
set local request.jwt.claims = '{"role": "anon"}';
select ok(not jsonb_path_exists(public.workshops_all(), '$[*] ? (@.name == "Soon 74")'), 'a visitor sees only what is for anyone');

set local role service_role;
select is(public.workshop_delete('00000000-0000-7000-8000-000000007403', '00000000-0000-7000-8000-0000000074a2', false), null, 'not by someone else');
select is(public.workshop_delete('00000000-0000-7000-8000-000000007401', '00000000-0000-7000-8000-0000000074a2', false),
  '[{"file": "cv-74"}]'::jsonb, 'first its files: what the applicant sent, nobody else''s');
reset role;
select is((select count(*)::int from public.workshops where id = '00000000-0000-7000-8000-0000000074a2'), 1, 'asking deletes nothing');
set local role service_role;
select is(public.workshop_delete('00000000-0000-7000-8000-000000007401', '00000000-0000-7000-8000-0000000074a2', true), '[]'::jsonb, 'then it goes');
select is(public.workshop_delete('00000000-0000-7000-8000-000000007401', '00000000-0000-7000-8000-0000000074a2', false), '[]'::jsonb, 'already gone is fine');
reset role;
select is((select count(*)::int from public.workshops where id = '00000000-0000-7000-8000-0000000074a2'), 0, 'no workshop');
select is((select count(*)::int from public.workshop_applications where person = '00000000-0000-7000-8000-000000007402'), 0, 'no applications');
select is((select array_agg(drive_id order by drive_id) from public.files where drive_id like '%-74'), array['picture-74', 'theirs-74'], 'the applicant''s file only');
select is((select a.kind || ', ' || a.name || ', ' || (a.day = current_date + 3) from public.media_albums a join public.media_items i on i.album = a.id
  where i.id = '00000000-0000-7000-8000-0000000074e1'), 'event, Soon 74, true', 'its pictures stay, in an album of its name');
select is((select shared_with from public.media_items where id = '00000000-0000-7000-8000-0000000074e1'), 'album', 'seen as before when it was for every account');

-- One only some could see, and a draft with pictures.
update public.workshops set audience = '{"see": {"mode": "members"}, "apply": {"mode": "members"}}' where id = '00000000-0000-7000-8000-0000000074a1';
insert into public.files (id, drive_id, name, mime, size, purpose) values
  ('00000000-0000-7000-8000-0000000074d4', 'picture-74-b', 'b.jpg', 'image/jpeg', 10, 'media'),
  ('00000000-0000-7000-8000-0000000074d5', 'picture-74-c', 'c.jpg', 'image/jpeg', 10, 'media');
insert into public.media_items (id, album, file, kind)
select v.i::uuid, a.id, v.f::uuid, 'picture' from public.media_albums a join (values
  ('00000000-0000-7000-8000-0000000074a1', '00000000-0000-7000-8000-0000000074e4', '00000000-0000-7000-8000-0000000074d4'),
  ('00000000-0000-7000-8000-0000000074a5', '00000000-0000-7000-8000-0000000074e5', '00000000-0000-7000-8000-0000000074d5')) v (w, i, f)
  on a.workshop = v.w::uuid;
set local role service_role;
select is(public.workshop_delete('00000000-0000-7000-8000-000000007401', '00000000-0000-7000-8000-0000000074a1', true), '[]'::jsonb, 'one for members');
select is(public.workshop_delete('00000000-0000-7000-8000-000000007401', '00000000-0000-7000-8000-0000000074a5', true), '[]'::jsonb, 'a draft with pictures too');
reset role;
select is((select shared_with from public.media_items where id = '00000000-0000-7000-8000-0000000074e4'), 'media', 'its pictures don''t open to everyone');
select is((select shared_with from public.media_items where id = '00000000-0000-7000-8000-0000000074e5'), 'media', 'nor the draft''s');
select is((select count(*)::int from public.media_albums a join public.media_items i on i.album = a.id
  where i.id::text like '00000000-0000-7000-8000-0000000074e_' and a.workshop is null), 3, 'every picture kept');
select is((select count(*)::int from public.media_albums where workshop = '00000000-0000-7000-8000-0000000074a3'), 1, 'the others keep their album');

select * from finish();
rollback;
