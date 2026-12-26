-- Loans and their history as they were before 20270110: as many as the club has. Invented.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000012101', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'old121@example.com', '', now(), '{"full_name": "Account Onetwentyone"}');
insert into public.person_powers (person, power, can_view, can_edit) values ('00000000-0000-7000-8000-000000012101', 'inventory', true, true);
insert into public.items (id, code, name, total)
  select ('00000000-0000-7000-8000-0000001210' || lpad(n::text, 2, '0'))::uuid, 'T121-' || lpad(n::text, 3, '0'), 'Item ' || n, 60 from generate_series(1, 25) n;
insert into public.borrowers (id, name) select ('00000000-0000-7000-8000-0000001211' || lpad(n::text, 2, '0'))::uuid, 'Borrower ' || n from generate_series(1, 25) n;
insert into public.loans (id, borrower, name, lent_at)
  select ('00000000-0000-7000-8000-0000001212' || lpad(n::text, 2, '0'))::uuid, ('00000000-0000-7000-8000-0000001211' || lpad(n::text, 2, '0'))::uuid,
         'Borrower ' || n, timestamptz '2026-09-01 12:00+01' + n * interval '1 day' from generate_series(1, 25) n;
-- Three loans of six lines and twenty-two of about five: 122.
insert into public.loan_items (loan, item, lent, back, pos)
  select l.id, i.id, 1 + (l.n + i.n) % 4, case when l.n <= 5 then 1 else 0 end, i.n
    from (select x.id, row_number() over (order by x.id)::int as n from public.loans x) l
    join (select x.id, row_number() over (order by x.id)::int as n from public.items x where x.code like 'T121-%') i
      on i.n <= case when l.n <= 22 then 5 else 4 end;
insert into public.item_events (item, kind, n, who, at, loan)
  select li.item, 'lent', li.lent, l.name, l.lent_at, l.id from public.loan_items li join public.loans l on l.id = li.loan;
insert into public.item_events (item, kind, n, who, at, loan, note)
  select li.item, 'back', li.back, l.name, l.lent_at + interval '3 days', l.id, 'Fine' from public.loan_items li join public.loans l on l.id = li.loan where li.back > 0;
create table public.before_121 as
  select (select count(*) from public.loans) as loans, (select count(*) from public.loan_items) as lines,
         (select sum(lent) from public.loan_items) as lent, (select sum(back) from public.loan_items) as back,
         (select sum(total) from public.items) as total, (select md5(string_agg(l::text, '|' order by l.id)) from public.loans l) as rows,
         (select md5(string_agg(li::text, '|' order by li.id)) from public.loan_items li) as line_rows,
         (select md5(string_agg(concat_ws('/', e.id, e.item, e.kind, e.n, e.who, e.note, e.at, e.move, e.loan), '|' order by e.id)) from public.item_events e) as events;
