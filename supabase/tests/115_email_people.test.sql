-- pgTAP tests for emailing people (P2.18).
begin;
create extension if not exists pgtap with schema extensions;
select plan(36);

-- 1 decides, 2 looks, 3 sees and notifies members; 4 to 7 applied (6 withdrew, 7 closed), 8 didn't.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000115' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '115@example.com', '', now(), jsonb_build_object('full_name', 'Guest' || n || ' Name')
  from generate_series(1, 8) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000115' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.w() returns uuid language sql as $$ select '00000000-0000-7000-8000-0000000115a1'::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
create function pg_temp.all_of(variadic n int[]) returns uuid[] language sql as $$ select array_agg(pg_temp.p(x)) from unnest(n) x $$;
insert into public.workshops (id, name, slug, published_at) values (pg_temp.w(), 'Python 115', 'python-115', now());
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'workshops', pg_temp.w(), true, true), (pg_temp.p(2), 'workshops', pg_temp.w(), true, false),
  (pg_temp.p(3), 'people', null, true, false), (pg_temp.p(3), 'notify', null, true, true);
insert into public.workshop_applications (workshop, person, status)
select pg_temp.w(), pg_temp.p(n), case n when 6 then 'withdrawn' else 'accepted' end from generate_series(4, 7) n;
update public.profiles set closed_at = now() where id = pg_temp.p(7);

select is(app.greet(E'Hello,\n\nCome early.', 'Amina Belkacem', 'en'), E'Hello Amina,\n\nCome early.', 'into the greeting');
select is(app.greet(E'Bonjour !\nVenez', 'Amina B', 'fr'), E'Bonjour Amina!\nVenez', 'with its own mark');
select is(app.greet('مرحبًا، نبدأ غدًا', 'أمينة بلقاسم', 'ar'), 'مرحبًا أمينة، نبدأ غدًا', 'in Arabic');
select is(app.greet('Group A is in A103.', 'Amina B', 'en'), E'Hello Amina,\n\nGroup A is in A103.', 'a new greeting when there is none');
select is(app.greet('Hello everyone, come', 'Amina B', 'en'), E'Hello Amina,\n\nHello everyone, come', 'only a bare greeting takes the name');

set local role anon;
select throws_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(4), 'S', 'B')$$, '42501', null, 'signed in only');
set local role authenticated;
select pg_temp.me(2);
select throws_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(4), 'S', 'B')$$, '42501', null, 'looking isn''t writing');
select throws_ok($$select public.people_emails_sent(null)$$, '42501', null, 'members need their own powers');
select pg_temp.me(1);
select throws_ok($$select public.email_people(null, pg_temp.all_of(4), 'S', 'B')$$, '42501', null, 'a workshop''s power isn''t for members');
select throws_ok($$select public.email_people(gen_random_uuid(), pg_temp.all_of(4), 'S', 'B')$$, 'P0002', null, 'no such workshop');
select throws_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(4), '  ', 'B')$$, '22023', null, 'a subject');
select throws_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(4), 'S', '')$$, '22023', null, 'a message');
select throws_ok($$select public.email_people(pg_temp.w(), '{}', 'S', 'B')$$, '22023', null, 'someone');
select throws_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(6, 7, 8), 'S', 'B')$$, 'P0002', null, 'withdrawn, closed or never applied: nobody');
select is(public.email_people(pg_temp.w(), pg_temp.all_of(4, 5, 5, 6, 8), ' Groups are out ', E'Hello,\n\nCome.', 'accepted, group A') - 'id', '{"people": 2}'::jsonb, 'each once');
select is((public.people_emails_sent(pg_temp.w()) -> 0) - 'id' - 'at',
  '{"subject": "Groups are out", "body": "Hello,\n\nCome.", "told": "accepted, group A", "people": 2, "today": true, "by": "Guest1 Name", "emails": {"waiting": 2, "later": 0, "sent": 0, "failed": 0}}'::jsonb, 'what was sent');
select is(jsonb_array_length(public.people_emails_sent(pg_temp.w())), 1, 'once');
reset role;
select is((select array_agg(e.body order by e.body) from app.emails e where e.workshop = pg_temp.w()),
  array[E'Hello Guest4,\n\nCome.', E'Hello Guest5,\n\nCome.'], 'one email each, with their name');
select is((select count(*)::int from app.audit_log l where l.subject = 'people_emails' and l.new ->> 'reached' = '2'), 1, 'written down');
select is(jsonb_array_length(public.take_emails(pg_temp.p(1))), 2, 'the server takes them');
select lives_ok($$select public.email_done(e.id, false) from app.emails e where e.workshop = pg_temp.w()$$, 'refused');
set local role authenticated;
select is(public.retry_people_email((public.people_emails_sent(pg_temp.w()) -> 0 ->> 'id')::uuid), '{"waiting": 2, "later": 0, "sent": 0, "failed": 0}'::jsonb, 'again');
select pg_temp.me(2);
select is((public.workshop_activity(pg_temp.w()) -> 'entries' -> 0) - 'id' - 'at', '{"kind": "email", "by": "Guest1 Name", "people": 2}'::jsonb, 'in the activity');
select pg_temp.me(3);
select is(public.email_people(null, pg_temp.all_of(8), 'S', 'B', first_name => false) - 'id', '{"people": 1}'::jsonb, 'a member');
select throws_ok($$select public.email_file_add(pg_temp.p(3), '{}')$$, '42501', null, 'only the server records files');
reset role;
select is(array[public.email_file_may(pg_temp.p(1)), public.email_file_may(pg_temp.p(2)), public.email_file_may(pg_temp.p(3)), public.email_file_may(pg_temp.p(4))],
  array[true, false, true, false], 'who may send a file');
select is(public.email_file_add(pg_temp.p(4), '{"drive_id": "d0", "name": "a", "mime": "a/b", "size": 1}'), null, 'not everyone');
create temp table f115 as select public.email_file_add(pg_temp.p(1), jsonb_build_object('drive_id', 'd115' || n, 'name', 'Plan.pdf', 'mime', 'application/pdf', 'size', 9)) as id, n from generate_series(1, 2) n;
grant select on f115 to authenticated;
select is((select count(*)::int from public.files where purpose = 'email_file'), 2, 'recorded');
set local role authenticated;
select throws_ok($$select public.email_people(null, pg_temp.all_of(8), 'S', 'B', file => (select id from f115 where n = 1))$$, '22023', null, 'someone else''s file');
select pg_temp.me(1);
select lives_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(4), 'With a file', 'B', file => (select id from f115 where n = 1))$$, 'their own');
select throws_ok($$select public.email_people(pg_temp.w(), pg_temp.all_of(4), 'S', 'B', file => (select id from f115 where n = 1))$$, '22023', null, 'one file, one email');
reset role;
select is((select x -> 'file' from jsonb_array_elements(public.take_emails(pg_temp.p(1), 20)) x where x ->> 'subject' = 'With a file'),
  '{"drive_id": "d1151", "name": "Plan.pdf", "mime": "application/pdf"}'::jsonb, 'the server gets it with the email');
select is(public.email_files_unused(pg_temp.p(1), array(select id from f115)) -> 0 ->> 'file', 'd1152', 'only the one no email has');
select lives_ok($$select public.email_files_unused(pg_temp.p(1), array(select id from f115), true)$$, 'forgotten');
select is((select count(*)::int from public.files where purpose = 'email_file'), 1, 'the sent one stays');
set local role authenticated;
select throws_ok($$select 1 from public.people_emails$$, '42501', null, 'the table is closed');
select * from finish();
rollback;
