-- pgTAP tests for P5.11 (the no-posts list) and the people search (P5.06), 22 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(10);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000060' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss60', 'Boss Sixty'), ('02', 'meriem60', 'Mériem Kaci'), ('03', 'nobody60', 'Nobody Sixty')) as u (n, name, full_name);
update public.profiles set username = 'meriem.k60', phone = '+213555606060' where id = '00000000-0000-7000-8000-000000006002';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000006001', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006003", "role": "authenticated"}';
select throws_ok($$ select public.no_posts_list() $$, '42501', null, 'the list needs the people or pictures power');
select is(public.find_people('6060'), '[]'::jsonb, 'nobody else finds someone by a part of a phone');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000006001", "role": "authenticated"}';
select is(jsonb_array_length(public.find_people('me')), 0, 'nothing under 3 characters');
select is(public.find_people('meriem kaci') -> 0 ->> 'username', 'meriem.k60', 'a name without its accent');
select is(public.find_people('meriem60@example') -> 0 ->> 'name', 'Mériem Kaci', 'part of an email');
select is(public.find_people('6060') -> 0 ->> 'name', 'Mériem Kaci', 'four digits of a phone');
select is(public.find_people('0555 60 60 60') -> 0 ->> 'name', 'Mériem Kaci', 'a phone typed the local way');
select is(public.find_people('@meriem.k6') -> 0 ->> 'name', 'Mériem Kaci', 'a username with its @');
select is((public.find_people('meriem') -> 0) ? 'phone', false, 'results carry the name and username only');

select public.set_no_posts('00000000-0000-7000-8000-000000006002', true, 'Told Nour at the end of session 3');
select is(public.no_posts_list() -> 0 ->> 'reason', 'Told Nour at the end of session 3', 'the list shows why');

select * from finish();
rollback;
