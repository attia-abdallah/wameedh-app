-- P9.08 Categories (R114, R131): add, rename, merge, remove once empty. The letters start the
-- codes of the items added from then on; those there already keep theirs.

-- Adds a category (`category` null) or renames it. Answers its id, or what stands in the way:
-- { "taken": "name" or "code", "id", "name", "code" }.
-- Errors: 42501, P0002, 22023 (no name, or not 2 to 4 letters).
create function public.item_category_save(category uuid, name text, code text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  new_name text := btrim(regexp_replace(coalesce(item_category_save.name, ''), '\s+', ' ', 'g'));
  new_code text := upper(btrim(coalesce(item_category_save.code, '')));
  other public.item_categories;
  made uuid := item_category_save.category;
begin
  perform app.needs_inventory();
  if new_name = '' or char_length(new_name) > 60 or new_code !~ '^[A-Z0-9]{2,4}$' or new_code !~ '[A-Z]' then
    raise exception 'A category has a name and 2 to 4 letters' using errcode = '22023';
  end if;
  perform pg_advisory_xact_lock(hashtext('wameedh.item_categories'));
  select * into other from public.item_categories c
   where c.id is distinct from made and lower(btrim(c.name)) = lower(new_name);
  if found then
    return jsonb_build_object('taken', 'name', 'id', other.id, 'name', other.name, 'code', other.code);
  end if;
  select * into other from public.item_categories c where c.id is distinct from made and c.code = new_code;
  if found then
    return jsonb_build_object('taken', 'code', 'id', other.id, 'name', other.name, 'code', other.code);
  end if;
  if made is null then
    insert into public.item_categories (name, code) values (new_name, new_code) returning id into made;
  else
    update public.item_categories c set name = new_name, code = new_code where c.id = made;
    if not found then
      raise exception 'No such category' using errcode = 'P0002';
    end if;
  end if;
  return jsonb_build_object('id', made);
end;
$$;
comment on function public.item_category_save(uuid, text, text) is 'P9.08: adds or renames a category, or says whose name or letters they are.';
revoke all on function public.item_category_save(uuid, text, text) from public, anon;
grant execute on function public.item_category_save(uuid, text, text) to authenticated;

-- Its items move to another category and keep their codes; it goes away.
-- Errors: 42501, P0002, 22023 (into itself).
create function public.item_category_merge(category uuid, into_category uuid)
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
  update public.items i set category = into_category where i.category = item_category_merge.category;
  delete from public.item_categories c where c.id = item_category_merge.category;
end;
$$;
comment on function public.item_category_merge(uuid, uuid) is 'P9.08: moves a category''s items into another and takes it away.';
revoke all on function public.item_category_merge(uuid, uuid) from public, anon;
grant execute on function public.item_category_merge(uuid, uuid) to authenticated;

-- Only an empty one goes. Errors: 42501, P0002, 23503 (it has items).
create function public.item_category_remove(category uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.needs_inventory();
  if exists (select 1 from public.items i where i.category = item_category_remove.category and i.removed_at is null) then
    raise exception 'It has items' using errcode = '23503';
  end if;
  -- Items removed from the inventory don't hold it back.
  update public.items i set category = null where i.category = item_category_remove.category;
  delete from public.item_categories c where c.id = item_category_remove.category;
  if not found then
    raise exception 'No such category' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.item_category_remove(uuid) is 'P9.08: takes away a category with no items.';
revoke all on function public.item_category_remove(uuid) from public, anon;
grant execute on function public.item_category_remove(uuid) to authenticated;
