-- pgTAP tests for giving several stars at once, the reason kept for the log only.
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000040' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'nour40', 'Nour Hamidi'), ('02', 'amina40', 'Amina Belkacem')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004001', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004001", "role": "authenticated"}';
select throws_ok($$select public.give_star('00000000-0000-7000-8000-000000004002', 'Open day', 11)$$, '22023', null,
  'at most 10 at a time');
select public.give_star('00000000-0000-7000-8000-000000004002', 'Ran the photo booth alone at the open day', 3);
select is((public.person_stars('00000000-0000-7000-8000-000000004002') -> 'stars' -> 0 ->> 'count')::int, 3,
  'one giving of 3');
select ok(not (public.person_stars('00000000-0000-7000-8000-000000004002') -> 'stars' -> 0 ? 'reason'),
  'the tab doesn''t show what it was for');
select is(jsonb_array_length(public.public_profile('00000000-0000-7000-8000-000000004002') -> 'stars'), 3,
  'the public profile counts 3 stars');
reset role;
select is((select count(*)::int from app.audit_log where subject = 'stars'
  and new ->> 'reason' = 'Ran the photo booth alone at the open day'), 1, 'the log keeps what it was for');
select is((select (data ->> 'count')::int from public.inbox_notes
  where person = '00000000-0000-7000-8000-000000004002' and kind = 'star_given'), 3, 'Amina''s note says how many');

select * from finish();
rollback;
