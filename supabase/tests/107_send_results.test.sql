-- pgTAP tests for P2.19: results wait, then go to the Inbox and the email queue.
begin;
create extension if not exists pgtap with schema extensions;

select plan(31);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000107' || lpad(i::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'p' || i || 'n107@example.com', '', now(), jsonb_build_object('full_name', n)
from (values (1, 'Org One'), (2, 'Amina {place} Belkacem'), (3, 'Karim Ait'), (4, 'Lina Haddad'), (5, 'Omar Bensaid'), (6, 'Out Sider')) v(i, n);
insert into public.workshops (id, name, slug, audience, published_at, closes, closes_at, created_by) values
  ('00000000-0000-7000-8000-0000000107a1', 'Results 107', 'results-107', '{"see": {"mode": "accounts"}}', now(), 'date', now() + interval '30 days',
   '00000000-0000-7000-8000-000000010701');
insert into public.workshop_applications (id, workshop, person, status, sent_at)
select ('00000000-0000-7000-8000-0000000107b' || i)::uuid, '00000000-0000-7000-8000-0000000107a1',
  ('00000000-0000-7000-8000-00000001070' || i)::uuid, 'sent', now() - make_interval(hours => 10 - i)
from generate_series(2, 5) i;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010701", "role": "authenticated"}';
select public.decide_applications('00000000-0000-7000-8000-0000000107a1', '{00000000-0000-7000-8000-0000000107b2}', 'accepted');
select public.decide_applications('00000000-0000-7000-8000-0000000107a1', '{00000000-0000-7000-8000-0000000107b3,00000000-0000-7000-8000-0000000107b4}', 'waiting');
select public.decide_applications('00000000-0000-7000-8000-0000000107a1', '{00000000-0000-7000-8000-0000000107b5}', 'declined', null, 'Come in January.');

create temporary table m on commit drop as select '{
  "accepted": {"subject": "You''re in, {first_name}", "body": "Hello {full_name}"},
  "waiting": {"subject": "Waiting list", "body": "You are number {place}"},
  "declined": {"subject": "Results", "body": "Hello {first_name}"}}'::jsonb as v;

select is(public.results_to_send('00000000-0000-7000-8000-0000000107a1') ->> 'hold', 'true', 'held unless they say otherwise');
select is(jsonb_array_length(public.results_to_send('00000000-0000-7000-8000-0000000107a1') -> 'people'), 4, 'the four decided');
select is((select p ->> 'place' from jsonb_array_elements(public.results_to_send('00000000-0000-7000-8000-0000000107a1') -> 'people') p
  where p ->> 'name' = 'Lina Haddad'), '2', 'second on the waiting list');

select lives_ok($$select public.save_result_message('00000000-0000-7000-8000-0000000107a1', 'accepted', null, 'Hi', 'There')$$, 'a group''s message');
select is(public.results_to_send('00000000-0000-7000-8000-0000000107a1') #>> '{messages,accepted,subject}', 'Hi', 'kept');
select lives_ok($$select public.save_result_message('00000000-0000-7000-8000-0000000107a1', null, '00000000-0000-7000-8000-0000000107b3', 'Karim', 'Only you')$$, 'an own message');
select throws_ok($$select public.save_result_message('00000000-0000-7000-8000-0000000107a1', 'accepted', null, 'Hi', '')$$, '22023', null, 'a message without words');
select throws_ok($$select public.save_result_message('00000000-0000-7000-8000-0000000107a1', 'accepted', '00000000-0000-7000-8000-0000000107b3', 'Hi', 'a')$$, '22023', null, 'a group or a person, not both');
select throws_ok($$select public.send_results('00000000-0000-7000-8000-0000000107a1', '{}')$$, '22023', null, 'a group without a message sends nothing');

select is(public.send_results('00000000-0000-7000-8000-0000000107a1', (select v from m), 'accepted') ->> 'sent', '1', 'only the accepted');
select is(public.send_results('00000000-0000-7000-8000-0000000107a1', (select v from m)) #>> '{emails,waiting}', '4', 'then the rest');
select is(public.send_results('00000000-0000-7000-8000-0000000107a1', (select v from m)) ->> 'sent', '0', 'nobody hears it twice');
select ok((select bool_and((p ->> 'told')::boolean) from jsonb_array_elements(public.results_to_send('00000000-0000-7000-8000-0000000107a1') -> 'people') p), 'all told');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010702", "role": "authenticated"}';
select is(public.my_application('00000000-0000-7000-8000-0000000107a1') ->> 'status', 'accepted', 'the applicant reads the result');
select is((select data ->> 'title' from public.inbox_notes where kind = 'result'), 'You''re in, Amina', 'their first name filled in');
select is((select data #>> '{body,0,t}' from public.inbox_notes where kind = 'result'), 'Hello Amina {place} Belkacem', 'a name brings in no other field');
select throws_ok($$select public.results_to_send('00000000-0000-7000-8000-0000000107a1')$$, '42501', null, 'an applicant sees no results page');
select throws_ok($$select public.send_results('00000000-0000-7000-8000-0000000107a1', '{}')$$, '42501', null, 'nor sends');
select throws_ok($$select public.take_emails()$$, '42501', null, 'nor takes emails');
select throws_ok($$select public.email_done('00000000-0000-7000-8000-0000000107b3', true)$$, '42501', null, 'nor marks one');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010703", "role": "authenticated"}';
select is((select data #>> '{body,0,t}' from public.inbox_notes where kind = 'result'), 'Only you', 'the own message instead');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010704", "role": "authenticated"}';
select is((select data #>> '{body,0,t}' from public.inbox_notes where kind = 'result'), 'You are number 2', 'their place');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010705", "role": "authenticated"}';
select is((select data #>> '{body,0,t}' from public.inbox_notes where kind = 'result'), E'Hello Omar\n\nCome in January.', 'the decline''s own words follow');

reset role;
create temporary table t on commit drop as select public.take_emails('00000000-0000-7000-8000-000000010701', 3) as v;
select is((select jsonb_array_length(v) from t), 3, 'the server takes three');
select is(jsonb_array_length(public.take_emails('00000000-0000-7000-8000-000000010706', 3)), 0, 'none for someone who sent none');
select public.email_done((select (v #>> '{0,id}')::uuid from t), true);
select public.email_done((select (v #>> '{1,id}')::uuid from t), false);
select is(app.result_emails('00000000-0000-7000-8000-0000000107a1'), '{"waiting": 2, "later": 0, "sent": 1, "failed": 1}'::jsonb, 'one sent, one not');
update app.emails set taken_at = now() - interval '11 minutes' where state = 'sending';
select is(jsonb_array_length(public.take_emails()), 1, 'the interrupted one isn''t sent again by itself');
select is(app.result_emails('00000000-0000-7000-8000-0000000107a1') ->> 'failed', '2', 'it counts as not sent');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010701", "role": "authenticated"}';
select is(public.retry_result_emails('00000000-0000-7000-8000-0000000107a1') ->> 'failed', '0', 'sent again');
reset role;
insert into app.emails (person, kind, subject, body, state, taken_at)
  select '00000000-0000-7000-8000-000000010706', 'result', 's', 'b', 'sent', now() from generate_series(1, 450);
select is(jsonb_array_length(public.take_emails()), 0, 'past Gmail''s day none go');
select ok((select bool_and(send_after > now() and to_char(send_after at time zone 'Africa/Algiers', 'HH24:MI') = '08:00') from app.emails where state = 'waiting'), 'the rest wait for 08:00');

select * from finish();
rollback;
