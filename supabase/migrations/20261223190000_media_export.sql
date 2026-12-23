-- P5.10 Export an album (171:21563, R57): what its list says of every picture, hidden ones
-- too, marked. For the pictures power; the files themselves come through the server.
create function public.media_export(album uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  a public.media_albums;
begin
  select * into a from public.media_albums x
   where x.id = media_export.album or x.workshop = media_export.album;
  if me is null or not coalesce(app.holds(me, 'pictures', false, a.workshop), false) then
    raise exception 'Exporting an album needs the pictures power' using errcode = '42501';
  end if;
  if a.id is null then
    raise exception 'No such album' using errcode = 'P0002';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'id', i.id, 'kind', i.kind, 'name', f.name, 'size', f.size, 'n', s.n,
             'rating', i.rating, 'hidden', case when i.hidden then true end,
             'people', app.media_people(i.id),
             'by', coalesce(p.full_name, i.photographer_name),
             'day', (i.created_at at time zone 'Africa/Algiers')::date,
             'comments', (select jsonb_agg(jsonb_build_object('by', cp.full_name, 'at', c.created_at, 'body', c.body)
                                           order by c.created_at, c.id)
                            from public.media_comments c left join public.profiles cp on cp.id = c.person
                           where c.item = i.id)))
             order by s.n nulls last, i.created_at, i.id)
      from public.media_items i
      join public.files f on f.id = i.file
      left join public.profiles p on p.id = i.photographer
      left join (select x.id, row_number() over (order by x.position, x.id) as n
                   from public.workshop_sessions x where x.workshop = a.workshop) s on s.id = i.session
     where i.album = a.id and app.sees_media(me, i)), '[]'::jsonb);
end;
$$;
comment on function public.media_export(uuid) is 'P5.10: the list of an album''s pictures, for the pictures power.';
revoke all on function public.media_export(uuid) from public, anon;
grant execute on function public.media_export(uuid) to authenticated;
