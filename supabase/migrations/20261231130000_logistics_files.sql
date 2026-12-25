-- P9.10 Add from a file (R112, R113): a sheet read and checked on the device, added here in
-- one go. It only adds: a known item gets the count and what it had left empty; the file is
-- one line in each item's history, and is taken back whole while what it added is there.

create table public.stock_files (
  id uuid primary key default app.uuid_v7(),
  -- "stock-2026.xlsx".
  name text not null check (btrim(name) <> '' and char_length(name) <= 180),
  -- The rows with a problem, that were left out.
  left_out integer not null default 0 check (left_out >= 0),
  -- The names of the categories it made, as they were then.
  categories jsonb not null default '[]' check (jsonb_typeof(categories) = 'array'),
  added_by uuid references public.profiles (id) on delete set null,
  added_at timestamptz not null default now(),
  undone_by uuid references public.profiles (id) on delete set null,
  undone_at timestamptz
);
create index stock_files_added_by on public.stock_files (added_by);
create index stock_files_undone_by on public.stock_files (undone_by);
comment on table public.stock_files is 'The sheets added to the inventory (P9.10).';
alter table public.stock_files enable row level security;
-- No policies: stock_file() reads it for the inventory power.
revoke all on public.stock_files from anon, authenticated, service_role;

create table public.stock_file_items (
  file uuid not null references public.stock_files (id) on delete restrict,
  item uuid not null references public.items (id) on delete restrict,
  n integer not null check (n >= 0),
  -- It wasn't in the inventory before.
  made boolean not null,
  -- Its place in the sheet.
  pos integer not null,
  primary key (file, item)
);
create index stock_file_items_item on public.stock_file_items (item);
comment on table public.stock_file_items is 'What a sheet added to each item, to take it back (P9.10).';
alter table public.stock_file_items enable row level security;
revoke all on public.stock_file_items from anon, authenticated, service_role;

alter table public.item_events add column file uuid references public.stock_files (id) on delete restrict;
create index item_events_file on public.item_events (file);
-- Undone: what a file added was taken back.
alter table public.item_events drop constraint item_events_kind_check;
alter table public.item_events add constraint item_events_kind_check
  check (kind in ('added', 'counted', 'written_off', 'lent', 'back', 'pardoned', 'undone'));

-- Adds what the check showed. `rows`, each item once:
--   { "item": "…", "n": 10, "description": "…" }                     to one that is there
--   { "code": "SEN-005", "name": "…", "category": "SEN", "n": 6, "description": "…" }  a new one
-- `category` is its letters, of one there or in `categories`: [{ "code": "3DP", "name": "3D printing" }].
-- Answers { "file", "items": [ids, in the order of rows] }, or { "changed": true } with
-- nothing added when the inventory isn't what the check saw any more: an item is gone, or
-- someone took a code or a category's name.
-- Errors: 42501, 22023.
create function public.stock_file_add(file uuid, name text, rows jsonb, categories jsonb, left_out integer)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  ids uuid[];
  mine public.stock_files;
