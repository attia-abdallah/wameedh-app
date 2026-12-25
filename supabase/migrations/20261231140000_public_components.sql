-- P9.11 Public components (vision 13.3, R120): what the club has for members' projects: photo,
-- name, category. It is read from the inventory as it stands. How many there are is only for
-- who holds the power; logistics can hide an item, give it another name or a note for the
-- public, and show one the club doesn't have. The website's copy and its Sync come with the
-- website.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('components', 71, false, 'operations',
    '{"en": "Public components", "fr": "Composants publics", "ar": "القطع العامة"}',
    '{"en": "See how many of each the club has; edit: choose what the public list shows.", "fr": "Voir combien le club en a de chaque ; modifier : choisir ce que montre la liste publique.", "ar": "رؤية كم يملك النادي من كل قطعة؛ التعديل: اختيار ما تعرضه القائمة العامة."}');
insert into public.title_powers (title, power, can_view, can_edit)
select t.id, 'components', true, d.e
  from (values ('head_of_logistics', true), ('logistics', true), ('head_of_projects', false)) as d (builtin, e)
  join public.titles t on t.builtin = d.builtin
on conflict do nothing;

create table public.components (
  id uuid primary key default app.uuid_v7(),
  -- The item it says something about, or none for one the club doesn't have.
  item uuid unique references public.items (id) on delete cascade,
  -- For an item: its name for the public, when it isn't its own.
  name text check (btrim(name) <> '' and char_length(name) <= 120),
  note text check (btrim(note) <> '' and char_length(note) <= 300),
  hidden boolean not null default false,
  -- Only of one the club doesn't have; an item has its own.
  category uuid references public.item_categories (id) on delete set null,
  photo uuid references public.files (id) on delete set null,
  removed_at timestamptz,
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  check (item is not null or name is not null),
  check (item is null or (category is null and photo is null and removed_at is null))
);
create index components_category on public.components (category);
create index components_photo on public.components (photo);
create index components_created_by on public.components (created_by);
comment on table public.components is 'P9.11: what the public list says otherwise than the inventory, and the components the club doesn''t have.';
alter table public.components enable row level security;
revoke all on public.components from anon, authenticated, service_role;
create trigger components_audit after insert or update or delete on public.components
  for each row execute function app.audit();

create function app.needs_components()
returns uuid
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not coalesce(app.holds(me, 'components', true, null), false) then
    raise exception 'The public components power is needed' using errcode = '42501';
  end if;
  return me;
end;
$$;
comment on function app.needs_components() is 'Who asks, when they may change the public list; else 42501.';
revoke all on function app.needs_components() from public, anon, authenticated;

-- Every component there could be. `n` is null for one the club doesn't have.
create function app.all_components()
returns table (id uuid, own_name text, name text, category uuid, note text, photo uuid, hidden boolean, n integer)
language sql
stable
security definer
set search_path = ''
as $$
  select i.id, i.name, coalesce(c.name, i.name), i.category, c.note, i.photo, coalesce(c.hidden, false), i.total
    from public.items i left join public.components c on c.item = i.id
   where i.removed_at is null and i.total > 0
  union all
  select c.id, null, c.name, c.category, c.note, c.photo, c.hidden, null
    from public.components c
   where c.item is null and c.removed_at is null;
$$;
comment on function app.all_components() is 'P9.11: the inventory as the public list says it, and the components the club doesn''t have.';
revoke all on function app.all_components() from public, anon, authenticated;

-- `managing`: with the hidden ones, and each item's own name.
create function public.public_components(managing boolean default false)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  counts boolean;
begin
  if me is null then
    raise exception 'Sign in first' using errcode = '42501';
  end if;
  if managing then
    perform app.needs_components();
  end if;
  counts := coalesce(app.holds(me, 'components', false, null), false);
  return jsonb_build_object(
    'edits', coalesce(app.holds(me, 'components', true, null), false),
    'categories', coalesce((select jsonb_agg(jsonb_build_object('id', c.id, 'name', c.name) order by lower(c.name))
                              from public.item_categories c), '[]'::jsonb),
    'components', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', a.id, 'name', a.name, 'category', a.category, 'note', a.note, 'photo', a.photo,
          'n', case when counts then a.n end,
          'own_name', case when managing then a.own_name end,
          'hidden', case when a.hidden then true end)) order by lower(a.name), a.id)
        from app.all_components() a
       where managing or not a.hidden), '[]'::jsonb));
