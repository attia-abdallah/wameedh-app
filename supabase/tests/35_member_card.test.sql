-- pgTAP tests for the member card (P0.18).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000035' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'amina', 'Amina Belkacem'), ('02', 'sami', 'Sami Account')) as u (n, name, full_name);
insert into public.title_holders (person, title, event, lasts)
select '00000000-0000-7000-8000-000000003501', t.id, null, 'always' from public.titles t where t.builtin = 'member';

select throws_ok($$select public.my_card()$$, '42501', null, 'signed in only');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003501", "role": "authenticated"}';
select is((public.my_card() ->> 'member')::boolean, true, 'a member has a card');
select ok(public.my_card() ->> 'card' ~ '^W-[0-9]{4,}$', 'with its number');
select is(jsonb_array_length(public.my_card() -> 'titles'), 0, 'Member itself stays off Me''s line');
select ok((public.my_card() ->> 'since') ~ '^\d{4}-\d{2}-\d{2}$', 'and since when');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003502", "role": "authenticated"}';
select is((public.my_card() ->> 'member')::boolean, false, 'an account without a title has no card');

select * from finish();
rollback;
