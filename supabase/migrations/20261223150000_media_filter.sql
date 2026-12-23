-- P5.12 Filter pictures (177:21851). Each picture of an album comes with what the filter asks:
-- its size and photographer for everyone; its rating, who is on it and whether it is hidden
-- only for the pictures power, which also gets the hidden ones, to show when they are asked for.

create or replace function public.media_album(album uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  a public.media_albums;
  runs boolean;
  items jsonb;
begin
  select * into a from public.media_albums x
   where x.id = media_album.album or x.workshop = media_album.album;
  runs := coalesce(app.holds(me, 'pictures', false, a.workshop), false);
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'session', i.session,
           'size', f.size, 'by', coalesce(p.full_name, i.photographer_name))
           || case when runs then jsonb_build_object('rating', i.rating, 'people', app.media_people(i.id),
                                                     'hidden', case when i.hidden then true end)
                   else '{}'::jsonb end)
           order by i.created_at desc, i.id desc)
    into items
    from public.media_items i
    join public.files f on f.id = i.file
    left join public.profiles p on p.id = i.photographer
   where i.album = a.id and (runs or not i.hidden) and app.sees_media(me, i);
  if a.id is null or (items is null and not runs) then
    raise exception 'No such album' using errcode = 'P0002';
  end if;
  return app.album_line(a, me) || jsonb_strip_nulls(jsonb_build_object(
    'edits', app.holds(me, 'pictures', true, a.workshop),
    'to_review', case when runs then (
      select count(*) from public.media_items i
      where i.album = a.id and i.rating is null and not i.hidden and app.sees_media(me, i)) end,
    'days', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', s.id, 'n', s.n, 'day', s.day)) order by s.n)
             from (select x.id, x.day, row_number() over (order by x.position, x.id) as n
                   from public.workshop_sessions x where x.workshop = a.workshop) s),
    'items', coalesce(items, '[]'::jsonb)));
end;
$$;

-- Review filters by size too.
create or replace function public.media_review(album uuid default null, session uuid default null)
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
  if media_review.album is null then
    select x.* into a
      from public.media_albums x join public.media_items i on i.album = x.id
     where i.rating is null and not i.hidden
       and app.holds(me, 'pictures', true, x.workshop) and app.sees_media(me, i)
     order by i.created_at desc, i.id desc limit 1;
    if a.id is null then
      return null;
    end if;
  else
    select * into a from public.media_albums x
     where x.id = media_review.album or x.workshop = media_review.album;
    if a.id is null then
      raise exception 'No such album' using errcode = 'P0002';
    end if;
  end if;
  if not coalesce(app.holds(me, 'pictures', true, a.workshop), false) then
    raise exception 'Reviewing needs the pictures power' using errcode = '42501';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'album', a.id,
    'name', coalesce(a.name, (select w.name from public.workshops w where w.id = a.workshop)),
    'kind', a.kind,
    'session', media_review.session,
    'n', (select s.n from (select x.id, row_number() over (order by x.position, x.id) as n
                           from public.workshop_sessions x where x.workshop = a.workshop) s
          where s.id = media_review.session),
    'items', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'name', f.name,
               'by', coalesce(p.full_name, i.photographer_name), 'at', i.created_at,
               'size', f.size,
               'rating', i.rating, 'hidden', i.hidden, 'shared_with', i.shared_with,
               'people', app.media_people(i.id),
               'comment', (select c.body from public.media_comments c
                           where c.item = i.id and c.person = me
                           order by c.created_at desc, c.id desc limit 1))) order by i.created_at, i.id)
      from public.media_items i
      join public.files f on f.id = i.file
      left join public.profiles p on p.id = i.photographer
      where i.album = a.id and (media_review.session is null or i.session = media_review.session)
        and app.sees_media(me, i)), '[]'::jsonb)));
end;
$$;
