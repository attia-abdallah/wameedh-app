-- pgTAP tests for the grant_right migration (P0.35 Right to grant powers).
begin;
create extension if not exists pgtap with schema extensions;

select plan(7);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000001' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('91', 'boss', 'Boss'), ('92', 'mahdi', 'Mahdi Haddad'), ('93', 'yacine', 'Yacine Ouali')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000191', id from public.titles where builtin = 'app_admin';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000192', 'titles', true, true);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000192", "role": "authenticated"}';
select throws_ok($$select public.give_grant_right('00000000-0000-7000-8000-000000000193')$$, '42501', null,
  'a delegate cannot pass the right on');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000191", "role": "authenticated"}';
select is(jsonb_array_length(public.grant_right_list()), 2, 'the app admin and Mahdi');
select is(public.grant_right_list() -> 0 ->> 'app_admin', 'true', 'the app admin comes first');
select lives_ok($$select public.give_grant_right('00000000-0000-7000-8000-000000000193')$$, 'the admin adds Yacine');
select is(jsonb_array_length(public.grant_right_list()), 3, 'now three');
select lives_ok($$select public.take_grant_right('00000000-0000-7000-8000-000000000192')$$, 'the admin takes it back from Mahdi');
select ok(not app.holds('00000000-0000-7000-8000-000000000192', 'titles', true, null), 'Mahdi gives nothing new');
reset role;

select * from finish();
rollback;
