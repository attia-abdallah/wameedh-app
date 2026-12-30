-- P1.03 not eligible (55:2088): "For IGEE students. Your profile says you aren't one; if
-- that's wrong, edit your profile." Somebody who sees a workshop but can't apply is told
-- which answer of their profile doesn't fit. Only when who can apply is one group of
-- conditions: with several joined by "or", no single answer is the one missed.
create function app.audience_missed(person uuid, rule jsonb)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with groups as (
    select g.value as conds from jsonb_array_elements(coalesce(rule -> 'apply' -> 'groups', '[]'::jsonb)) g
     where rule -> 'apply' ->> 'mode' = 'conditions'
       and exists (select 1 from jsonb_array_elements(g.value) c where app.condition_ready(c.value))
  ), missed as (
    select c.value as c, c.ordinality as n
      from groups g, jsonb_array_elements(g.conds) with ordinality c
     where (select count(*) from groups) = 1 and app.condition_ready(c.value) and not app.condition_matches(person, c.value)
  )
  select jsonb_strip_nulls(jsonb_build_object(
           'key', q.key, 'label', q.label, 'op', m.c ->> 'op', 'options', q.options,
           'want', case when jsonb_typeof(m.c -> 'value') = 'array' then m.c -> 'value' else jsonb_build_array(m.c -> 'value') end,
           'mine', (select case when jsonb_typeof(a.value) = 'array' then a.value else jsonb_build_array(a.value) end
                      from public.profile_answers a
                     where a.question = q.id and a.person = audience_missed.person and a.value <> 'null'::jsonb)))
    from missed m join public.profile_questions q on q.key = m.c ->> 'key' and q.active
   -- A title or a power that is missed too is nothing the profile can fix.
   where not exists (select 1 from missed x where x.c ->> 'on' <> 'question')
   order by m.n limit 1;
$$;
revoke all on function app.audience_missed(uuid, jsonb) from public, anon, authenticated;
comment on function app.audience_missed(uuid, jsonb) is 'P1.03: the profile answer that keeps this person from applying, when one does.';

do $do$
declare
  was text := replace(pg_get_functiondef('public.workshop_page(text)'::regprocedure), E'\r', '');
  now_is text := replace(was, '''picked'', app.picked_only(w.audience),',
    '''picked'', app.picked_only(w.audience),
    ''missed'', case when mine.id is null and me is not null and w.audience is not null
                        and not app.audience_can(me, w.audience, true) then app.audience_missed(me, w.audience) end,');
begin
  if now_is = was then
    raise exception 'workshop_page has changed';
  end if;
  execute now_is;
end;
$do$;
