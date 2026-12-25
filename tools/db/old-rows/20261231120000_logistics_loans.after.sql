begin;
create extension if not exists pgtap with schema extensions;
select plan(13);
create function pg_temp.of(n text) returns public.borrowers language sql as
$$ select b.* from public.loans l join public.borrowers b on b.id = l.borrower where l.id = ('00000000-0000-7000-8000-0000000086' || n)::uuid $$;

select is((select count(*)::int from public.loans), 11, 'no loan is lost');
select is((select count(*)::int from public.loan_items where lent = 2), 22, 'nor a line of one');
select is((select count(distinct (pg_temp.of(n)).id)::int from unnest(array['d1', 'd2', 'd3']) n), 1, 'three spellings and one number are one person');
select is((pg_temp.of('d1')).name, 'Nadîr Belkassemi', 'called as they were last');
select isnt((pg_temp.of('d4')).id, (pg_temp.of('d5')).id, 'two people with one number stay two');
select is((pg_temp.of('d6')).id, (pg_temp.of('d7')).id, 'without a number, the same name is one person');
select ok((pg_temp.of('d8')).grouped and (pg_temp.of('d8')).id = (pg_temp.of('d9')).id, 'a project is one group');
select is(app.group_members(pg_temp.of('d8')), '[{"name": "Nadir Belkacemi", "phone": "0555000001", "lead": true}]'::jsonb, 'with its lead and the number to call');
select isnt((pg_temp.of('d8')).id, (pg_temp.of('da')).id, 'another lead''s project of the same name is another');
select is((select array_agg(purpose order by id) from public.loans where purpose is not null), array['Line follower', 'Robot arm', 'Team of nobody'], 'the other purposes stay');
select ok((pg_temp.of('db')).person = '00000000-0000-7000-8000-000000008601' and not (pg_temp.of('db')).grouped, 'an account keeps its loan');
select is((select count(*)::int from public.borrowers), 7, 'and nobody else is there');
set local role authenticated;
select set_config('request.jwt.claims', '{"sub": "00000000-0000-7000-8000-000000008601", "role": "authenticated"}', true);
select is(jsonb_array_length(public.logistics_loans() -> 'loans'), 10, 'the loans that are out show, not the one given back');
select * from finish();
rollback;
