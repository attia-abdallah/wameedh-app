-- P5.02 Upload pictures (phone 160:1138, PC 161:1353), for whoever edits pictures, for the
-- club or for one workshop. The files go straight to the club Drive; only the server
-- functions add them here, through media_add. Albums: every published workshop (its album
-- is made with its first picture), and the ones that stand on their own.

-- An album named by its own id or by its workshop's, and whether this person may add to it.
create function app.media_place(viewer uuid, place uuid)
returns table (kind text, workshop uuid, album uuid, name text, day date)
language sql
stable
security definer
set search_path = ''
as $$
  select 'workshop', w.id, a.id, w.name,
         (select min(s.day) from public.workshop_sessions s where s.workshop = w.id)
    from public.workshops w left join public.media_albums a on a.workshop = w.id
   where w.published_at is not null
     and (media_place.place is null or media_place.place in (w.id, a.id))
     and app.holds(media_place.viewer, 'pictures', true, w.id)
  union all
  select a.kind, null, a.id, a.name, a.day
    from public.media_albums a
   where a.workshop is null
     and (media_place.place is null or media_place.place = a.id)
     and app.holds(media_place.viewer, 'pictures', true, null);
$$;
revoke all on function app.media_place(uuid, uuid) from public, anon, authenticated;

-- One limit in bytes, null when off. A megabyte is 1,000,000 bytes, as phones show it.
create function app.upload_limit(which text)
returns bigint
language sql
stable
security definer
set search_path = ''
as $$
  select (l.size * case l.unit when 'GB' then 1000000000 else 1000000 end)::bigint
    from public.upload_limits l where l.key = which and l.limited;
$$;
revoke all on function app.upload_limit(text) from public, anon, authenticated;

-- Step 1, Where: the albums with their sessions, the media team for the photographer list,
-- and the limits, so a file too big is refused before it is sent.
create function public.media_upload_form()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  places jsonb;
begin
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', coalesce(p.workshop, p.album), 'kind', p.kind, 'name', p.name, 'day', p.day,
           'sessions', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', s.id, 'n', s.n, 'day', s.day)) order by s.n)
                        from (select x.id, x.day, row_number() over (order by x.position, x.id) as n
                              from public.workshop_sessions x where x.workshop = p.workshop) s)))
           order by p.day desc nulls last, p.name)
    into places
    from app.media_place(me, null) p;
  if me is null or (places is null and not app.holds(me, 'pictures', true, null)) then
    raise exception 'This needs the pictures power' using errcode = '42501';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'albums', coalesce(places, '[]'::jsonb),
    'team', (select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name) order by p.id <> me, p.full_name)
             from public.profiles p
             where p.full_name is not null
               and (p.id = me or app.holds(p.id, 'pictures', true, null))),
    'pictures_limit', app.upload_limit('pictures'),
    'videos_limit', app.upload_limit('videos')));
end;
$$;
comment on function public.media_upload_form() is 'P5.02 step 1: where pictures can go, who took them, how big they may be.';
revoke all on function public.media_upload_form() from public, anon;
grant execute on function public.media_upload_form() to authenticated;

-- For the server, before it gives a Drive link: the folder's names and the limits. Null when
-- this person may not add to that album, or the session isn't the album's.
create function public.media_upload(viewer uuid, album uuid, session uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'workshop', p.workshop, 'album', p.album, 'name', p.name, 'n', s.n,
    'pictures_limit', app.upload_limit('pictures'), 'videos_limit', app.upload_limit('videos')))
  from app.media_place(media_upload.viewer, media_upload.album) p
  left join lateral (
    select x.n from (select y.id, row_number() over (order by y.position, y.id) as n
                     from public.workshop_sessions y where y.workshop = p.workshop) x
    where x.id = media_upload.session) s on true
  where media_upload.album is not null and (media_upload.session is null or s.n is not null);
$$;
comment on function public.media_upload(uuid, uuid, uuid) is 'P5.02: whether and where the server puts an uploaded picture.';
revoke all on function public.media_upload(uuid, uuid, uuid) from public, anon, authenticated;
grant execute on function public.media_upload(uuid, uuid, uuid) to service_role;

-- For the server, once Drive has the file: records it and puts it in its album. Asked twice
-- for one file (the answer was lost on the way), it gives the same picture again.
create function public.media_add(viewer uuid, item jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  p record;
  place uuid;
  f uuid;
  made uuid;
  took uuid := (item ->> 'photographer')::uuid;
begin
  select i.id into made from public.media_items i join public.files x on x.id = i.file
   where x.drive_id = item ->> 'drive_id' and i.uploaded_by = viewer;
  if made is not null then
    return made;
  end if;
  if public.media_upload(viewer, (item ->> 'album')::uuid, (item ->> 'session')::uuid) is null then
    raise exception 'Not an album this person adds to' using errcode = '42501';
  end if;
  select * into p from app.media_place(viewer, (item ->> 'album')::uuid);
  -- Only someone of the media team, or the uploader, is credited by their account.
  if took is not null and took <> viewer and not app.holds(took, 'pictures', true, null) then
    raise exception 'Not on the media team' using errcode = '22023';
  end if;
  place := p.album;
  if place is null then
    insert into public.media_albums (kind, workshop, created_by) values ('workshop', p.workshop, viewer)
      on conflict (workshop) do update set workshop = excluded.workshop
      returning id into place;
  end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
    values (item ->> 'drive_id', item ->> 'thumb', item ->> 'name', item ->> 'mime',
            (item ->> 'size')::bigint, 'media', viewer)
    returning id into f;
  insert into public.media_items (album, session, file, kind, seconds, photographer, photographer_name, shared_with, uploaded_by)
    values (place, (item ->> 'session')::uuid, f, item ->> 'kind', (item ->> 'seconds')::int, took,
            case when took is null then nullif(btrim(item ->> 'photographer_name'), '') end,
            coalesce(item ->> 'shared_with', 'album'), viewer)
    returning id into made;
  return made;
end;
$$;
comment on function public.media_add(uuid, jsonb) is 'P5.02: an uploaded picture or video, added to its album by the server.';
revoke all on function public.media_add(uuid, jsonb) from public, anon, authenticated;
grant execute on function public.media_add(uuid, jsonb) to service_role;

-- "Members see them once they're reviewed and shared" (160:1827): until a picture is rated,
-- only whoever runs Media sees it.
create or replace function app.sees_media(person uuid, item public.media_items)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case
    when app.is_app_admin(sees_media.person) then true
    when item.shared_with = 'admin' then false
    when app.holds(sees_media.person, 'pictures', false,
           (select a.workshop from public.media_albums a where a.id = item.album)) then true
    when item.rating is null or item.hidden or item.shared_with = 'media' then false
    when item.shared_with = 'board' then exists (
      select 1 from public.title_holders h join public.titles t on t.id = h.title
      where h.person = sees_media.person and h.event is null
        and (t.on_board or t.all_powers or t.builtin = 'board_member'))
    else exists (
      select 1 from public.media_albums a left join public.workshops w on w.id = a.workshop
      where a.id = item.album
        and case when a.workshop is null or w.audience is null then sees_media.person is not null
                 else app.audience_can(sees_media.person, w.audience, false) end
        and (a.workshop is null or w.published_at is not null))
  end;
$$;
