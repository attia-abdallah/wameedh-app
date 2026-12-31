-- pgTAP tests for searching workshops (P1.02, 21 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(18);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005601', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'one56@example.com', '', now(), '{"full_name": "Reader 56"}');
insert into public.workshops (id, name, summary, default_room, published_at) values
  ('00000000-0000-7000-8000-0000000056a1', 'Électronique zq56', 'Blink an LED', 'A103', now()),
  ('00000000-0000-7000-8000-0000000056a2', 'Old zq56', null, 'B12', now()),
  -- Archived by itself, 30 days after its last session: still found, unless hidden from Past (23 Dec).
  ('00000000-0000-7000-8000-0000000056a4', 'Ancient zq56', null, 'B12', now()),
  ('00000000-0000-7000-8000-0000000056a3', 'Draft zq56', null, null, null);
insert into public.workshop_sessions (workshop, position, day, title) values
  ('00000000-0000-7000-8000-0000000056a1', 1, (now() at time zone 'Africa/Algiers')::date, 'Soldering'),
  ('00000000-0000-7000-8000-0000000056a2', 1, (now() at time zone 'Africa/Algiers')::date - 20, null),
  ('00000000-0000-7000-8000-0000000056a4', 1, (now() at time zone 'Africa/Algiers')::date - 90, null);

set local role anon;
select is(jsonb_array_length(public.search_workshops('zq56')), 0, 'a visitor does not see what is for accounts');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000005601", "role": "authenticated"}';
select is(jsonb_array_length(public.search_workshops('zq56')), 3, 'published ones only, the archived among them');
reset role;
update public.workshops set in_past = false where id = '00000000-0000-7000-8000-0000000056a4';
set local role authenticated;
select is(jsonb_array_length(public.search_workshops('zq56')), 2, 'not one hidden from Past');
select is(public.search_workshops('zq56') -> 0 ->> 'name', 'Électronique zq56', 'those to come first');
select is(public.search_workshops('zq56') -> 1 ->> 'past', 'true', 'then the past ones');
select is(jsonb_array_length(public.search_workshops('ELECTRONIQUE zq56')), 1, 'capitals and accents do not matter');
select is(jsonb_array_length(public.search_workshops('zq56 a103')), 1, 'by room');
select is(jsonb_array_length(public.search_workshops('zq56 solder')), 1, 'by session title');
select is(jsonb_array_length(public.search_workshops('zq56 b12 a103')), 0, 'every word must match');
select is(jsonb_array_length(public.search_workshops('zq56 %')), 0, 'a percent sign is only a character');
select is(jsonb_array_length(public.search_workshops('zq56', 'week')), 1, 'this week');
select is(public.search_workshops('zq56', 'past') -> 0 ->> 'name', 'Old zq56', 'past');
select is(jsonb_array_length(public.search_workshops('zq56', '', true)), 1, 'open to apply leaves the past out');
select throws_ok($$select public.search_workshops('zq56', 'soon')$$, '22023', null, 'only the filters there are');

reset role;
insert into public.workshop_applications (workshop, person, status) values
  ('00000000-0000-7000-8000-0000000056a1', '00000000-0000-7000-8000-000000005601', 'accepted');
set local role authenticated;
select is(public.search_workshops('zq56') -> 0 ->> 'status', 'applied', 'an answer not sent yet reads as applied');

-- Found by who teaches it, and a past one says who came (31 Dec).
reset role;
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values
  ('00000000-0000-7000-8000-000000005602', '00000000-0000-0000-0000-000000000000', 'authenticated',
   'authenticated', 'two56@example.com', '', now(), '{"full_name": "Léna Kaci"}');
insert into public.workshop_team (workshop, person, role) values
  ('00000000-0000-7000-8000-0000000056a1', '00000000-0000-7000-8000-000000005602', 'instructor');
insert into public.workshop_attendance (session, person, status)
select s.id, '00000000-0000-7000-8000-000000005601', 'present' from public.workshop_sessions s
 where s.workshop = '00000000-0000-7000-8000-0000000056a2';
set local role authenticated;
select is((select jsonb_agg(x ->> 'name') from jsonb_array_elements(public.search_workshops('zq56 lena')) x),
          '["Électronique zq56"]'::jsonb, 'by who teaches it, without the accent');
select is(public.search_workshops('zq56', 'past') -> 0 ->> 'came', '1', 'how many came to a past one');
select is(public.search_workshops('zq56') -> 0 ? 'came', false, 'nothing about those to come');

select * from finish();
rollback;
