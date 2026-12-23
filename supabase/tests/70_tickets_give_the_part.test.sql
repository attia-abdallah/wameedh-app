-- pgTAP tests: a ticket lets its person edit that part of that workshop, 23 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(26);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000070' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'maker70', 'Maker Seventy'), ('02', 'helper70', 'Helper Seventy'),
             ('03', 'other70', 'Other Seventy')) as u (n, name, full_name);
insert into public.workshops (id, name, created_by) values
  ('00000000-0000-7000-8000-0000000070a1', 'Tickets 70', '00000000-0000-7000-8000-000000007001'),
  ('00000000-0000-7000-8000-0000000070a2', 'Another 70', '00000000-0000-7000-8000-000000007001');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007002", "role": "authenticated"}';
select is(public.my_powers() ->> 'asked', 'false', 'nobody asked yet');
select throws_ok($$ select public.workshop_editor('00000000-0000-7000-8000-0000000070a1') $$, '42501', null, 'the draft is closed');
select throws_ok($$ select public.save_workshop_audience('00000000-0000-7000-8000-0000000070a1', '{"see": {"mode": "anyone"}}') $$,
  '42501', null, 'and its audience');
select throws_ok($$ select public.audience_subjects() $$, '42501', null, 'and what an audience can be about');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007001", "role": "authenticated"}';
select ok(jsonb_path_exists(public.send_workshop_tickets('00000000-0000-7000-8000-0000000070a1',
  '[{"part": "audience", "people": ["00000000-0000-7000-8000-000000007002"]}]'),
  '$[*] ? (@.part == "audience").sent[*] ? (@.name == "Helper Seventy")'), 'a draft''s part goes to someone without the power');
select ok(jsonb_array_length(public.workshop_editor('00000000-0000-7000-8000-0000000070a1') -> 'edits') >= 7, 'its maker edits the parts');

select ok(jsonb_path_exists(public.workshop_management(), '$.drafts[*] ? (@.name == "Tickets 70" && @.can_send == true)'), 'and sends its tickets from Workshop management');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000007002", "role": "authenticated"}';
select is(public.my_powers() ->> 'asked', 'true', 'Manage shows for them');
select is(public.my_powers() #>> '{powers,workshops,edit}', 'false', 'without the power itself');
select ok(not public.has_power('workshops', true, '00000000-0000-7000-8000-0000000070a1'), 'not even for this workshop');
select is(public.workshop_management() #>> '{tickets,0,part}', 'audience', 'the ticket is in Workshop management');
select is(jsonb_array_length(public.workshop_management() -> 'drafts'), 0, 'said once');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000070a1') -> 'edits', '["audience"]'::jsonb, 'the draft opens, with one part to change');
select is(public.workshop_editor('00000000-0000-7000-8000-0000000070a1') ->> 'can_edit', 'false', 'not the whole of it');
select lives_ok($$ select public.audience_subjects() $$, 'an audience can be set up');
select throws_ok($$ select public.save_workshop_sessions('00000000-0000-7000-8000-0000000070a1', null, '[]') $$, '42501', null, 'not another part');
select throws_ok($$ select public.save_workshop_audience('00000000-0000-7000-8000-0000000070a2', '{"see": {"mode": "anyone"}}') $$,
  '42501', null, 'nor another workshop');
select throws_ok($$ select public.send_workshop_tickets('00000000-0000-7000-8000-0000000070a1',
  '[{"part": "form", "people": ["00000000-0000-7000-8000-000000007003"]}]') $$, '42501', null, 'nor send tickets on');
select throws_ok($$ select public.publish_workshop('00000000-0000-7000-8000-0000000070a1') $$, '42501', null, 'nor publish');
select throws_ok($$ select public.delete_draft('00000000-0000-7000-8000-0000000070a1') $$, '42501', null, 'nor delete it');
select lives_ok($$ select public.save_workshop_audience('00000000-0000-7000-8000-0000000070a1', '{"see": {"mode": "anyone"}}') $$, 'they fill their part');
select is(public.workshop_management() #>> '{drafts,0,name}', 'Tickets 70', 'filled, the draft stays in their list');
select is(public.workshop_management() #>> '{drafts,0,can_send}', 'false', 'without its tickets to send');
select lives_ok($$ select public.save_workshop_audience('00000000-0000-7000-8000-0000000070a1', '{"see": {"mode": "accounts"}}') $$, 'to change it again');

reset role;
update public.workshops set published_at = now() where id = '00000000-0000-7000-8000-0000000070a1';
set local role authenticated;
select throws_ok($$ select public.save_workshop_audience('00000000-0000-7000-8000-0000000070a1', '{"see": {"mode": "anyone"}}') $$,
  '42501', null, 'until it''s published');
select is(public.my_powers() ->> 'asked', 'false', 'then Manage goes');

select * from finish();
rollback;
