-- What someone is called by: a first name of two words stays whole ("عبد الله", "Abd El Kader",
-- "Nour El Dine"), as the app says it (crates/ui/src/shared/names.rs). Used by the results
-- (P2.19) and the greeting of an email (P2.14).

create function app.first_name(full_name text)
returns text
language sql
immutable
set search_path = ''
as $$
  select case
    when w[1] in ('abd', 'عبد') and w[2] in ('el', 'al', 'ul', 'er', 'es') and w[3] is not null then array_to_string(o[1:3], ' ')
    when w[1] in ('abd', 'abdel', 'abdul', 'عبد') and w[2] is not null then array_to_string(o[1:2], ' ')
    when w[2] in ('el', 'al', 'ul', 'ed', 'eddine', 'el-dine') and w[3] in ('eddine', 'edine', 'el-dine', 'ed-dine', 'dine', 'الدين') then array_to_string(o[1:3], ' ')
    when w[2] in ('eddine', 'edine', 'el-dine', 'ed-dine', 'الدين') then array_to_string(o[1:2], ' ')
    else coalesce(o[1], '') end
    from (select regexp_split_to_array(btrim(full_name), '\s+') as o,
                 regexp_split_to_array(lower(btrim(full_name)), '\s+') as w) x;
$$;
comment on function app.first_name(text) is 'What someone is called by, the same as in the app.';
revoke all on function app.first_name(text) from public, anon, authenticated;

do $do$
declare
  f regprocedure;
  was text;
  now_is text;
begin
  foreach f in array array['app.fill_result(text, text, bigint)', 'app.greet(text, text, text)']::regprocedure[] loop
    was := pg_get_functiondef(f);
    now_is := replace(was, 'split_part(btrim(full_name), '' '', 1)', 'app.first_name(full_name)');
    if now_is = was then raise exception '% is not the one expected', f; end if;
    execute now_is;
  end loop;
end;
$do$;
