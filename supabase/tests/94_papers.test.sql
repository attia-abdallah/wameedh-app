-- pgTAP tests: the official papers (P7.07, R107).
begin;
create extension if not exists pgtap with schema extensions;

select plan(21);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000094' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'secretary94'), ('02', 'relations94'), ('03', 'nobody94'), ('04', 'writer94')) as u (n, name);
insert into public.title_holders (person, title)
select ('00000000-0000-7000-8000-0000000094' || x.n)::uuid, t.id
from (values ('01', 'secretary'), ('02', 'external_relations')) as x (n, b)
join public.titles t on t.builtin = x.b;
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000009404', 'archive', false, true);

insert into public.papers (id, title, followed, recipient, day, status, added_by, added_as) values
  ('00000000-0000-7000-8000-0000000094a1', 'Guests 94', true, 'The head of security', '2026-12-07', 'waiting',
   '00000000-0000-7000-8000-000000009401', (select id from public.titles where builtin = 'secretary')),
  ('00000000-0000-7000-8000-0000000094a2', 'Room 94', true, null, '2026-11-30', 'accepted',
   '00000000-0000-7000-8000-000000009404', null),
  ('00000000-0000-7000-8000-0000000094a3', 'Material 94', false, null, '2026-12-08', null,
   '00000000-0000-7000-8000-000000009401', null);
insert into public.paper_updates (paper, author, status, body, created_at) values
  ('00000000-0000-7000-8000-0000000094a1', '00000000-0000-7000-8000-000000009402', null, 'Asked again.', '2026-12-08 08:00+00'),
  ('00000000-0000-7000-8000-0000000094a1', '00000000-0000-7000-8000-000000009401', 'waiting', 'Handed in.', '2026-12-07 23:30+00');

select throws_ok($$ insert into public.papers (title, followed) values ('No status', true) $$, '23514', null, 'a followed paper has a status');
select throws_ok($$ insert into public.papers (title, followed, status) values ('Kept', false, 'waiting') $$, '23514', null, 'a kept one has none');
select throws_ok($$ insert into public.papers (title, followed) values ('  ', false) $$, '23514', null, 'a paper has a title');
select throws_ok($$ insert into public.paper_updates (paper) values ('00000000-0000-7000-8000-0000000094a1') $$, '23514', null, 'an update says something');

set local role authenticated;

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009401", "role": "authenticated"}';
select is(jsonb_path_query_array(public.papers_book(), '$.papers[*].title'), '["Material 94", "Guests 94", "Room 94"]'::jsonb, 'the secretary reads every paper, the latest day first');
select is(public.papers_book() -> 'edit', 'true'::jsonb, 'and changes them');
select is(public.papers_book() -> 'limited', 'false'::jsonb, 'and isn''t limited');
select is((public.papers_book() #> '{papers,1}') - array['updates', 'id', 'title_name'],
  '{"title": "Guests 94", "followed": true, "recipient": "The head of security", "day": "2026-12-07", "status": "waiting", "by": "secretary94", "title_builtin": "secretary"}'::jsonb,
  'a paper says who it went to, the day, its status, and who sent it with their title then');
select is(jsonb_path_query_array(public.papers_book(), '$.papers[1].updates[*].body'), '["Handed in.", "Asked again."]'::jsonb, 'what happened, the first first');
select is(public.papers_book() #>> '{papers,1,updates,0,on}' || ' ' || (public.papers_book() #>> '{papers,1,updates,0,at}'), '2026-12-08 00:30', 'in Algiers'' time');
select ok(not public.papers_book() #> '{papers,0}' ?| array['status', 'recipient', 'updates'], 'a kept paper has only what it has');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009402", "role": "authenticated"}';
select is(jsonb_array_length(public.papers_book() -> 'papers'), 3, 'External relations reads them');
select is(public.papers_book() -> 'edit', 'false'::jsonb, 'and changes none');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009404", "role": "authenticated"}';
select is(jsonb_path_query_array(public.papers_book(), '$.papers[*].title'), '["Room 94"]'::jsonb, 'who edits without viewing sees what they added');
select is(public.papers_book() -> 'limited', 'true'::jsonb, 'and is told so');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000009403", "role": "authenticated"}';
select throws_ok('select public.papers_book()', '42501', null, 'nobody else opens them');
select throws_ok('select * from public.papers', '42501', null, 'the table itself is closed');
select throws_ok('select * from public.paper_updates', '42501', null, 'and so is what happened');

set local role service_role;
select throws_ok('select * from public.papers', '42501', null, 'the server functions have nothing here');

reset role;
delete from auth.users where id = '00000000-0000-7000-8000-000000009401';
select is((select count(*)::int from public.papers where title like '% 94'), 3, 'deleting an account keeps its papers');

select is((select name ->> 'en' from public.powers where key = 'archive'), 'Secretary', 'the power is called Secretary');
select * from finish();
rollback;
