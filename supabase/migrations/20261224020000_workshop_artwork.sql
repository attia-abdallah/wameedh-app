-- P1.13 Artwork (abdallah, 23 Dec): a workshop's picture, shown on its box in Workshops and
-- at the top of its page. Whoever edits the part (the pictures power, or its ticket) uploads
-- it through the server; the file sits in the workshop's folder on the club Drive.
alter table public.files drop constraint files_purpose_check;
alter table public.files add constraint files_purpose_check
  check (purpose in ('profile_photo', 'font', 'application_file', 'media', 'workshop_artwork'));

-- For the server: the workshop's name, when this person may change its picture; else null.
create function public.workshop_artwork_place(viewer uuid, workshop uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select w.name from public.workshops w
   where w.id = workshop_artwork_place.workshop and app.edits_part(workshop_artwork_place.viewer, 'artwork', w.id);
$$;
comment on function public.workshop_artwork_place(uuid, uuid) is 'P1.13: the workshop''s name for who may change its picture; the server asks.';
revoke all on function public.workshop_artwork_place(uuid, uuid) from public, anon, authenticated;
grant execute on function public.workshop_artwork_place(uuid, uuid) to service_role;

-- For the server: the uploaded file becomes the picture, or null takes it away. Answers the
-- new file's id and the Drive files of the one before, for the trash; null: not allowed.
create function public.workshop_artwork_set(viewer uuid, workshop uuid, file jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  w public.workshops;
  prior public.files;
  made uuid;
begin
  select * into w from public.workshops x where x.id = workshop_artwork_set.workshop for update;
  if not found or not app.edits_part(viewer, 'artwork', w.id) then
    return null;
  end if;
  select * into prior from public.files f where f.id = w.artwork;
  if file is not null then
    insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
    values (file ->> 'drive_id', file ->> 'thumb', file ->> 'name', file ->> 'mime', (file ->> 'size')::bigint,
            'workshop_artwork', viewer)
    returning id into made;
  end if;
  update public.workshops x set artwork = made, updated_at = now() where x.id = w.id;
  if prior.id is not null then
    delete from public.files f where f.id = prior.id;
  end if;
  return jsonb_strip_nulls(jsonb_build_object('picture', made,
    'before', to_jsonb(array_remove(array[prior.drive_id, prior.thumb_drive_id], null))));
end;
$$;
comment on function public.workshop_artwork_set(uuid, uuid, jsonb) is 'P1.13: sets, replaces or takes away a workshop''s picture; the server asks.';
revoke all on function public.workshop_artwork_set(uuid, uuid, jsonb) from public, anon, authenticated;
grant execute on function public.workshop_artwork_set(uuid, uuid, jsonb) to service_role;

-- For the server: the Drive id of the picture's copy, for whoever may open the workshop's
-- page, works on it, or has a ticket for it. A null viewer is a visitor.
create function public.workshop_artwork_file(viewer uuid, workshop uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select f.thumb_drive_id
    from public.workshops w join public.files f on f.id = w.artwork
   where w.id = workshop_artwork_file.workshop
     and ((w.published_at is not null
           and case when w.audience is null then viewer is not null
                    else app.audience_can(viewer, w.audience, false) end)
          or coalesce(app.works_on(viewer, w.id), false)
          or app.ticket_gives(viewer, null, w.id));
$$;
comment on function public.workshop_artwork_file(uuid, uuid) is 'P1.13: the Drive id of a workshop''s picture, for the server functions only.';
revoke all on function public.workshop_artwork_file(uuid, uuid) from public, anon, authenticated;
grant execute on function public.workshop_artwork_file(uuid, uuid) to service_role;

-- The page (and so All) and the editor say which picture; a new one has a new id.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.workshop_page(text)'::regprocedure, '''name'', w.name,'),
    ('public.workshop_editor(uuid)'::regprocedure, '''name'', w.name,')) v (fn, old)
  loop
    was := pg_get_functiondef(f.fn);
    now_is := replace(was, f.old, f.old || E'\n    ''picture'', w.artwork,');
    if now_is = was then raise exception '% doesn''t say its name', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
