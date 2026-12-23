-- P5.15 Folders (vision 9; abdallah, 11 and 23 Dec): what belongs to no workshop, event,
-- competition or trip. A folder is an album of its own kind, so review, tags, search, export
-- and delete work in it as anywhere; it can sit inside another, and has its own description
-- and its own people. Who edits pictures makes, changes and deletes them.
alter table public.media_albums drop constraint media_albums_kind_check;
alter table public.media_albums add constraint media_albums_kind_check
  check (kind in ('workshop', 'event', 'competition', 'trip', 'folder'));
alter table public.media_albums
  -- A folder that holds others is not deleted over them.
  add column parent uuid references public.media_albums (id) on delete restrict,
  add column description text check (length(btrim(description)) between 1 and 600),
  add constraint media_albums_folder check (kind = 'folder' or (parent is null and description is null));
-- Two folders side by side don't share a name.
create unique index media_folders_name on public.media_albums (parent, lower(btrim(name))) nulls not distinct
  where kind = 'folder';
create index media_albums_parent on public.media_albums (parent) where parent is not null;

create table public.media_folder_people (
  id uuid primary key default app.uuid_v7(),
  folder uuid not null references public.media_albums (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  added_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  unique (folder, person)
);
create index media_folder_people_person on public.media_folder_people (person);
create index media_folder_people_added_by on public.media_folder_people (added_by);
comment on table public.media_folder_people is 'P5.15: the people of a folder itself; those tagged in its pictures join them by themselves.';
alter table public.media_folder_people enable row level security;
revoke all on public.media_folder_people from anon, authenticated;
create trigger media_folder_people_audit after delete on public.media_folder_people
  for each row execute function app.audit();

-- A folder and everything under it.
create function app.folder_under(folder uuid)
returns setof uuid
language sql
stable
security definer
set search_path = ''
as $$
  with recursive under as (
    select folder_under.folder as id
    union
    select a.id from public.media_albums a join under u on a.parent = u.id
  )
  select id from under;
$$;
revoke all on function app.folder_under(uuid) from public, anon, authenticated;

-- Its way down from Folders: the first is the outermost, the last is itself.
create function app.folder_path(folder uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with recursive up as (
    select a.id, a.name, a.parent, 1 as step from public.media_albums a where a.id = folder_path.folder and a.kind = 'folder'
    union all
    select a.id, a.name, a.parent, u.step + 1 from public.media_albums a join up u on a.id = u.parent
  )
  select jsonb_agg(jsonb_build_object('id', id, 'name', name) order by step desc) from up;
$$;
revoke all on function app.folder_path(uuid) from public, anon, authenticated;

-- "3 folders, 140 pictures": the folders straight in it, everything under it, its three newest.
create function app.folder_card(a public.media_albums, viewer uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with seen as materialized (
    select i.id, i.kind, i.seconds, i.created_at from public.media_items i
     where i.album in (select app.folder_under(a.id)) and not i.hidden and app.sees_media(viewer, i)
  )
  select jsonb_build_object(
    'id', a.id, 'name', a.name,
    'folders', (select count(*) from public.media_albums x where x.parent = a.id),
    'pictures', (select count(*) from seen where kind = 'picture'),
    'videos', (select count(*) from seen where kind = 'video'),
    'strip', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'kind', p.kind, 'seconds', p.seconds)) order by p.created_at desc, p.id desc)
        from (select * from seen order by created_at desc, id desc limit 3) p), '[]'::jsonb));
$$;
revoke all on function app.folder_card(public.media_albums, uuid) from public, anon, authenticated;

-- The folders in one, or the outermost ones, by name.
create function app.folder_cards(folder uuid, viewer uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(app.folder_card(a, viewer) order by lower(a.name), a.id), '[]'::jsonb)
    from public.media_albums a
   where a.kind = 'folder' and a.parent is not distinct from folder_cards.folder;
$$;
revoke all on function app.folder_cards(uuid, uuid) from public, anon, authenticated;

create function public.media_folders()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'pictures', false, null) then
    raise exception 'Folders need the pictures power' using errcode = '42501';
  end if;
  return jsonb_build_object('edits', app.holds(me, 'pictures', true, null), 'folders', app.folder_cards(null, me));
end;
$$;
comment on function public.media_folders() is 'P5.15 Folders: the outermost ones.';
revoke all on function public.media_folders() from public, anon;
grant execute on function public.media_folders() to authenticated;

-- What a folder adds to its album: the way to it, what it says, what is in it, who it is
-- about. "tagged" are the folder's own people; the others come from its pictures.
create function app.folder_about(a public.media_albums, viewer uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with own as (
    select t.person, 0 as rank, min(t.created_at) as at from public.media_folder_people t where t.folder = a.id group by t.person
  ), shown as (
    select g.person, 1 as rank, min(g.created_at) as at
      from public.media_tags g join public.media_items i on i.id = g.item
     where g.person is not null and i.album in (select app.folder_under(a.id)) and not i.hidden and app.sees_media(viewer, i)
       and g.person not in (select person from own)
     group by g.person
  )
  select (app.folder_card(a, viewer) - 'strip') || jsonb_strip_nulls(jsonb_build_object(
    'path', app.folder_path(a.id),
    'description', a.description,
    'inside', app.folder_cards(a.id, viewer),
    'people', (
      select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name, 'tagged', x.rank = 0) order by x.rank, x.at, p.id)
        from (select * from own union all select * from shown) x join public.profiles p on p.id = x.person
       where p.closed_at is null and p.full_name is not null)));
