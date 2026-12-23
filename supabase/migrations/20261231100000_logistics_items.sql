-- P9.02 the item's page and P9.03 adding and editing one: the fields of its own (R78), its
-- history that is never deleted, writing off with a reason, and removing it from the list.

-- [{ "name": "Datasheet", "value": "ww1.microchip.com/…" }], in the order they show.
alter table public.items add column fields jsonb not null default '[]'
  check (jsonb_typeof(fields) = 'array' and jsonb_array_length(fields) <= 20);
-- Out of the inventory, with its history and its loans; its code is free again.
alter table public.items add column removed_at timestamptz;
drop index public.items_code;
create unique index items_code on public.items (upper(code)) where removed_at is null;

create table public.item_events (
  id uuid primary key default app.uuid_v7(),
  item uuid not null references public.items (id) on delete restrict,
  kind text not null check (kind in ('added', 'counted', 'written_off', 'lent', 'back', 'pardoned')),
  -- How many; for counted, how many there are now.
  n integer not null check (n >= 0),
  -- For counted: how many there were.
  was integer check (was >= 0),
  -- Who borrowed or gave back, as they were called then.
  who text check (btrim(who) <> '' and char_length(who) <= 120),
  -- Why, what for, or the file it came from.
  note text check (btrim(note) <> '' and char_length(note) <= 200),
  by uuid references public.profiles (id) on delete set null,
  at timestamptz not null default now()
);
create index item_events_item on public.item_events (item, at desc);
create index item_events_by on public.item_events (by);
comment on table public.item_events is 'An item''s history (P9.02): added, counted again, written off, lent, given back, pardoned. Never deleted.';
alter table public.item_events enable row level security;
-- No policies: item_history() reads it for the inventory power.
revoke all on public.item_events from anon, authenticated;

-- What is there already was added once.
insert into public.item_events (item, kind, n, by, at)
  select i.id, 'added', i.total, i.created_by, i.created_at from public.items i;

create function app.needs_inventory()
returns uuid
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not coalesce(app.holds(me, 'inventory', true, null), false) then
    raise exception 'The inventory power is needed' using errcode = '42501';
  end if;
  return me;
end;
$$;
comment on function app.needs_inventory() is 'Who asks, when they may change the inventory; else 42501.';
revoke all on function app.needs_inventory() from public, anon, authenticated;

-- SEN-020: the category's letters and the number after its last one; ITM without a category.
create function app.next_item_code(category uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  with p as (select coalesce((select c.code from public.item_categories c where c.id = next_item_code.category), 'ITM') as letters)
  select p.letters || '-' || case when m.n < 1000 then lpad(m.n::text, 3, '0') else m.n::text end
    from p, lateral (
      select 1 + coalesce(max(substring(upper(i.code) from '^[A-Z0-9]+-([0-9]{1,8})$')::int), 0) as n
        from public.items i
       where i.removed_at is null and upper(i.code) like p.letters || '-%') m;
$$;
revoke all on function app.next_item_code(uuid) from public, anon, authenticated;

-- The rows with something to say, cut clean; 22023 when one has a value and no name.
create function app.item_fields(fields jsonb)
returns jsonb
language plpgsql
immutable
set search_path = ''
as $$
begin
  if fields is null then
    return '[]'::jsonb;
  end if;
  if jsonb_typeof(fields) <> 'array' then
    raise exception 'Not a list of fields' using errcode = '22023';
  end if;
  if jsonb_array_length(fields) > 20 or exists (
    select 1 from jsonb_array_elements(fields) f
     where char_length(btrim(coalesce(f ->> 'name', ''))) > 60 or char_length(btrim(coalesce(f ->> 'value', ''))) > 500
        or (btrim(coalesce(f ->> 'name', '')) = '' and btrim(coalesce(f ->> 'value', '')) <> '')) then
    raise exception 'A field needs a name, and at most 500 letters' using errcode = '22023';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('name', btrim(f.x ->> 'name'), 'value', btrim(coalesce(f.x ->> 'value', ''))) order by f.at)
      from jsonb_array_elements(fields) with ordinality f (x, at)
     where btrim(coalesce(f.x ->> 'name', '')) <> ''), '[]'::jsonb);
end;
$$;
revoke all on function app.item_fields(jsonb) from public, anon, authenticated;

