-- P8.10 Your pictures and videos (375:60514, R127): what someone is tagged in and may see,
-- by album, newest first. Hidden ones never show here, whoever asks. Only their own: finding
-- other people's pictures stays the power "Search pictures by person" (R91).
create function public.my_pictures()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Your pictures need an account' using errcode = '42501';
  end if;
  return coalesce((
    with mine as materialized (
      select i.id, i.kind, i.seconds, i.album, i.session, i.created_at, app.media_day(i) as day
        from public.media_items i
       where exists (select 1 from public.media_tags g where g.item = i.id and g.person = me)
         and not i.hidden and app.sees_media(me, i)
    ), numbered as (
      select s.id, row_number() over (partition by s.workshop order by s.position, s.id) as n
        from public.workshop_sessions s
       where s.workshop in (select a.workshop from public.media_albums a where a.id in (select album from mine))
    ), by_album as (
      select m.album, min(m.day) as first, max(m.day) as last,
             -- All of them from one session: it is named.
             case when count(distinct m.session) = 1 and count(m.session) = count(*)
                  then (select n.n from numbered n where n.id = (array_agg(m.session))[1]) end as n,
             jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', m.id, 'kind', m.kind, 'seconds', m.seconds))
                       order by m.created_at desc, m.id desc) as items
        from mine m group by m.album
    )
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'album', a.id, 'kind', a.kind, 'name', coalesce(w.name, a.name), 'n', b.n,
             'first', b.first, 'last', b.last, 'items', b.items))
             order by b.last desc, a.id desc)
      from by_album b
      join public.media_albums a on a.id = b.album
      left join public.workshops w on w.id = a.workshop), '[]'::jsonb);
end;
$$;
comment on function public.my_pictures() is 'P8.10: the pictures and videos someone is tagged in and may see, by album.';
revoke all on function public.my_pictures() from public, anon;
grant execute on function public.my_pictures() to authenticated;
