-- P9.01 Inventory (R109, R114, R115): what the club has, in its categories, what is in the
-- cabinet, what is lent and who has it. The app reaches these tables only through functions;
-- the file with the real stock comes later, by hand.

create table public.item_categories (
  id uuid primary key default app.uuid_v7(),
  name text not null check (btrim(name) <> '' and char_length(name) <= 60),
  -- Starts its items' codes (SEN-001); 2 to 4 letters or digits, one letter at least.
  code text not null check (code ~ '^[A-Z0-9]{2,4}$' and code ~ '[A-Z]'),
  created_at timestamptz not null default now()
);
create unique index item_categories_name on public.item_categories (lower(btrim(name)));
create unique index item_categories_code on public.item_categories (code);
comment on table public.item_categories is 'Logistics'' categories (P9.08), each with the letters its items'' codes start with (R114).';

-- Ayoub's ten, his topics, to start with.
insert into public.item_categories (code, name) values
  ('SEN', 'Sensors'), ('PWR', 'Power'), ('OTH', 'Others'), ('MOT', 'Motors'),
  ('MCU', 'Microcontrollers'), ('RC', 'Resistors and capacitors'), ('COM', 'Communication'),
  ('DSP', 'Output and display'), ('INP', 'Input and control'), ('CNV', 'Converters and interfaces');

create table public.items (
  id uuid primary key default app.uuid_v7(),
  -- Unique ignoring capitals; moving the item to another category keeps it (R114).
  code text not null check (code = btrim(code) and code <> '' and char_length(code) <= 24),
  name text not null check (btrim(name) <> '' and char_length(name) <= 120),
  category uuid references public.item_categories (id) on delete restrict,
  description text check (char_length(description) <= 2000),
  -- Everything the club has of it, lent or not.
  total integer not null default 0 check (total >= 0),
  photo uuid references public.files (id) on delete set null,
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create unique index items_code on public.items (upper(code));
create index items_category on public.items (category);
create index items_photo on public.items (photo);
create trigger items_touch before update on public.items
  for each row execute function app.touch_updated_at();
comment on table public.items is 'The inventory (P9.01): one row for each kind of item, with how many the club has in all.';

create table public.loans (
  id uuid primary key default app.uuid_v7(),
  -- An account, or none: a team, someone without an account, an account deleted since.
  person uuid references public.profiles (id) on delete set null,
  -- Who borrowed, as they were called then: the history keeps it.
  name text not null check (btrim(name) <> '' and char_length(name) <= 120),
  phone text check (char_length(phone) <= 40),
  purpose text check (char_length(purpose) <= 200),
  back_by date,
  lent_by uuid references public.profiles (id) on delete set null,
  lent_at timestamptz not null default now()
);
create index loans_person on public.loans (person);
comment on table public.loans is 'One loan to one borrower, of one item or several. Never deleted: it closes when everything is back.';

create table public.loan_items (
  id uuid primary key default app.uuid_v7(),
  loan uuid not null references public.loans (id) on delete cascade,
  item uuid not null references public.items (id) on delete restrict,
  lent integer not null check (lent > 0),
  -- Given back, or pardoned: no longer with the borrower.
  back integer not null default 0 check (back >= 0),
  unique (loan, item),
  check (back <= lent)
);
create index loan_items_out on public.loan_items (item) where back < lent;
comment on table public.loan_items is 'How many of each item a loan took, and how many came back.';

-- Who changed what, in the audit log's table. A loan is its own record of who lent it and
-- when, and holds a phone number, which that log would keep forever.
create trigger item_categories_audit after insert or update or delete on public.item_categories
  for each row execute function app.audit();
create trigger items_audit after insert or update or delete on public.items
  for each row execute function app.audit();
create trigger loan_items_audit after insert or update or delete on public.loan_items
  for each row execute function app.audit();

alter table public.item_categories enable row level security;
alter table public.items enable row level security;
alter table public.loans enable row level security;
alter table public.loan_items enable row level security;
-- No policies: the functions below read them for whoever has the power.
-- The server reads and changes them through functions alone.
revoke all on public.item_categories, public.items, public.loans, public.loan_items from anon, authenticated, service_role;

-- The whole inventory with who has what, in the order of the codes: the panel opens at
-- once, and the copy kept for offline is complete. For the inventory power, view or edit.
-- Errors: 42501.
create function public.logistics_inventory()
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
           where li.item = i.id and li.back < li.lent) o on true), '[]'::jsonb));
end;
$$;
comment on function public.logistics_inventory() is 'P9.01: every item, what is in the cabinet, what is lent and to whom.';
revoke all on function public.logistics_inventory() from public, anon;
grant execute on function public.logistics_inventory() to authenticated;

-- An item's photo is a file on the club Drive (Wameedh app, Logistics). Added to the list of
-- purposes as it stands, whatever other migrations put there.
do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''item_photo''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

-- For the server: the item's code, when this person may change its photo; else null.
create function public.item_photo_place(viewer uuid, item uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select i.code from public.items i
   where i.id = item_photo_place.item and app.holds(item_photo_place.viewer, 'inventory', true, null);
$$;
comment on function public.item_photo_place(uuid, uuid) is 'P9.01: the item''s code for who may change its photo; the server asks.';
revoke all on function public.item_photo_place(uuid, uuid) from public, anon, authenticated;
grant execute on function public.item_photo_place(uuid, uuid) to service_role;

-- For the server: the uploaded file becomes the photo, or null takes it away. Answers the new
-- file's id and the Drive files of the one before, for the trash; null: not allowed.
create function public.item_photo_set(viewer uuid, item uuid, file jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  i public.items;
  prior public.files;
  made uuid;
begin
  if not coalesce(app.holds(viewer, 'inventory', true, null), false) then
    return null;
  end if;
  select * into i from public.items x where x.id = item_photo_set.item for update;
  if not found then
    return null;
  end if;
  select * into prior from public.files f where f.id = i.photo;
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
  update public.items x set photo = made where x.id = i.id;
  if prior.id is not null then
    delete from public.files f where f.id = prior.id;
  end if;
  return jsonb_strip_nulls(jsonb_build_object('photo', made,
    'before', to_jsonb(array_remove(array[prior.drive_id, prior.thumb_drive_id], null))));
end;
$$;
comment on function public.item_photo_set(uuid, uuid, jsonb) is 'P9.01: sets, replaces or takes away an item''s photo; the server asks.';
revoke all on function public.item_photo_set(uuid, uuid, jsonb) from public, anon, authenticated;
grant execute on function public.item_photo_set(uuid, uuid, jsonb) to service_role;

-- For the server: where the photo is on the Drive, for the inventory power.
create function public.item_photo_file(viewer uuid, item uuid)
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
          or app.holds(item_photo_file.viewer, 'inventory', true, null));
$$;
comment on function public.item_photo_file(uuid, uuid) is 'P9.01: the Drive ids of an item''s photo, for the server functions only.';
revoke all on function public.item_photo_file(uuid, uuid) from public, anon, authenticated;
grant execute on function public.item_photo_file(uuid, uuid) to service_role;
