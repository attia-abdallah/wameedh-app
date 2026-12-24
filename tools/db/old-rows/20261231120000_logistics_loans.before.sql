-- Loans as they were written before borrowers existed: a name and a number each time. Invented.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000008601', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'old@example.com', '', now(), '{"full_name": "Account Eightysix"}');
insert into public.person_powers (person, power, can_view, can_edit) values ('00000000-0000-7000-8000-000000008601', 'inventory', true, true);
insert into public.items (id, code, name, total) values ('00000000-0000-7000-8000-0000000086a1', 'T86-001', 'Uno 86', 40), ('00000000-0000-7000-8000-0000000086a2', 'T86-002', 'Servo 86', 40);
insert into public.loans (id, person, name, phone, purpose, lent_at)
select ('00000000-0000-7000-8000-0000000086' || n)::uuid, person::uuid, name, phone, purpose, day::timestamptz
from (values
  -- One person, one number, three spellings, on different days.
  ('d1', null, 'nadir  belkacemi', '0555 00 00 01', 'Line follower', '2026-10-01'),
  ('d2', null, 'Belkacemi Nadir', '+213 555 00 00 01', null, '2026-10-20'),
  ('d3', null, 'Nadîr Belkassemi', '0555000001', 'Robot arm', '2026-11-03'),
  -- Two people who gave the same number.
  ('d4', null, 'Farid Example', '0555 00 00 02', null, '2026-10-02'),
  ('d5', null, 'Souad Sample', '0555 00 00 02', null, '2026-10-05'),
  -- No number: the same name is the same person.
  ('d6', null, 'Walid Nonumber', null, null, '2026-10-06'),
  ('d7', null, 'walid nonumber', '  ', null, '2026-10-09'),
  -- A project, twice, whose lead also borrowed alone.
  ('d8', null, 'Smart bin', '0555 00 00 01', 'Team of Nadir Belkacemi', '2026-10-10'),
  ('d9', null, 'smart bin', '0555000001', 'team of  Nadir Belkacemi ', '2026-10-15'),
  -- Another project of the same name, by someone else.
  ('da', null, 'Smart bin', '0555 00 00 03', 'Team of Souad Sample', '2026-10-16'),
  ('db', '00000000-0000-7000-8000-000000008601', 'As then', null, 'Team of nobody', '2026-10-17')) as l (n, person, name, phone, purpose, day);
insert into public.loan_items (loan, item, lent, back)
select l.id, i.id, 2, case when l.name = 'Farid Example' then 2 else 0 end from public.loans l cross join public.items i where i.code like 'T86-%';
