-- pgTAP tests: notifications (P2.15): a note also waits for the person's devices, unless
-- its type is off; only the server empties the queue.
begin;
create extension if not exists pgtap with schema extensions;

select plan(33);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000160' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'phone160'), ('02', 'browser160'), ('03', 'none160')) as u (n, name);

create function pg_temp.i_am(who text) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', '00000000-0000-7000-8000-0000000160' || who, 'role', 'authenticated')::text, true)
$$;
grant execute on function pg_temp.i_am(text) to authenticated;
create function pg_temp.note(who text, kind text) returns void language sql as $$
  insert into public.inbox_notes (person, kind, data)
  values (('00000000-0000-7000-8000-0000000160' || who)::uuid, kind, '{"title": "Embedded Systems", "batch": "b"}')
$$;

set local role anon;
select throws_ok($$ select public.register_device('android', repeat('a', 40)) $$, '42501', null, 'no device without an account');
select throws_ok('select public.my_notify_off()', '42501', null, 'nor choices');
reset role;

set local role authenticated;
select pg_temp.i_am('01');
select lives_ok($$ select public.register_device('android', repeat('a', 40), null, 'fr') $$, 'a phone');
select lives_ok($$ select public.register_device('android', repeat('a', 40), null, 'ar') $$, 'the same phone again');
select throws_ok($$ select public.register_device('web', 'http://push.example.com/abcdefgh', '{"p256dh": "k", "auth": "a"}') $$,
  '22023', null, 'a browser''s address is https');
select throws_ok($$ select public.register_device('web', 'https://push.example.com/abcdefgh') $$, '22023', null, 'and comes with its keys');
select throws_ok($$ select public.register_device('fridge', repeat('a', 40)) $$, '22023', null, 'only phones and browsers');
select throws_ok('select * from public.devices', '42501', null, 'the addresses are read by nobody');
select throws_ok('select public.push_due()', '42501', null, 'the queue is the server''s');
select throws_ok($$ select public.push_done('{}') $$, '42501', null, 'emptied by the server only');
select throws_ok($$ select public.without_push('{}') $$, '42501', null, 'who has no device: the notify power');
select pg_temp.i_am('02');
select lives_ok($$ select public.register_device('web', 'https://push.example.com/abcdefgh', '{"p256dh": "k", "auth": "a"}') $$, 'a browser');
select throws_ok($$ select public.set_notify('everything', false) $$, '22023', null, 'a type that exists');
select lives_ok($$ select public.set_notify('applied', false) $$, 'workshops I applied to: off');
select lives_ok($$ select public.set_notify('applied', false) $$, 'off twice is off');
select is(public.my_notify_off(), array['applied'], 'and it says so');
reset role;
select is((select count(*)::int from public.devices), 2, 'one row per device');
select is((select lang from public.devices where kind = 'android'), 'ar', 'in the language it has now');

select pg_temp.note('01', 'result');
select pg_temp.note('02', 'result');
select pg_temp.note('02', 'title_given');
select pg_temp.note('03', 'result');
select is((select count(*)::int from public.inbox_notes where person::text like '%0160__'), 4, 'Inbox has every note');
select is((select count(*)::int from app.push_queue), 2, 'the queue: not the type that is off, nor who has no device');

set local role service_role;
create temp table due as select public.push_due() as d;
select is(jsonb_array_length((select d from due)), 2, 'the server takes both');
select is(jsonb_array_length(public.push_due()), 0, 'once');
reset role;
select is((select x -> 'devices' -> 0 ->> 'lang' from due, jsonb_array_elements(d) x where x ->> 'kind' = 'result'), 'ar', 'with the device and its language');
select ok(not (select bool_or(x -> 'data' ? 'batch') from due, jsonb_array_elements(d) x), 'not how it was sent');

-- The server went silent: taken again two minutes later, five times at most.
update app.push_queue set taken_at = now() - interval '3 minutes';
select is(jsonb_array_length(public.push_due()), 2, 'taken again');
update app.push_queue set taken_at = now() - interval '3 minutes', tries = 5;
select is(jsonb_array_length(public.push_due()), 0, 'not for ever');
select is((select count(*)::int from app.push_queue), 0, 'then Inbox only');

select pg_temp.note('01', 'message');
update public.inbox_notes set read_at = now() where kind = 'message';
select is(jsonb_array_length(public.push_due()), 0, 'read already: nothing to send');

select pg_temp.note('02', 'title_given');
select public.push_done((select array_agg(note) from app.push_queue), (select array_agg(id) from public.devices where kind = 'web'));
select is((select count(*)::int from app.push_queue), 0, 'sent');
select is((select count(*)::int from public.devices), 1, 'and a browser that is gone, forgotten');

-- The phone changes hands.
set local role authenticated;
select pg_temp.i_am('03');
select public.forget_device(repeat('a', 40));
reset role;
select is((select count(*)::int from public.devices), 1, 'nobody forgets another person''s device');
set local role authenticated;
select public.register_device('android', repeat('a', 40));
reset role;
select is((select person::text from public.devices), '00000000-0000-7000-8000-000000016003', 'it is whoever signed in last''s');
set local role authenticated;
select public.forget_device(repeat('a', 40));
reset role;
select is((select count(*)::int from public.devices), 0, 'and signing out forgets it');

select * from finish();
rollback;
