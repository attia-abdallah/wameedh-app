-- P0.33 Powers list (PC 33:4557, phone 455:8968): every power in the catalogue's order,
-- with who can edit it club-wide (names), how many can view it club-wide, and who holds
-- it for one workshop or event only (names).
--
-- Holders are the people a title or an extra power gives it to. The app admin and the
-- titles with every power hold everything, so they are left out of every row: listing
-- them everywhere would hide who was actually given what.
-- Seen by the app admin and whoever holds Titles and powers (view or edit).

create function public.powers_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.is_app_admin(me)
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'The powers list needs the titles power' using errcode = '42501';
  end if;
  return coalesce((
    with everything as (
      select h.person from public.title_holders h join public.titles t on t.id = h.title
      where t.builtin = 'app_admin' or t.all_powers
    ),
    held as (
      select h.person, tp.power, h.event, tp.can_view, tp.can_edit
      from public.title_holders h join public.title_powers tp on tp.title = h.title
      union all
      select pp.person, pp.power, pp.event, pp.can_view, pp.can_edit from public.person_powers pp
    ),
    holders as (
      select held.person, held.power, held.event is null as club,
             bool_or(held.can_view) as can_view, bool_or(held.can_edit) as can_edit
      from held
      join public.profiles p on p.id = held.person and p.closed_at is null
      where held.person not in (select person from everything)
      group by held.person, held.power, held.event is null
    )
    select jsonb_agg(jsonb_build_object(
      'key', pw.key,
      'edit', coalesce((
        select jsonb_agg(p.full_name order by lower(p.full_name))
        from holders x join public.profiles p on p.id = x.person
        where x.power = pw.key and x.club and x.can_edit), '[]'::jsonb),
      'view', (select count(*) from holders x where x.power = pw.key and x.club and x.can_view),
      'events', coalesce((
        select jsonb_agg(distinct p.full_name)
        from holders x join public.profiles p on p.id = x.person
        where x.power = pw.key and not x.club), '[]'::jsonb)
    ) order by g.sort, pw.sort)
    from public.powers pw left join public.power_groups g on g.key = pw.grp), '[]'::jsonb);
end;
$$;
comment on function public.powers_list() is 'P0.33: per power, who edits it club-wide, how many view it, and who holds it for one event.';
revoke all on function public.powers_list() from public;
grant execute on function public.powers_list() to authenticated;
