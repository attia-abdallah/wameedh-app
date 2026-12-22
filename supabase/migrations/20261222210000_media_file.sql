-- P5.01: the file behind one picture, for the server function that sends it: its small copy.
-- Null when this person may not see it, so a guessed id says nothing. `viewer` is null for a visitor.
create function public.media_file(viewer uuid, item uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select f.thumb_drive_id
  from public.media_items i
  join public.files f on f.id = i.file
  where i.id = media_file.item and app.sees_media(media_file.viewer, i);
$$;
comment on function public.media_file(uuid, uuid) is
  'P5.01: the Drive id of a picture''s small copy, for the server functions only.';
revoke all on function public.media_file(uuid, uuid) from public, anon, authenticated;
grant execute on function public.media_file(uuid, uuid) to service_role;
