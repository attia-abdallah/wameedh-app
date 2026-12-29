-- The throwaway database starts with the real one's default rights (supabase/roles.sql): a new
-- table or function is nobody's until a migration grants it.
begin;
create extension if not exists pgtap with schema extensions;
select plan(4);

create table public.just_made (id int);
create function public.just_made_too() returns int language sql as 'select 1';
revoke all on function public.just_made_too() from public;

select ok(not has_table_privilege('anon', 'public.just_made', 'select, insert, update, delete'), 'a visitor has nothing on a new table');
select ok(not has_table_privilege('authenticated', 'public.just_made', 'select, insert, update, delete'), 'nor has a member');
select ok(not has_function_privilege('anon', 'public.just_made_too()', 'execute'), 'a visitor can''t call a new function closed to all');
select ok(not has_function_privilege('authenticated', 'public.just_made_too()', 'execute'), 'nor can a member');

select * from finish();
rollback;
