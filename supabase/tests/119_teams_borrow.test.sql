-- pgTAP tests for the teams of a workshop that borrow (P9.04 with P2.05).
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

-- 1 lends; 2 to 4 are accepted, 5 only applied.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000119' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '119@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n || ' Nineteen')
  from generate_series(1, 5) n;
insert into public.person_powers (person, power, can_view, can_edit) values ('00000000-0000-7000-8000-000000011901', 'inventory', true, true);
insert into public.workshops (id, name, slug, audience, published_at, seats) values
  ('00000000-0000-7000-8000-0000000119a1', 'Borrowing 119', 'borrowing-119', '{"see": {"mode": "accounts"}}', now(), 12);
insert into public.workshop_groups (id, workshop, position, name) values
  ('00000000-0000-7000-8000-0000000119b1', '00000000-0000-7000-8000-0000000119a1', 0, 'Morning');
insert into public.workshop_teams (id, workshop, grp, position, name) values
  ('00000000-0000-7000-8000-0000000119c1', '00000000-0000-7000-8000-0000000119a1', '00000000-0000-7000-8000-0000000119b1', 0, 'Volt 119'),
  ('00000000-0000-7000-8000-0000000119c2', '00000000-0000-7000-8000-0000000119a1', '00000000-0000-7000-8000-0000000119b1', 4, null),
  ('00000000-0000-7000-8000-0000000119c3', '00000000-0000-7000-8000-0000000119a1', null, 0, 'Empty 119');
insert into public.workshop_applications (id, workshop, person, status)
select ('00000000-0000-7000-8000-0000001191' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-7000-8000-0000000119a1',
       ('00000000-0000-7000-8000-0000000119' || lpad(n::text, 2, '0'))::uuid, case when n = 5 then 'sent' else 'accepted' end
  from generate_series(2, 5) n;
insert into public.workshop_places (application, grp, team) values
  ('00000000-0000-7000-8000-000000119102', '00000000-0000-7000-8000-0000000119b1', '00000000-0000-7000-8000-0000000119c1'),
  ('00000000-0000-7000-8000-000000119103', '00000000-0000-7000-8000-0000000119b1', '00000000-0000-7000-8000-0000000119c1'),
  ('00000000-0000-7000-8000-000000119104', '00000000-0000-7000-8000-0000000119b1', '00000000-0000-7000-8000-0000000119c2');
insert into public.items (id, code, name, total) values ('00000000-0000-7000-8000-0000000119d1', 'T19-001', 'Board 119', 9);

select ok(not has_function_privilege('authenticated', 'app.loan_groups()', 'execute'), 'read by Lend only');
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011902", "role": "authenticated"}';
select throws_ok($$ select public.borrowers_find('volt 119') $$, '42501', null, 'not for a member');
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011901", "role": "authenticated"}';
select is(public.borrowers_find('volt 119') -> 0 ->> 'source', 'team', 'a workshop''s team is found');
select is(public.borrowers_find('volt 119') -> 0 ->> 'event', 'Borrowing 119, Morning', 'with its workshop and its group');
select is(jsonb_path_query_array(public.borrowers_find('volt 119'), '$[0].members[*].name'), '["Person 2 Nineteen", "Person 3 Nineteen"]'::jsonb, 'and who is in it');
reset role;
select is((select name from app.loan_groups() where id = '00000000-0000-7000-8000-0000000119c2'), 'Team 2', 'without a name, its number in its group');
select ok(not exists (select 1 from app.loan_groups() where id = '00000000-0000-7000-8000-0000000119c3'), 'one nobody is in can''t borrow');

-- Lent to, then the team changes and goes.
set local role authenticated;
select ok(public.loan_lend('00000000-0000-7000-8000-0000000119e1', '{"source": "team", "id": "00000000-0000-7000-8000-0000000119c1"}',
  '[{"item": "00000000-0000-7000-8000-0000000119d1", "n": 1}]', 'A demo', null, null, null) ? 'loan', 'it is lent to');
reset role;
update public.workshop_applications set status = 'declined' where id = '00000000-0000-7000-8000-000000119103';
create function pg_temp.who119() returns jsonb language sql security definer as
$$ select app.group_members(b) from public.borrowers b where b.source_id = '00000000-0000-7000-8000-0000000119c1' $$;
select is(jsonb_path_query_array(pg_temp.who119(), '$[*].name'), '["Person 2 Nineteen"]'::jsonb, 'its people are those of now');
delete from public.workshop_teams where id = '00000000-0000-7000-8000-0000000119c1';
select ok(jsonb_array_length(pg_temp.who119()) > 0, 'when it is gone, who borrowed is still known');
select is((select app.borrower_name(b) from public.borrowers b where b.source_id = '00000000-0000-7000-8000-0000000119c1'), 'Volt 119', 'by its name');

select * from finish();
rollback;
