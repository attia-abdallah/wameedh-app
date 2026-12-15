-- pgTAP tests for the send_notification migration (P0.46 Send a notification).
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000031' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'nour', 'Nour Hamidi'), ('02', 'amina', 'Amina Belkacem'), ('03', 'sara', 'Sara Meziane'),
             ('04', 'gone', 'Gone Away')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003101', id from public.titles where builtin = 'app_admin';
update public.profiles set closed_at = now() where id = '00000000-0000-7000-8000-000000003104';

select ok(exists (select 1 from public.powers where key = 'notify' and grp = 'people'), 'the notify power is in the catalogue');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003103", "role": "authenticated"}';
select throws_ok($$select public.send_notification(array['00000000-0000-7000-8000-000000003102']::uuid[],
  'note', 'Hi', '[{"t": "Hello"}]', false)$$, '42501', null, 'without the power, nothing is sent');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003101", "role": "authenticated"}';
create temp table sent as select public.send_notification(
  array['00000000-0000-7000-8000-000000003102', '00000000-0000-7000-8000-000000003103',
        '00000000-0000-7000-8000-000000003104']::uuid[],
  'warning', ' You missed 3 sessions ', '[{"t": "You missed 3 sessions. "}, {"t": "One more", "b": true}]', true) as v;
select is((select (v ->> 'sent')::int from sent), 2, 'sent to the two open accounts, not the closed one');
select throws_ok($$select public.send_notification(array['00000000-0000-7000-8000-000000003102']::uuid[],
  'note', '  ', '[{"t": "Hello"}]', false)$$, '22023', null, 'a title is needed');
select throws_ok($$select public.send_notification(array['00000000-0000-7000-8000-000000003102']::uuid[],
  'note', 'Hi', '[{"t": "x", "href": "javascript:alert(1)"}]', false)$$, '22023', null, 'only https and mailto links');
select throws_ok($$select public.send_notification(array['00000000-0000-7000-8000-000000003102']::uuid[],
  'note', 'Hi', '[{"t": "x", "style": "color:red"}]', false)$$, '22023', null, 'nothing but the known marks');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003102", "role": "authenticated"}';
select is((select data ->> 'title' from public.inbox_notes where kind = 'message'), 'You missed 3 sessions',
  'Amina finds it in her Inbox, the title trimmed');
select is((select data ->> 'from_name' from public.inbox_notes where kind = 'message'), 'Nour Hamidi',
  'with who sent it');

select throws_ok($$select public.notify_emails((select (v ->> 'batch')::uuid from sent), '00000000-0000-7000-8000-000000003101')$$,
  '42501', null, 'only the server reads the emails');

reset role;
select is(jsonb_array_length(public.notify_emails((select (v ->> 'batch')::uuid from sent), '00000000-0000-7000-8000-000000003101')),
  2, 'the server gets both emails');
select is(jsonb_array_length(public.notify_emails((select (v ->> 'batch')::uuid from sent), '00000000-0000-7000-8000-000000003101')),
  0, 'and only once');

select * from finish();
rollback;