-- Adds an item (`item` null) or changes one. `code` null takes the category's next one (new)
-- or leaves it; `total` null leaves how many there are. Answers its id and code, or what
-- stands in the way: { "taken": "name" or "code", "id", "name", "code" }, { "lent": 3 } when
-- fewer than are lent.
-- Errors: 42501, P0002 (the item is gone), 22023, 23503 (the category is gone).
create function public.item_save(item uuid, name text, category uuid, code text, total integer, description text, fields jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  new_name text := btrim(regexp_replace(coalesce(item_save.name, ''), '\s+', ' ', 'g'));
  new_code text := nullif(upper(btrim(coalesce(item_save.code, ''))), '');
  rows jsonb := app.item_fields(item_save.fields);
  old public.items;
  other public.items;
  out_now int;
begin
  if new_name = '' or char_length(new_name) > 120 or char_length(new_code) > 24
    or char_length(item_save.description) > 2000 or item_save.total not between 0 and 1000000 then
    raise exception 'Not an item' using errcode = '22023';
  end if;
  -- One at a time, so two people never get the same next code.
  perform pg_advisory_xact_lock(hashtext('wameedh.items'));
  if item_save.item is not null then
    select * into old from public.items i where i.id = item_save.item and i.removed_at is null for update;
    if not found then
      raise exception 'No such item' using errcode = 'P0002';
    end if;
    new_code := coalesce(new_code, old.code);
  end if;
  -- Changing the letters of its own name, or keeping it, is never in the way.
  select * into other from public.items i
   where i.removed_at is null and i.id is distinct from item_save.item and lower(i.name) = lower(new_name)
     and (old.id is null or lower(old.name) <> lower(new_name)) limit 1;
  if found then
    return jsonb_build_object('taken', 'name', 'id', other.id, 'name', other.name, 'code', other.code);
  end if;
  new_code := coalesce(new_code, app.next_item_code(item_save.category));
  select * into other from public.items i
   where i.removed_at is null and i.id is distinct from item_save.item and upper(i.code) = upper(new_code);
  if found then
    return jsonb_build_object('taken', 'code', 'id', other.id, 'name', other.name, 'code', other.code);
  end if;
  if old.id is null then
    insert into public.items (code, name, category, description, total, fields, created_by)
    values (new_code, new_name, item_save.category, nullif(btrim(item_save.description), ''), coalesce(item_save.total, 0), rows, me)
    returning * into old;
    insert into public.item_events (item, kind, n, by) values (old.id, 'added', old.total, me);
    return jsonb_build_object('id', old.id, 'code', old.code);
  end if;
  select coalesce(sum(li.lent - li.back), 0) into out_now from public.loan_items li where li.item = old.id;
  if item_save.total < out_now then
    return jsonb_build_object('lent', out_now);
  end if;
  update public.items i
     set code = new_code, name = new_name, category = item_save.category,
         description = nullif(btrim(item_save.description), ''), total = coalesce(item_save.total, old.total), fields = rows
   where i.id = old.id;
  if item_save.total <> old.total then
    insert into public.item_events (item, kind, n, was, by) values (old.id, 'counted', item_save.total, old.total, me);
  end if;
  return jsonb_build_object('id', old.id, 'code', new_code);
end;
$$;
comment on function public.item_save(uuid, text, uuid, text, integer, text, jsonb) is 'P9.03: adds or changes an item, or says whose name or code it is.';
revoke all on function public.item_save(uuid, text, uuid, text, integer, text, jsonb) from public, anon;
grant execute on function public.item_save(uuid, text, uuid, text, integer, text, jsonb) to authenticated;

-- R131: the code was known, so the count goes to the item that has it. That one keeps its
-- name; what it had left empty is filled (as R113 does for a file).
-- Errors: 42501, P0002, 22023.
create function public.item_add_to(item uuid, n integer, description text, fields jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  rows jsonb := app.item_fields(item_add_to.fields);
  i public.items;
begin
  if item_add_to.n is null or item_add_to.n not between 0 and 1000000 or char_length(item_add_to.description) > 2000 then
    raise exception 'How many?' using errcode = '22023';
  end if;
  update public.items x
     set total = x.total + item_add_to.n,
         description = coalesce(nullif(btrim(x.description), ''), nullif(btrim(item_add_to.description), '')),
         fields = case when x.fields = '[]'::jsonb then rows else x.fields end
   where x.id = item_add_to.item and x.removed_at is null
  returning * into i;
  if not found then
    raise exception 'No such item' using errcode = 'P0002';
  end if;
  if item_add_to.n > 0 then
    insert into public.item_events (item, kind, n, by) values (i.id, 'added', item_add_to.n, me);
  end if;
  return jsonb_build_object('id', i.id, 'code', i.code);
end;
$$;
comment on function public.item_add_to(uuid, integer, text, jsonb) is 'P9.03 (R131): adds to the item that already has the code.';
revoke all on function public.item_add_to(uuid, integer, text, jsonb) from public, anon;
grant execute on function public.item_add_to(uuid, integer, text, jsonb) to authenticated;

-- Only what is in the cabinet can be written off; what is lent is pardoned (R141).
-- Errors: 42501, P0002, 22023 (no reason, or more than are here).
create function public.item_write_off(item uuid, n integer, reason text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  why text := btrim(coalesce(item_write_off.reason, ''));
  i public.items;
  out_now int;
begin
  if why = '' or char_length(why) > 200 then
    raise exception 'It needs a reason' using errcode = '22023';
  end if;
  select * into i from public.items x where x.id = item_write_off.item and x.removed_at is null for update;
  if not found then
    raise exception 'No such item' using errcode = 'P0002';
  end if;
  select coalesce(sum(li.lent - li.back), 0) into out_now from public.loan_items li where li.item = i.id;
  if item_write_off.n is null or item_write_off.n not between 1 and i.total - out_now then
    raise exception 'Only what is in the cabinet' using errcode = '22023';
  end if;
  update public.items x set total = x.total - item_write_off.n where x.id = i.id;
  insert into public.item_events (item, kind, n, note, by) values (i.id, 'written_off', item_write_off.n, why, me);
end;
$$;
comment on function public.item_write_off(uuid, integer, text) is 'P9.02: takes some out of the stock, with the reason in the history.';
revoke all on function public.item_write_off(uuid, integer, text) from public, anon;
grant execute on function public.item_write_off(uuid, integer, text) to authenticated;

-- Out of the inventory; its history stays. Errors: 42501, P0002, 22023 (some are lent).
create function public.item_remove(item uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.needs_inventory();
  perform 1 from public.items x where x.id = item_remove.item and x.removed_at is null for update;
  if not found then
    raise exception 'No such item' using errcode = 'P0002';
  end if;
  if exists (select 1 from public.loan_items li where li.item = item_remove.item and li.back < li.lent) then
    raise exception 'Some are lent' using errcode = '22023';
  end if;
  update public.items x set removed_at = now() where x.id = item_remove.item;
end;
$$;
comment on function public.item_remove(uuid) is 'P9.03: takes an item with nothing lent out of the inventory.';
revoke all on function public.item_remove(uuid) from public, anon;
grant execute on function public.item_remove(uuid) to authenticated;

-- What happened to an item, the latest first. For the inventory power, view or edit.
-- Errors: 42501.
create function public.item_history(item uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not (coalesce(app.holds(me, 'inventory', false, null), false) or coalesce(app.holds(me, 'inventory', true, null), false)) then
    raise exception 'The inventory power is needed' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'kind', e.kind, 'n', e.n, 'was', e.was, 'who', e.who, 'note', e.note, 'by', p.full_name,
        'on', (e.at at time zone 'Africa/Algiers')::date)) order by e.at desc, e.id desc)
      from public.item_events e
      left join public.profiles p on p.id = e.by
     where e.item = item_history.item), '[]'::jsonb);
