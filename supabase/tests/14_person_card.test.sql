-- pgTAP tests for the person_card migration (P0.30 People, the inspector).
begin;
create extension if not exists pgtap with schema extensions;

select plan(6);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000001' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('41', 'boss', 'Boss'), ('42', 'amina', 'Amina Belkacem'), ('43', 'sara', 'Sara Meziane')) as u (n, name, full_name);

insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000141', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000142', id from public.titles where builtin = 'media_team';
-- Workshops for one event on top of the title's club-wide view: it adds edit there.
insert into public.person_powers (person, power, event, can_view, can_edit)
values ('00000000-0000-7000-8000-000000000142', 'workshops', '00000000-0000-7000-8000-0000000001ee', true, true),
       ('00000000-0000-7000-8000-000000000142', 'pictures', '00000000-0000-7000-8000-0000000001ee', true, false);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000143", "role": "authenticated"}';
select throws_ok($$select public.person_card('00000000-0000-7000-8000-000000000142')$$, '42501', null,
  'a member without the power cannot open someone''s card');
reset role;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000141", "role": "authenticated"}';
create temp table c as select public.person_card('00000000-0000-7000-8000-000000000142') as card;
select is((select card -> 'titles' -> 0 ->> 'name' from c), 'Media team', 'the card lists her title');
select is((select card -> 'powers' -> 0 ->> 'key' from c), 'workshops', 'powers come in the catalogue''s order');
select is((select jsonb_array_length(card -> 'powers') from c), 4,
  'workshops club-wide and for one event, pictures and club posts; the per-event view of pictures adds nothing');
select is((select card -> 'powers' -> 1 ->> 'edit' from c), 'true', 'the per-event workshops power can edit');
select is((select jsonb_array_length(public.person_card('00000000-0000-7000-8000-000000000141') -> 'powers')),
  (select count(*)::int from public.powers), 'the app admin holds every power');

select * from finish();
rollback;
