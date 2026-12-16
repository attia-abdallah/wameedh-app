-- pgTAP tests for the handover migration (P0.48 Handover).
begin;
create extension if not exists pgtap with schema extensions;

select plan(14);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000033' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'walid', 'Walid Mekki'), ('03', 'sara', 'Sara Bouaziz'),
             ('04', 'nour', 'Nour Hamidi'), ('05', 'gone', 'Gone Person')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003301', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000003302', id from public.titles where builtin = 'president';
update public.profiles set closed_at = now() where id = '00000000-0000-7000-8000-000000003305';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003304", "role": "authenticated"}';
select throws_ok($$select public.handover()$$, '42501', null, 'the handover needs the handover power');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003301", "role": "authenticated"}';
select is((public.handover() ->> 'year')::int, app.mandate_now() + 1, 'the handover happens the year the mandate ends');
select is(public.handover() -> 'titles' -> 0 -> 'now' -> 0 ->> 'full_name', 'Walid Mekki', 'President first, with who holds it now');

select throws_ok($$select public.choose_handover((select id from public.titles where builtin = 'secretary'),
  '00000000-0000-7000-8000-000000003303')$$, '22023', null, 'only board titles are handed over');
select throws_ok($$select public.choose_handover((select id from public.titles where builtin = 'president'),
  '00000000-0000-7000-8000-000000003305')$$, 'P0002', null, 'not to a closed account');

select public.choose_handover((select id from public.titles where builtin = 'president'), '00000000-0000-7000-8000-000000003303');
select throws_ok($$select public.set_handover()$$, '22023', null, 'every board title needs its next holder first');

select public.choose_handover(t.id, '00000000-0000-7000-8000-000000003303')
from public.titles t where t.on_board and t.builtin is distinct from 'president';
select is((public.set_handover() ->> 'told')::int, 2, 'the one leaving and the one coming are told');
select is((public.handover() ->> 'set')::boolean, true, 'set for the day');

-- The day comes.
reset role;
update public.handovers set on_day = (now() at time zone 'Africa/Algiers')::date;
select is(app.run_handovers(), 1, 'it runs at 00:00 on the day');
select ok(exists (select 1 from public.title_holders h join public.titles t on t.id = h.title
  where h.person = '00000000-0000-7000-8000-000000003303' and t.builtin = 'president'), 'Sara is president');
select ok(exists (select 1 from public.title_holders h join public.titles t on t.id = h.title
  where h.person = '00000000-0000-7000-8000-000000003302' and t.builtin = 'member')
  and not exists (select 1 from public.title_holders h join public.titles t on t.id = h.title
  where h.person = '00000000-0000-7000-8000-000000003302' and t.builtin = 'president'), 'Walid is a member');
select is((select title from public.past_mandates where person = '00000000-0000-7000-8000-000000003302'
  and start_year = app.mandate_now()), 'President', 'the year is in Past years');
select ok(exists (select 1 from public.title_holders h join public.titles t on t.id = h.title
  where h.person = '00000000-0000-7000-8000-000000003301' and t.builtin = 'app_admin'), 'the app admin stays the app admin');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003301", "role": "authenticated"}';
select is(public.handover() -> 'titles' -> 0 -> 'now' -> 0 ->> 'full_name', 'Walid Mekki',
  'once done, the trace still shows who handed over to whom');

select * from finish();
rollback;
