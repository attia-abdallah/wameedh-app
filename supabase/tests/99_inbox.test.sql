-- pgTAP tests: Inbox (P2.14): a person reads their own notes, marks them read, and nobody
-- else can.
begin;
create extension if not exists pgtap with schema extensions;

select plan(17);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000099' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'reader99'), ('02', 'writer99'), ('03', 'other99')) as u (n, name);
insert into public.inbox_notes (id, person, kind, data, created_at) values
  ('00000000-0000-7000-8000-000000009911', '00000000-0000-7000-8000-000000009901', 'title_given',
   '{"by": "00000000-0000-7000-8000-000000009902", "titles": [{"name": "Mentor", "builtin": "mentor"}]}', '2026-12-08 08:12+00'),
  ('00000000-0000-7000-8000-000000009912', '00000000-0000-7000-8000-000000009901', 'message',
   '{"batch": "x", "by_email": true, "emailed": true, "tone": "note", "title": "Bring a laptop", "body": [{"t": "With KiCad."}], "from_name": "Lina"}', '2026-12-08 23:30+00'),
  ('00000000-0000-7000-8000-000000009913', '00000000-0000-7000-8000-000000009903', 'handover_set', '{"year": 2027}', now());

create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', '00000000-0000-7000-8000-0000000099' || who, 'role', 'authenticated')::text, true)
$$;
grant execute on function pg_temp.i_am(text) to authenticated;

set local role anon;
select throws_ok('select public.my_inbox()', '42501', null, 'nobody signed in reads no Inbox');
select throws_ok('select public.inbox_unread()', '42501', null, 'nor its count');
reset role;

set local role authenticated;
select pg_temp.i_am('01');
select is(public.inbox_unread(), 2, 'the bell counts mine');
select is(jsonb_array_length(public.my_inbox() -> 'notes'), 2, 'my notes, not others''');
select is(public.my_inbox() -> 'notes' -> 0 ->> 'kind', 'message', 'the newest first');
select is(public.my_inbox() -> 'notes' -> 0 ->> 'day', '2026-12-09', 'the day it is in Algiers');
select is(public.my_inbox() -> 'notes' -> 0 ->> 'time', '00:30', 'and the time');
select is(public.my_inbox() -> 'notes' -> 0 -> 'data' ->> 'by_name', 'Lina', 'who sent it');
select ok(not (public.my_inbox() -> 'notes' -> 0 -> 'data') ?| array['batch', 'by_email', 'emailed'], 'not how it was sent');
select is(public.my_inbox() -> 'notes' -> 1 -> 'data' ->> 'by_name', 'writer99', 'who gave the title, by name');
select is(public.read_note('00000000-0000-7000-8000-000000009912'), 1, 'one read, one left');
select is(public.my_inbox() -> 'notes' -> 0 ->> 'read', 'true', 'and it says so');
select throws_ok($$ select public.read_note('00000000-0000-7000-8000-000000009913') $$, 'P0002', null, 'not someone else''s');
select throws_ok($$ select public.my_inbox('00000000-0000-7000-8000-000000009913') $$, 'P0002', null, 'nor from someone else''s');
reset role;

-- 60 at the same moment, as a notification to many leaves them.
insert into public.inbox_notes (person, kind, data, created_at)
select '00000000-0000-7000-8000-000000009903', 'message', jsonb_build_object('title', n), '2026-01-01' from generate_series(1, 60) n;
set local role authenticated;
select pg_temp.i_am('03');
select is(public.my_inbox() ->> 'older', 'true', 'a page of 50, and older ones');
select is(jsonb_array_length(public.my_inbox((public.my_inbox() -> 'notes' -> 49 ->> 'id')::uuid) -> 'notes'), 11, 'the rest after it');
select is(public.my_inbox((public.my_inbox() -> 'notes' -> 49 ->> 'id')::uuid) ->> 'older', 'false', 'and no more');

select * from finish();
rollback;