$$;
revoke all on function app.folder_about(public.media_albums, uuid) from public, anon, authenticated;

-- A new folder, or this one changed: its name, its description, its own people. Where it is
-- doesn't change. Errors: 42501 (doesn't edit pictures), P0002 (no such folder or person),
-- 22023 (no name, or too long), 23505 (that name is taken there).
create function public.save_folder(folder uuid, parent uuid, name text, description text, people uuid[])
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  called text := btrim(regexp_replace(coalesce(save_folder.name, ''), '\s+', ' ', 'g'));
  says text := nullif(btrim(coalesce(save_folder.description, '')), '');
  made uuid := save_folder.folder;
begin
  if me is null or not app.holds(me, 'pictures', true, null) then
    raise exception 'Folders need the pictures power' using errcode = '42501';
  end if;
  if length(called) not between 1 and 80 or length(says) > 600 then
    raise exception 'A name of 1 to 80 characters, and 600 for its description' using errcode = '22023';
  end if;
  if (select count(*) from public.profiles p where p.id = any (coalesce(save_folder.people, '{}')) and p.closed_at is null)
     <> (select count(distinct x) from unnest(coalesce(save_folder.people, '{}')) x) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  if made is null then
    if save_folder.parent is not null
       and not exists (select 1 from public.media_albums a where a.id = save_folder.parent and a.kind = 'folder') then
      raise exception 'No such folder' using errcode = 'P0002';
    end if;
    insert into public.media_albums (kind, name, description, parent, created_by)
      values ('folder', called, says, save_folder.parent, me) returning id into made;
  else
    update public.media_albums a set name = called, description = says where a.id = made and a.kind = 'folder';
    if not found then
      raise exception 'No such folder' using errcode = 'P0002';
    end if;
  end if;
  delete from public.media_folder_people t where t.folder = made and t.person <> all (coalesce(save_folder.people, '{}'));
  insert into public.media_folder_people (folder, person, added_by)
    select made, x, me from unnest(coalesce(save_folder.people, '{}')) x
    on conflict do nothing;
  return made;
end;
$$;
comment on function public.save_folder(uuid, uuid, text, text, uuid[]) is 'P5.15: makes a folder, or changes its name, description and people.';
revoke all on function public.save_folder(uuid, uuid, text, text, uuid[]) from public, anon;
grant execute on function public.save_folder(uuid, uuid, text, text, uuid[]) to authenticated;

-- Only an empty one: pictures are deleted as pictures, so their files leave the Drive too.
-- Errors: 42501, P0002, 22023 (something is in it, a hidden picture included).
create function public.delete_folder(folder uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'pictures', true, null) then
    raise exception 'Folders need the pictures power' using errcode = '42501';
  end if;
  if exists (select 1 from public.media_albums a where a.parent = delete_folder.folder)
     or exists (select 1 from public.media_items i where i.album = delete_folder.folder) then
    raise exception 'It is not empty' using errcode = '22023';
  end if;
  delete from public.media_albums a where a.id = delete_folder.folder and a.kind = 'folder';
  if not found then
    raise exception 'No such folder' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.delete_folder(uuid) is 'P5.15: deletes a folder with nothing in it.';
revoke all on function public.delete_folder(uuid) from public, anon;
grant execute on function public.delete_folder(uuid) to authenticated;

-- Media: folders have their own row, not a place among the albums; every folder is named for
-- All's filter. An album that is a folder says what it adds. Upload says where a folder is,
-- and the server gets its way down the Drive. A search for a folder finds what is in the
-- ones under it too.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.media_home()', 'from public.media_albums a) l', 'from public.media_albums a where a.kind <> ''folder'') l'),
    ('public.media_home()', '''albums'', coalesce((',
     '''folders'', (select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(''id'', d.id, ''name'', d.name, ''parent'', d.parent)) order by lower(d.name), d.id), ''[]''::jsonb)
                 from public.media_albums d where d.kind = ''folder''),
    ''albums'', coalesce(('),
    ('public.media_album(uuid)', '''days'', (select jsonb_agg(',
     '''folder'', case when a.kind = ''folder'' and runs then app.folder_about(a, me) end,
    ''days'', (select jsonb_agg('),
    ('public.media_upload_form()', '''name'', p.name, ''day'', p.day,',
     '''name'', p.name, ''day'', p.day, ''path'', case when p.kind = ''folder'' then app.folder_path(p.album) end,'),
    ('public.media_upload(uuid, uuid, uuid)', '''name'', p.name, ''n'', s.n,',
     '''name'', p.name, ''n'', s.n, ''path'', case when p.kind = ''folder'' then app.folder_path(p.album) end,'),
    ('public.media_places()', 'where exists (select 1 from seen where seen.album = a.id)',
     'where exists (select 1 from seen where seen.album in (select app.folder_under(a.id)))'),
    ('public.media_search(jsonb, boolean)', 'when ''album'' then i.album = (t ->> ''id'')::uuid', 'when ''album'' then (t -> ''under'') ? i.album::text'),
    ('public.media_search(jsonb, boolean)', 'return coalesce((',
     'terms := (select jsonb_agg(case when x ->> ''kind'' = ''album''
      then x || jsonb_build_object(''under'', (select jsonb_agg(u) from app.folder_under((x ->> ''id'')::uuid) u)) else x end)
    from jsonb_array_elements(terms) x);
  return coalesce((')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