end;
$$;
comment on function public.item_history(uuid) is 'P9.02: everything that happened to an item, the latest first.';
revoke all on function public.item_history(uuid) from public, anon;
grant execute on function public.item_history(uuid) to authenticated;

-- The same as before, with each item's own fields, and without the removed ones.
create or replace function public.logistics_inventory()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean := coalesce(app.holds(me, 'inventory', true, null), false);
begin
  if not (edits or coalesce(app.holds(me, 'inventory', false, null), false)) then
    raise exception 'The inventory power is needed' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'edits', edits,
    -- How many loans still have something out.
    'out', (select count(distinct li.loan) from public.loan_items li where li.back < li.lent),
    'categories', coalesce((select jsonb_agg(jsonb_build_object('id', c.id, 'code', c.code, 'name', c.name) order by c.name)
                              from public.item_categories c), '[]'::jsonb),
    'items', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', i.id, 'code', i.code, 'name', i.name, 'category', i.category,
          'description', nullif(btrim(i.description), ''), 'total', i.total,
          'fields', nullif(i.fields, '[]'::jsonb),
          'photo', i.photo, 'photo_name', f.name,
          'lent', coalesce(o.n, 0), 'who', o.who)) order by upper(i.code))
        from public.items i
        left join public.files f on f.id = i.photo
        left join lateral (
          select sum(li.lent - li.back)::int as n,
                 jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                   'loan', l.id, 'name', coalesce(p.full_name, l.name), 'n', li.lent - li.back,
                   'purpose', nullif(btrim(l.purpose), ''),
                   'since', (l.lent_at at time zone 'Africa/Algiers')::date)) order by l.lent_at desc, l.id) as who
            from public.loan_items li
            join public.loans l on l.id = li.loan
            left join public.profiles p on p.id = l.person
           where li.item = i.id and li.back < li.lent) o on true
       where i.removed_at is null), '[]'::jsonb));
end;
$$;

-- A photo is sent before a new item exists, so the server first asks whether this person may
-- (`item` null); a removed item has nothing to change.
create or replace function public.item_photo_place(viewer uuid, item uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select case when item_photo_place.item is null then ''
              else (select i.code from public.items i where i.id = item_photo_place.item and i.removed_at is null) end
   where app.holds(item_photo_place.viewer, 'inventory', true, null);
$$;
comment on function public.item_photo_place(uuid, uuid) is 'P9.01, P9.03: the item''s code for who may change its photo, empty before there is an item; the server asks.';

-- A photo sent and then left (Cancel, or another one picked) goes to the Drive's trash, only when
-- the club holds no file of it: the server looks.
grant select on public.files to service_role;
