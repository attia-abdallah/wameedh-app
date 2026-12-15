-- pgTAP tests: everyone signed in reads the powers catalogue (Give a title step 3).
begin;
create extension if not exists pgtap with schema extensions;

select plan(4);

select ok(has_table_privilege('authenticated', 'public.powers', 'select'), 'signed in, the powers can be read');
select ok(has_table_privilege('authenticated', 'public.power_groups', 'select'), 'and their groups');
select ok(not has_table_privilege('authenticated', 'public.powers', 'insert'), 'but not written');
select ok(not has_table_privilege('anon', 'public.powers', 'select'), 'nor read before signing in');

select * from finish();
rollback;