begin
  if jsonb_typeof(rows) is distinct from 'array' or jsonb_array_length(rows) not between 1 and 5000
    or jsonb_typeof(categories) is distinct from 'array' or jsonb_array_length(categories) > 200
    or btrim(coalesce(name, '')) = '' or stock_file_add.file is null then
    raise exception 'Not a sheet' using errcode = '22023';
  end if;
  perform pg_advisory_xact_lock(hashtext('wameedh.item_categories'));
  perform pg_advisory_xact_lock(hashtext('wameedh.items'));
  -- The answer was lost on the way and it is asked again: it is added once.
  select * into mine from public.stock_files f where f.id = stock_file_add.file;
  if found then
    if mine.added_by is distinct from me then
      raise exception 'Not a sheet' using errcode = '22023';
    end if;
    return jsonb_build_object('file', mine.id, 'items',
      (select jsonb_agg(s.item order by s.pos) from public.stock_file_items s where s.file = mine.id));
  end if;

  create temp table if not exists sheet (
    at int primary key, item uuid, code text, name text, category text, n int, description text, made boolean
  ) on commit drop;
  truncate pg_temp.sheet;
  insert into pg_temp.sheet
  select r.at, (r.x ->> 'item')::uuid, upper(btrim(r.x ->> 'code')),
         btrim(regexp_replace(coalesce(r.x ->> 'name', ''), '\s+', ' ', 'g')), nullif(upper(btrim(r.x ->> 'category')), ''),
         (r.x ->> 'n')::int, nullif(btrim(r.x ->> 'description'), ''), r.x ->> 'item' is null
    from jsonb_array_elements(rows) with ordinality r (x, at);
  if exists (
    select 1 from pg_temp.sheet s
     where s.n is null or s.n not between 0 and 1000000 or char_length(s.description) > 2000
        or (s.made and (s.name = '' or char_length(s.name) > 120 or coalesce(s.code, '') = '' or char_length(s.code) > 24)))
    or exists (select 1 from pg_temp.sheet s where s.item is not null group by s.item having count(*) > 1)
    or exists (select 1 from pg_temp.sheet s where s.made group by s.code having count(*) > 1)
    or exists (select 1 from jsonb_array_elements(categories) c
                where btrim(coalesce(c ->> 'name', '')) = '' or char_length(btrim(c ->> 'name')) > 60
                   or coalesce(c ->> 'code', '') !~ '^[A-Z0-9]{2,4}$' or c ->> 'code' !~ '[A-Z]')
    or (select count(distinct lower(btrim(c ->> 'name'))) < count(*) or count(distinct c ->> 'code') < count(*)
          from jsonb_array_elements(categories) c) then
    raise exception 'Not a sheet' using errcode = '22023';
  end if;

  perform 1 from public.items i join pg_temp.sheet s on s.item = i.id order by i.id for update of i;
  if exists (select 1 from pg_temp.sheet s where not s.made
               and not exists (select 1 from public.items i where i.id = s.item and i.removed_at is null))
    or exists (select 1 from pg_temp.sheet s join public.items i on upper(i.code) = s.code and i.removed_at is null where s.made)
    or exists (select 1 from jsonb_array_elements(categories) x join public.item_categories c
                 on c.code = x ->> 'code' or lower(btrim(c.name)) = lower(btrim(x ->> 'name')))
    or exists (select 1 from pg_temp.sheet s where s.made and s.category is not null
                 and not exists (select 1 from public.item_categories c where c.code = s.category)
                 and not exists (select 1 from jsonb_array_elements(categories) x where x ->> 'code' = s.category))
    -- More than an item can hold.
    or exists (select 1 from pg_temp.sheet s join public.items i on i.id = s.item where i.total::bigint + s.n > 1000000) then
    return jsonb_build_object('changed', true);
  end if;

  insert into public.stock_files (id, name, left_out, categories, added_by)
  values (stock_file_add.file, left(btrim(stock_file_add.name), 180), greatest(coalesce(stock_file_add.left_out, 0), 0),
          coalesce((select jsonb_agg(btrim(c ->> 'name')) from jsonb_array_elements(stock_file_add.categories) c), '[]'::jsonb), me)
  returning * into mine;
  insert into public.item_categories (name, code)
    select btrim(c ->> 'name'), c ->> 'code' from jsonb_array_elements(categories) c;
  update pg_temp.sheet s set item = app.uuid_v7() where s.made;
  insert into public.items (id, code, name, category, description, total, created_by)
    select s.item, s.code, s.name, (select c.id from public.item_categories c where c.code = s.category), s.description, s.n, me
      from pg_temp.sheet s where s.made order by s.at;
  -- It keeps its own name and description; one it had left empty is filled.
  update public.items i
     set total = i.total + s.n, description = coalesce(nullif(btrim(i.description), ''), s.description)
    from pg_temp.sheet s
   where not s.made and s.item = i.id
     and (s.n > 0 or (coalesce(btrim(i.description), '') = '' and s.description is not null));
  insert into public.stock_file_items (file, item, n, made, pos) select mine.id, s.item, s.n, s.made, s.at from pg_temp.sheet s;
  -- A row with 0 only fills: nothing was added to tell.
  insert into public.item_events (item, kind, n, note, by, move, file)
    select s.item, 'added', s.n, mine.name, me, mine.id, mine.id from pg_temp.sheet s where s.n > 0 or s.made;
  select array_agg(s.item order by s.at) into ids from pg_temp.sheet s;
  return jsonb_build_object('file', mine.id, 'items', to_jsonb(ids));
end;
$$;
comment on function public.stock_file_add(uuid, text, jsonb, jsonb, integer) is 'P9.10: adds a checked sheet, all of it or nothing.';
revoke all on function public.stock_file_add(uuid, text, jsonb, jsonb, integer) from public, anon;
grant execute on function public.stock_file_add(uuid, text, jsonb, jsonb, integer) to authenticated;

