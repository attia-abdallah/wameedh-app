-- pgTAP tests for a question for everyone in a meeting (P7.14).
begin;
create extension if not exists pgtap with schema extensions;
select plan(17);

-- 1 called it, 2 and 3 are invited, 4 is a member who may read it, 5 is outside.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000183' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '183@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 5) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000183' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.m() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000183a1'::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
create function pg_temp.q() returns uuid language sql as $$
  select (x ->> 'id')::uuid from jsonb_array_elements(public.meeting_page(pg_temp.m()) -> 'added') x limit 1 $$;
insert into public.title_holders (person, title) select pg_temp.p(4), id from public.titles where builtin = 'board_member';
insert into public.meetings (id, title, day, starts, place, called_by, seen_by) values (pg_temp.m(), 'Board', '2030-01-05', '18:00', 'Club room', pg_temp.p(1), 'members');
insert into public.meeting_people (meeting, person) values (pg_temp.m(), pg_temp.p(2)), (pg_temp.m(), pg_temp.p(3));

set local role authenticated;
select pg_temp.me(5);
select throws_ok($$select public.meeting_ask(pg_temp.m(), '{"kind": "short", "label": {"en": "Who?"}}')$$, 'P0002', null, 'not for who can''t see it');
select pg_temp.me(4);
select throws_ok($$select public.meeting_ask(pg_temp.m(), '{"kind": "short", "label": {"en": "Who?"}}')$$, '42501', null, 'nor for who only reads it');
select pg_temp.me(2);
select throws_ok($$select public.meeting_ask(pg_temp.m(), '{"kind": "file", "label": {"en": "Send it"}}')$$, '22023', null, 'files are added another way');
select throws_ok($$select public.meeting_ask(pg_temp.m(), '{"kind": "short", "label": {"fr": "Qui ?"}}')$$, '22023', null, 'its English words are needed');
select throws_ok($$select public.meeting_ask(pg_temp.m(), '{"kind": "choice", "label": {"en": "When?"}, "settings": {"choices": [{"value": "c1", "en": "Sat"}]}}')$$, '22023', null, 'two choices');
select is(jsonb_array_length(public.meeting_ask(pg_temp.m(), '{"kind": "choice", "label": {"en": "When?"}, "settings": {"choices": [{"value": "c1", "en": "Sat"}, {"value": "c2", "en": "Sun"}]}}') -> 'added'), 1, 'asked');
select is((public.meeting_page(pg_temp.m()) -> 'added' -> 0 -> 'question' ->> 'id')::uuid, pg_temp.q(), 'the question goes by what was added');
reset role;
select is((select count(*)::int from public.inbox_notes where kind = 'meeting' and data ->> 'what' = 'added' and person in (pg_temp.p(1), pg_temp.p(3))), 2, 'the others are told');

set local role authenticated;
select pg_temp.me(3);
select is(public.meeting_answer(pg_temp.q(), '"c1"') -> 'added' -> 0 -> 'my', '"c1"'::jsonb, 'answered');
select is(public.meeting_answer(pg_temp.q(), '"c2"') -> 'added' -> 0 -> 'answers', '[{"name": "Guest 3", "answer": "c2"}]'::jsonb, 'changed');
select pg_temp.me(1);
select is(jsonb_array_length(public.meeting_answer(pg_temp.q(), '"c1"') -> 'added' -> 0 -> 'answers'), 2, 'who called it answers too');
select pg_temp.me(4);
select ok(jsonb_array_length(public.meeting_page(pg_temp.m()) -> 'added' -> 0 -> 'answers') = 2
  and not public.meeting_page(pg_temp.m()) -> 'added' -> 0 ? 'my', 'who reads it sees the answers');
select throws_ok($$select public.meeting_answer(pg_temp.q(), '"c1"')$$, '42501', null, 'but doesn''t answer');
select throws_ok($$select * from public.meeting_answers$$, '42501', null, 'nobody reads the table');
select pg_temp.me(3);
select is(jsonb_array_length(public.meeting_answer(pg_temp.q(), '""') -> 'added' -> 0 -> 'answers'), 1, 'taken back');
select pg_temp.me(2);
select lives_ok($$select public.meeting_take_off(pg_temp.q())$$, 'taken off by who asked');
reset role;
select is((select count(*)::int from public.meeting_answers), 0, 'with its answers');
select * from finish();
rollback;
