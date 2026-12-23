-- abdallah, 23 Dec: pictures and videos can be deleted, one or several, and their files go
-- from the club Drive too.
--
-- For the server, in two steps: it asks which files these are, sends them to the Drive's
-- trash (kept there 30 days), then says which are gone. Only those leave their album, so a
-- file Drive didn't take stays where it was. Null: not pictures this person may delete.
create function public.media_delete(viewer uuid, items uuid[], gone boolean)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if coalesce(cardinality(items), 0) not between 1 and 50 then
    raise exception 'Between 1 and 50 pictures' using errcode = '22023';
  end if;
  -- Like rating and hiding. One already deleted is no reason to refuse the others.
  if exists (
    select 1 from public.media_items i join public.media_albums a on a.id = i.album
     where i.id = any (media_delete.items)
       and not (app.holds(viewer, 'pictures', true, a.workshop) and app.sees_media(viewer, i))) then
    return null;
  end if;
  if not gone then
    return coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', i.id, 'file', f.drive_id, 'thumb', f.thumb_drive_id)))
        from public.media_items i join public.files f on f.id = i.file
       where i.id = any (media_delete.items)), '[]'::jsonb);
  end if;
  -- The audit log says who, though the server is the one asking.
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer, 'role', 'service_role')::text, true);
  -- The picture, its comments and who is on it go with the file.
  delete from public.files f using public.media_items i
   where i.file = f.id and i.id = any (media_delete.items);
  return '[]'::jsonb;
end;
$$;
comment on function public.media_delete(uuid, uuid[], boolean) is 'P5.17: the files of pictures to delete, then their deletion once the Drive has them in its trash.';
revoke all on function public.media_delete(uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.media_delete(uuid, uuid[], boolean) to service_role;