-- What a file added, to look at it again. Errors: 42501, P0002.
create function public.stock_file(file uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  f public.stock_files;
begin
  perform app.sees_inventory();
  select * into f from public.stock_files x where x.id = stock_file.file;
  if not found then
    raise exception 'No such file' using errcode = 'P0002';
  end if;
  return jsonb_build_object('id', f.id, 'name', f.name, 'categories', f.categories, 'left_out', f.left_out,
    'undone', f.undone_at is not null,
    'made', (select count(*) from public.stock_file_items s where s.file = f.id and s.made),
    'added_to', (select count(*) from public.stock_file_items s where s.file = f.id and not s.made));
end;
$$;
comment on function public.stock_file(uuid) is 'P9.10: what a sheet added.';
revoke all on function public.stock_file(uuid) from public, anon;
grant execute on function public.stock_file(uuid) to authenticated;

-- Takes a file's counts back, its new items that have nothing else, and its new categories
-- that are empty. Answers {}, or what isn't in the cabinet any more, with nothing taken back:
-- { "missing": [{ "name", "n" }], "lent": true when all of it is only lent }.
-- Errors: 42501, P0002. Undone already is no error.
create function public.stock_file_undo(file uuid)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  f public.stock_files;
  missing jsonb;
  all_lent boolean;
begin
  perform pg_advisory_xact_lock(hashtext('wameedh.item_categories'));
  perform pg_advisory_xact_lock(hashtext('wameedh.items'));
  select * into f from public.stock_files x where x.id = stock_file_undo.file for update;
  if not found then
    raise exception 'No such file' using errcode = 'P0002';
  end if;
  if f.undone_at is not null then
    return '{}'::jsonb;
  end if;
  perform 1 from public.items i join public.stock_file_items s on s.item = i.id where s.file = f.id order by i.id for update of i;
  with short as (
    select i.name, i.code, s.n - (i.total - o.n) as n, o.n as lent
      from public.stock_file_items s
      join public.items i on i.id = s.item and i.removed_at is null
      cross join lateral (select coalesce(sum(li.lent - li.back), 0)::int as n from public.loan_items li where li.item = i.id) o
     where s.file = f.id and i.total - o.n < s.n)
  select jsonb_agg(jsonb_build_object('name', short.name, 'n', short.n) order by upper(short.code)), bool_and(short.n <= short.lent)
    into missing, all_lent from short;
  if missing is not null then
    return jsonb_build_object('missing', missing, 'lent', all_lent);
  end if;
  -- The ones it made go, when nothing was added to them since; what else they have stays.
  update public.items i
     set total = i.total - s.n, removed_at = case when s.made and i.total = s.n then now() end
    from public.stock_file_items s
   where s.file = f.id and s.item = i.id and i.removed_at is null and (s.n > 0 or s.made);
  insert into public.item_events (item, kind, n, note, by, file)
    select s.item, 'undone', s.n, f.name, me, f.id
      from public.stock_file_items s join public.items i on i.id = s.item
     where s.file = f.id and s.n > 0 and i.removed_at is null;
  -- As item_category_remove does: items out of the inventory don't hold a category back.
  update public.items i set category = null
    from public.item_categories c
   where i.category = c.id and i.removed_at is not null and f.categories ? c.name
     and not exists (select 1 from public.items o where o.category = c.id and o.removed_at is null);
  delete from public.item_categories c
   where f.categories ? c.name and c.created_at >= f.added_at
     and not exists (select 1 from public.items o where o.category = c.id);
  update public.stock_files x set undone_at = now(), undone_by = me where x.id = f.id;
  return '{}'::jsonb;
end;
$$;
comment on function public.stock_file_undo(uuid) is 'P9.10: takes back what a sheet added, while it is in the cabinet.';
revoke all on function public.stock_file_undo(uuid) from public, anon;
grant execute on function public.stock_file_undo(uuid) to authenticated;

-- The same as before, with the file a line came from.
create or replace function public.item_history(item uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.sees_inventory();
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'kind', e.kind, 'n', e.n, 'was', e.was, 'who', e.who, 'note', e.note, 'by', p.full_name, 'file', e.file,
        'on', (e.at at time zone 'Africa/Algiers')::date)) order by e.at desc, e.id desc)
      from public.item_events e
      left join public.profiles p on p.id = e.by
     where e.item = item_history.item), '[]'::jsonb);
end;
$$;
