-- pgTAP tests for the give_title migration (P0.32 Give a title).
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000001' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('61', 'boss', 'Boss'), ('62', 'amina', 'Amina Belkacem'), ('63', 'sara', 'Sara Meziane'),
             ('64', 'yacine', 'Yacine Ouali')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000161', id from public.titles where builtin = 'app_admin';
-- Yacine may give titles (delegated, P0.35) but isn't the app admin.
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000164', 'titles', true, true);

-- A member gives nothing.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000163", "role": "authenticated"}';
select throws_ok($$select public.titles_to_give()$$, '42501', null, 'a member cannot list titles to give');
select throws_ok($$select public.give_titles('00000000-0000-7000-8000-000000000162',
    array[(select id from public.titles where builtin = 'media_team')], '[]', null, 'mandate')$$,
  '42501', null, 'a member cannot give a title');
reset role;

-- Yacine lists titles; the ones with every power are not his to give.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000164", "role": "authenticated"}';
select is((select t ->> 'allowed' from jsonb_array_elements(public.titles_to_give()) t where t ->> 'builtin' = 'president'),
  'false', 'a delegate may not give President (every power)');
select is((select t ->> 'allowed' from jsonb_array_elements(public.titles_to_give()) t where t ->> 'builtin' = 'media_team'),
  'true', 'a delegate may give Media team');
select ok((select jsonb_array_length(t -> 'powers') > 0 from jsonb_array_elements(public.titles_to_give()) t
  where t ->> 'builtin' = 'media_team'), 'Media team comes with its powers');
select throws_ok($$select public.give_titles('00000000-0000-7000-8000-000000000162',
    array[(select id from public.titles where builtin = 'president')], '[]', null, 'mandate')$$,
  '42501', null, 'a delegate cannot give President');
select throws_ok($$select public.give_titles('00000000-0000-7000-8000-000000000162', '{}',
    '[{"key": "titles", "view": true, "edit": true}]', null, 'mandate')$$,
  '42501', null, 'a delegate cannot give the right to grant');
-- Media team plus attendance (view), for the whole club, until the end of the mandate.
select lives_ok($$select public.give_titles('00000000-0000-7000-8000-000000000162',
    array[(select id from public.titles where builtin = 'media_team')],
    '[{"key": "attendance", "view": true, "edit": false}]', null, 'mandate')$$,
  'a delegate gives Media team and an extra power');
-- Giving it again changes nothing and fails nothing.
select lives_ok($$select public.give_titles('00000000-0000-7000-8000-000000000162',
    array[(select id from public.titles where builtin = 'media_team')], '[]', null, 'always')$$,
  'giving a title she holds already is harmless');
reset role;

select is((select count(*)::int from public.title_holders h join public.titles t on t.id = h.title
  where h.person = '00000000-0000-7000-8000-000000000162' and t.builtin = 'media_team'), 1, 'she holds Media team once');
select ok(app.holds('00000000-0000-7000-8000-000000000162', 'attendance', false, null), 'the extra power is hers');
select is((select count(*)::int from public.inbox_notes where person = '00000000-0000-7000-8000-000000000162'
  and kind = 'title_given'), 2, 'she got a note in Inbox each time');

select * from finish();
rollback;
