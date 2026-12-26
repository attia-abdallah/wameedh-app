-- pgTAP tests for a message to the applicants ticked (P2.02, P2.09).
begin;
create extension if not exists pgtap with schema extensions;
select plan(11);
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000165' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '165@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 6) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000165' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000165a1'::uuid $$;
insert into public.workshops (id, name, slug, audience, published_at) values (pg_temp.w(), 'Picked', 'picked-165', '{"see": {"mode": "accounts"}}', now());
-- 1 reviews and writes, 2 only reviews; 3 waits, 4 withdrew, 5 is accepted and not told, 6 never applied.
insert into public.person_powers (person, power, can_view, can_edit) values
  (pg_temp.p(1), 'workshops', true, true), (pg_temp.p(1), 'messages', true, true), (pg_temp.p(2), 'workshops', true, true);
insert into public.workshop_applications (workshop, person, status, sent_at) values
  (pg_temp.w(), pg_temp.p(3), 'sent', now()), (pg_temp.w(), pg_temp.p(4), 'withdrawn', now()), (pg_temp.w(), pg_temp.p(5), 'accepted', now());
select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(2), 'role', 'authenticated')::text, true);
set local role authenticated;
select is(public.workshop_applications_list(pg_temp.w()) ->> 'may_message', 'false', 'who only reviews isn''t offered it');
select throws_ok($$select public.message_picked(pg_temp.w(), array[pg_temp.p(3)], 'Hi')$$, '42501', null, 'nor can they send it');
select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(1), 'role', 'authenticated')::text, true);
select is(public.workshop_applications_list(pg_temp.w()) ->> 'may_message', 'true', 'who writes to people is');
select throws_ok($$select public.message_picked(pg_temp.w(), array[pg_temp.p(3)], '  ')$$, '22023', null, 'nothing written');
select throws_ok($$select public.message_picked(pg_temp.w(), '{}', 'Hi')$$, '22023', null, 'nobody ticked');
select throws_ok($$select public.message_picked(pg_temp.w(), array[pg_temp.p(4), pg_temp.p(6)], 'Hi')$$, 'P0002', null, 'withdrawn, or never applied: nobody to send it to');
select is(public.message_picked(pg_temp.w(), array[pg_temp.p(3), pg_temp.p(4), pg_temp.p(5), pg_temp.p(6)], 'Bring your board'), '{"sent": 2}'::jsonb, 'only those who applied');
select is(public.workshop_messages(pg_temp.w()) #>> '{sent,0,audience}', 'picked', 'listed with what was sent');
select is((public.workshop_messages(pg_temp.w()) #>> '{sent,0,reached}')::int, 2, 'and how many it reached');
reset role;
select is((select count(*)::int from public.inbox_notes where kind = 'workshop_message' and person in (pg_temp.p(3), pg_temp.p(5))), 2, 'in their Inbox');
select set_config('request.jwt.claims', '', true);
set local role anon;
select throws_ok($$select public.message_picked(pg_temp.w(), array[pg_temp.p(3)], 'Hi')$$, '42501', null, 'signed in only');
select * from finish();
rollback;
