-- P3.06: Workshop management shows for a mentor too, who may be on no workshop's team. After
-- 20270120090000, which writes my_powers() anew.
do $do$
declare
  was text := pg_get_functiondef('public.my_powers()'::regprocedure);
  old text := 'or exists (select 1 from public.workshop_team m where m.person = (select auth.uid())),';
  now_is text := replace(was, old, 'or exists (select 1 from public.workshop_team m where m.person = (select auth.uid()))
             or exists (select 1 from public.workshop_teams t where t.mentor = (select auth.uid())),');
begin
  if now_is = was then raise exception 'my_powers isn''t as expected'; end if;
  execute now_is;
end;
$do$;