end;
$$;
comment on function public.public_components(boolean) is 'P9.11: the public list for whoever is signed in; how many of each only with the power.';
revoke all on function public.public_components(boolean) from public, anon;
grant execute on function public.public_components(boolean) to authenticated;

-- `component` is an item, or one the club doesn't have. An empty name is the item's own again.
create function public.component_save(component uuid, shown boolean, name text, note text, category uuid default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_components();
  called text := nullif(regexp_replace(btrim(coalesce(component_save.name, '')), '\s+', ' ', 'g'), '');
  says text := nullif(btrim(coalesce(component_save.note, '')), '');
  own text;
begin
  if char_length(called) > 120 or char_length(says) > 300 then
    raise exception 'Too long' using errcode = '22023';
  end if;
  select i.name into own from public.items i where i.id = component and i.removed_at is null for share;
  if found then
    insert into public.components as c (item, name, note, hidden, created_by)
    values (component, nullif(called, own), says, not shown, me)
    on conflict (item) do update set name = excluded.name, note = excluded.note, hidden = excluded.hidden;
    return;
  end if;
  if called is null then
    raise exception 'A name is needed' using errcode = '22023';
  end if;
  update public.components c
     set name = called, note = says, hidden = not shown, category = component_save.category
   where c.id = component and c.item is null and c.removed_at is null;
  if not found then
    raise exception 'No such component' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.component_save(uuid, boolean, text, text, uuid) is 'P9.11: shows or hides a component, and what the public list calls it.';
revoke all on function public.component_save(uuid, boolean, text, text, uuid) from public, anon;
grant execute on function public.component_save(uuid, boolean, text, text, uuid) to authenticated;

-- One the club doesn't have. Its id is made on the device: asked twice, it is added once.
create function public.component_add(component uuid, shown boolean, name text, note text, category uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_components();
  called text := nullif(regexp_replace(btrim(coalesce(component_add.name, '')), '\s+', ' ', 'g'), '');
  says text := nullif(btrim(coalesce(component_add.note, '')), '');
begin
  if component is null or called is null or char_length(called) > 120 or char_length(says) > 300 then
    raise exception 'A name is needed' using errcode = '22023';
  end if;
  if exists (select 1 from public.items i where i.id = component) then
    raise exception 'It is an item' using errcode = '22023';
  end if;
  insert into public.components (id, name, note, category, hidden, created_by)
  values (component, called, says, component_add.category, not coalesce(shown, true), me)
  on conflict (id) do nothing;
end;
$$;
comment on function public.component_add(uuid, boolean, text, text, uuid) is 'P9.11: shows a component the club doesn''t have.';
revoke all on function public.component_add(uuid, boolean, text, text, uuid) from public, anon;
grant execute on function public.component_add(uuid, boolean, text, text, uuid) to authenticated;

create function public.component_remove(component uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.needs_components();
  -- Taken away already is taken away.
  update public.components c set removed_at = coalesce(c.removed_at, now()) where c.id = component and c.item is null;
  if not found then
    raise exception 'Only one the club doesn''t have' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.component_remove(uuid) is 'P9.11: takes away a component the club doesn''t have; an item is hidden instead.';
revoke all on function public.component_remove(uuid) from public, anon;
grant execute on function public.component_remove(uuid) to authenticated;

-- The three functions the server asks about an item's photo know these components too, so
-- their photos go the same way, with no new server code.
create or replace function public.item_photo_place(viewer uuid, item uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select case when item_photo_place.item is null then ''
              else (select i.code from public.items i where i.id = item_photo_place.item and i.removed_at is null) end
   where app.holds(item_photo_place.viewer, 'inventory', true, null)
     and not exists (select 1 from public.components c where c.id = item_photo_place.item)
  union all
  select 'Component ' || c.name from public.components c
   where c.id = item_photo_place.item and c.item is null and c.removed_at is null
     and app.holds(item_photo_place.viewer, 'components', true, null);
$$;

create or replace function public.item_photo_set(viewer uuid, item uuid, file jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  held uuid;
  prior public.files;
  made uuid;
  added boolean := exists (select 1 from public.components c where c.id = item_photo_set.item and c.item is null);
begin
  if not coalesce(app.holds(viewer, case when added then 'components' else 'inventory' end, true, null), false) then
    return null;
  end if;
  if added then
    select x.photo into held from public.components x where x.id = item_photo_set.item for update;
  else
    select x.photo into held from public.items x where x.id = item_photo_set.item for update;
  end if;
  if not found then
    return null;
  end if;
  select * into prior from public.files f where f.id = held;
  -- An answer lost on the way is asked for again: the same file is not added twice, and the
  -- small copy made again isn't needed.
  if file is not null and prior.drive_id = file ->> 'drive_id' then
    return jsonb_build_object('photo', prior.id, 'before',
      case when file ->> 'thumb' <> prior.thumb_drive_id then jsonb_build_array(file ->> 'thumb') else '[]'::jsonb end);
  end if;
  if file is not null then
    insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
    values (file ->> 'drive_id', file ->> 'thumb', file ->> 'name', file ->> 'mime', (file ->> 'size')::bigint,
            'item_photo', viewer)
    returning id into made;
  end if;
  if added then
    update public.components x set photo = made where x.id = item_photo_set.item;
  else
    update public.items x set photo = made where x.id = item_photo_set.item;
  end if;
  if prior.id is not null then
    delete from public.files f where f.id = prior.id;
  end if;
  return jsonb_strip_nulls(jsonb_build_object('photo', made,
    'before', to_jsonb(array_remove(array[prior.drive_id, prior.thumb_drive_id], null))));
end;
$$;

-- Whoever is signed in sees the photo of what the public list shows.
create or replace function public.item_photo_file(viewer uuid, item uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'name', f.name))
    from public.items i join public.files f on f.id = i.photo
   where i.id = item_photo_file.item
     and (app.holds(item_photo_file.viewer, 'inventory', false, null)
          or app.holds(item_photo_file.viewer, 'inventory', true, null)
          or exists (select 1 from public.loan_items li join public.loans l on l.id = li.loan
                       join public.borrowers b on b.id = l.borrower
                      where li.item = i.id and li.back < li.lent
                        and (b.person = item_photo_file.viewer
                             or b.id in (select g.id from app.groups_of(item_photo_file.viewer) g)))
          or (i.removed_at is null and i.total > 0
              and exists (select 1 from public.profiles p where p.id = item_photo_file.viewer)
              and (app.holds(item_photo_file.viewer, 'components', true, null)
                   or not exists (select 1 from public.components c where c.item = i.id and c.hidden))))
  union all
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'name', f.name))
    from public.components c join public.files f on f.id = c.photo
   where c.id = item_photo_file.item and c.item is null and c.removed_at is null
     and exists (select 1 from public.profiles p where p.id = item_photo_file.viewer)
     and (not c.hidden or app.holds(item_photo_file.viewer, 'components', true, null));
$$;

-- A merged category takes these components along.
create or replace function public.item_category_merge(category uuid, into_category uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.needs_inventory();
  if category = into_category then
    raise exception 'Into another one' using errcode = '22023';
  end if;
  perform 1 from public.item_categories c where c.id in (category, into_category) order by c.id for update;
  if (select count(*) from public.item_categories c where c.id in (category, into_category)) <> 2 then
    raise exception 'No such category' using errcode = 'P0002';
  end if;
  perform 1 from public.items i where i.category = item_category_merge.category order by i.id for update;
  update public.items i set category = into_category where i.category = item_category_merge.category;
  update public.components c set category = into_category where c.category = item_category_merge.category;
  delete from public.item_categories c where c.id = item_category_merge.category;
end;
$$;
