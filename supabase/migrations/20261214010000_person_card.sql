-- P0.30 People, the inspector: one person's titles and the powers they hold, from their
-- titles and from powers given to them alone (vision 5.1). Who may open People (the
-- people power, or Titles and powers) reads it.

create function public.person_card(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.holds(me, 'people', false, null)
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'People needs the people power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'titles', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'name', t.name, 'builtin', t.builtin,
        'since', to_char(h.since at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        'event', h.event)) order by t.sort, t.name)
      from public.title_holders h join public.titles t on t.id = h.title
      where h.person = target), '[]'::jsonb),
    'powers', coalesce((
      with held as (
        -- A title with every power (App admin, President) holds them all, club-wide.
        select p.key as power, null::uuid as event, true as can_view, true as can_edit
        from public.title_holders h join public.titles t on t.id = h.title, public.powers p
        where h.person = target and t.all_powers
        union all
        select tp.power, h.event, tp.can_view, tp.can_edit
        from public.title_holders h join public.title_powers tp on tp.title = h.title
        where h.person = target
        union all
        select pp.power, pp.event, pp.can_view, pp.can_edit
        from public.person_powers pp where pp.person = target
      )
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', x.power, 'event', x.event, 'view', x.v, 'edit', x.e)) order by p.sort, x.event nulls first)
      from (select power, event, bool_or(can_view) as v, bool_or(can_edit) as e
            from held group by power, event) x
      join public.powers p on p.key = x.power
      -- A per-event grant adds nothing when the same power is held club-wide.
      where x.event is null or not exists (
        select 1 from held c where c.power = x.power and c.event is null
          and (c.can_edit or not x.e))), '[]'::jsonb));
end;
$$;
comment on function public.person_card(uuid) is
  'P0.30 inspector: a person''s titles (name, since, event) and the powers they hold (view, edit, event), for those who can open People.';
revoke all on function public.person_card(uuid) from public;
grant execute on function public.person_card(uuid) to authenticated;
