-- P0.33 Powers list (Figma 33:4557): beside Pictures and tags, how many names typed by guests
-- wait for somebody to say who they are (P5.09). Only the count: the names stay in Media.

create or replace function public.powers_list()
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
      select x.person, x.power, x.event, x.can_view, x.can_edit
      from app.title_powers_of(null) x where x.can_view or x.can_edit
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
        where x.power = pw.key and not x.club), '[]'::jsonb),
      'waiting', case when pw.key = 'pictures' then (
        select count(*) from public.media_tags g where g.typed is not null) end
    ) order by g.sort, pw.sort)
    from public.powers pw left join public.power_groups g on g.key = pw.grp), '[]'::jsonb);
end;
$$;
