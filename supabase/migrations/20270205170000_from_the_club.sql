-- Edit profile, "From the club" (R58, vision 10; the editor has said "On their profile, under
-- From the club" since 14 Dec, and nothing showed it): the fields admins fill in that the
-- person sees, and changes when the field says so.
-- * "Doesn't want to appear in posts" is never among them, whatever its settings (R143).
-- * The person had whole rows of admin_answers, so the reason kept for the log and who wrote
--   it with them. They go through these functions now, which leave both out.

drop policy "admin answers: the people power reads" on public.admin_answers;
create policy "admin answers: the people power reads" on public.admin_answers
  for select to authenticated using (app.holds((select auth.uid()), 'people', false, null));
drop policy "admin answers: the people power adds" on public.admin_answers;
create policy "admin answers: the people power adds" on public.admin_answers
  for insert to authenticated with check (app.holds((select auth.uid()), 'people', true, null));
drop policy "admin answers: the people power changes" on public.admin_answers;
create policy "admin answers: the people power changes" on public.admin_answers
  for update to authenticated using (app.holds((select auth.uid()), 'people', true, null));
drop policy "admin answers: the people power clears" on public.admin_answers;
create policy "admin answers: the people power clears" on public.admin_answers
  for delete to authenticated using (app.holds((select auth.uid()), 'people', true, null));

create function public.my_club_fields()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
      'key', f.key, 'kind', f.kind, 'label', f.label, 'options', f.options, 'value', a.value,
      'changes', f.person_changes,
      'asks_reason', case when f.person_changes and f.asks_reason then true end)) order by f.position), '[]'::jsonb)
  from public.admin_fields f
  left join public.admin_answers a on a.field = f.id and a.person = (select auth.uid())
  -- Empty and not theirs to fill: nothing to show.
  where f.active and f.person_sees and f.key <> 'no_posts'
    and (a.value is not null or f.person_changes)
    and (select auth.uid()) is not null;
$$;
comment on function public.my_club_fields() is 'P0.19 From the club: the fields admins fill in that the person sees (R58).';
revoke all on function public.my_club_fields() from public, anon;
grant execute on function public.my_club_fields() to authenticated;

-- The person changes their own, where the field says so.
do $do$
declare
  was text := replace(pg_get_functiondef('public.set_admin_answer(uuid,text,jsonb,text)'::regprocedure), E'\r', '');
  piece constant text := 'app.holds(me, ''people'', true, null)';
begin
  if (length(was) - length(replace(was, piece, ''))) / length(piece) <> 1 then
    raise exception 'public.set_admin_answer has changed';
  end if;
  execute replace(was, piece, piece || E'\n      or (target = me and f.person_sees and f.person_changes and f.key <> ''no_posts'')');
end;
$do$;
