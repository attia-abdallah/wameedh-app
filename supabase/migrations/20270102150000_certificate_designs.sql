-- P4.01 Certificate design, P4.10 Designs (R44, R45, R47, R52): a design is made in other
-- software and uploaded (PDF, PNG, JPG, SVG, A4 landscape); the app only places zones on it:
-- the name, texts, the QR, its code, images. Every design can be used by any workshop, event
-- or certificate. A workshop that chose none has the standard one, which the app draws.
--
-- The "certificate_designs" power: view opens the designs, edit uploads, places and chooses.
do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text',
    '''profile_photo''::text, ''certificate_design''::text, ''certificate_font''::text, ''certificate_image''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

-- The zones of a design: where each is (points from the left and the top of the A4 page,
-- which is 842 by 595),
-- and what the editor lets one change. Anything else is refused, so what the server draws and
-- what the app shows read the same thing.
create function app.is_certificate_layout(layout jsonb)
returns boolean
language plpgsql
immutable
set search_path = ''
as $$
declare
  z jsonb;
  r jsonb;
  k text;
  number_of record;
  colour constant text := '^#[0-9A-Fa-f]{6}$';
  -- A bundled font, or an uploaded one's id.
  font constant text := '^(plex_sans|plex_sans_arabic|plex_mono|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$';
begin
  if jsonb_typeof(layout) is distinct from 'object' or jsonb_typeof(layout -> 'zones') is distinct from 'array'
     or jsonb_array_length(layout -> 'zones') > 40 or pg_column_size(layout) > 65536 then
    return false;
  end if;
  -- One name, one QR and one code at most, and every zone its own id.
  if exists (select 1 from jsonb_array_elements(layout -> 'zones') e
              where e ->> 'kind' in ('name', 'qr', 'code') group by e ->> 'kind' having count(*) > 1)
     or exists (select 1 from jsonb_array_elements(layout -> 'zones') e
                 group by e ->> 'id' having count(*) > 1) then
    return false;
  end if;
  for z in select value from jsonb_array_elements(layout -> 'zones') loop
    k := z ->> 'kind';
    if jsonb_typeof(z) <> 'object' or coalesce(length(z ->> 'id'), 0) not between 1 and 40
       or k is null or k not in ('name', 'text', 'qr', 'code', 'image') then
      return false;
    end if;
    for number_of in
      select * from (values ('x', -200, 842, true), ('y', -200, 595, true), ('w', 8, 1200, true), ('h', 8, 900, true),
                            ('size', 4, 200, false), ('smallest', 4, 200, false), ('leading', 50, 300, false),
                            ('weight', 100, 900, false), ('spacing', -10, 50, false)) v (key, low, high, needed)
    loop
      if not (z ? number_of.key) then
        if number_of.needed then return false; end if;
      elsif jsonb_typeof(z -> number_of.key) <> 'number'
            or (z ->> number_of.key)::numeric not between number_of.low and number_of.high then
        return false;
      end if;
    end loop;
    if (z ? 'colour' and coalesce(z ->> 'colour', '') !~ colour)
       or (z ? 'font' and coalesce(z ->> 'font', '') !~ font)
       or (z ? 'align' and coalesce(z ->> 'align', '') not in ('start', 'centre', 'end'))
       or (z ? 'long' and coalesce(z ->> 'long', '') not in ('two', 'shrink', 'both'))
       or (z ? 'italic' and jsonb_typeof(z -> 'italic') <> 'boolean')
       or (k = 'image' and coalesce(z ->> 'file', '') !~ '^[0-9a-f-]{36}$') then
      return false;
    end if;
    if k = 'text' then
      -- Its words, in runs of one look.
      if jsonb_typeof(z -> 'runs') is distinct from 'array' or jsonb_array_length(z -> 'runs') > 100 then
        return false;
      end if;
      for r in select value from jsonb_array_elements(z -> 'runs') loop
        if jsonb_typeof(r) <> 'object' or jsonb_typeof(r -> 'text') is distinct from 'string'
           or length(r ->> 'text') > 2000
           or (r ? 'colour' and coalesce(r ->> 'colour', '') !~ colour)
           or (r ? 'font' and coalesce(r ->> 'font', '') !~ font)
           or (r ? 'bold' and jsonb_typeof(r -> 'bold') <> 'boolean')
           or (r ? 'italic' and jsonb_typeof(r -> 'italic') <> 'boolean')
           or (r ? 'underline' and jsonb_typeof(r -> 'underline') <> 'boolean') then
          return false;
        end if;
        if r ? 'size' then
          if jsonb_typeof(r -> 'size') <> 'number' or (r ->> 'size')::numeric not between 4 and 200 then return false; end if;
        end if;
        if r ? 'spacing' then
          if jsonb_typeof(r -> 'spacing') <> 'number' or (r ->> 'spacing')::numeric not between -10 and 50 then return false; end if;
        end if;
      end loop;
    end if;
  end loop;
  return true;
end;
$$;
revoke all on function app.is_certificate_layout(jsonb) from public, anon, authenticated;

create table public.certificate_designs (
  id uuid primary key default app.uuid_v7(),
  name text not null check (length(btrim(name)) between 1 and 120),
  -- The uploaded page; its thumb is the picture the app shows.
  file uuid not null unique references public.files (id) on delete restrict,
  -- As it was made, in pixels (a PDF's or SVG's at 300 to the inch).
  width int not null check (width > 0),
  height int not null check (height > 0),
  -- Not A4, and placed whole inside it instead of stretched.
  fitted boolean not null default false,
  -- What is around a fitted one: the colour of its own edge.
  paper text check (paper ~ '^#[0-9a-f]{6}$'),
  -- Empty until the zones are placed and saved.
  layout jsonb not null default '{"zones": []}' check (app.is_certificate_layout(layout)),
  added_by uuid references public.profiles (id) on delete set null,
  added_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index certificate_designs_added_by on public.certificate_designs (added_by);
comment on table public.certificate_designs is 'P4.01: the uploaded certificate designs and the zones placed on them.';
create trigger certificate_designs_touch before update on public.certificate_designs
  for each row execute function app.touch_updated_at();

-- The design a workshop's certificates have. No row: the standard one.
create table public.workshop_certificate_designs (
  workshop uuid primary key references public.workshops (id) on delete cascade,
  design uuid not null references public.certificate_designs (id) on delete cascade
);
create index workshop_certificate_designs_design on public.workshop_certificate_designs (design);
comment on table public.workshop_certificate_designs is 'P4.01: the design a workshop''s certificates have; no row is the standard one.';

-- The fonts for certificates, one row a style; not the app's own fonts (P0.44).
create table public.certificate_fonts (
  id uuid primary key default app.uuid_v7(),
  file uuid not null unique references public.files (id) on delete cascade,
  family text not null check (length(btrim(family)) between 1 and 120),
  weight int not null check (weight between 1 and 1000),
  italic boolean not null default false,
  added_by uuid references public.profiles (id) on delete set null,
  added_at timestamptz not null default now(),
  unique (family, weight, italic)
);
create index certificate_fonts_added_by on public.certificate_fonts (added_by);
comment on table public.certificate_fonts is 'P4.01: the fonts uploaded for certificates, saved for every one.';

alter table public.certificate_designs enable row level security;
alter table public.workshop_certificate_designs enable row level security;
alter table public.certificate_fonts enable row level security;
revoke all on public.certificate_designs, public.workshop_certificate_designs, public.certificate_fonts
  from public, anon, authenticated, service_role;
create trigger certificate_designs_audit after insert or update or delete on public.certificate_designs
  for each row execute function app.audit();
create trigger workshop_certificate_designs_audit after insert or update or delete on public.workshop_certificate_designs
  for each row execute function app.audit();
create trigger certificate_fonts_audit after insert or delete on public.certificate_fonts
  for each row execute function app.audit();

-- What the pages are told of a design.
create function app.certificate_design_json(d public.certificate_designs)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', d.id, 'name', d.name, 'width', d.width, 'height', d.height, 'fitted', d.fitted, 'layout', d.layout,
    'file', f.name, 'size', f.size, 'mime', f.mime,
    'by', (select p.full_name from public.profiles p where p.id = d.added_by),
    'on', to_char(d.added_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'used_by', (select jsonb_agg(w.name order by w.name)
                  from public.workshop_certificate_designs u join public.workshops w on w.id = u.workshop
                 where u.design = d.id)))
    from public.files f where f.id = d.file;
$$;
revoke all on function app.certificate_design_json(public.certificate_designs) from public, anon, authenticated;

create function app.certificate_fonts_json()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', t.id, 'family', t.family, 'weight', t.weight, 'italic', t.italic,
           'by', (select p.full_name from public.profiles p where p.id = t.added_by)))
           order by lower(t.family), t.italic, t.weight), '[]'::jsonb)
    from public.certificate_fonts t;
$$;
revoke all on function app.certificate_fonts_json() from public, anon, authenticated;

-- Every design, the latest first (P4.10 Designs).
create function public.certificate_designs()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean := me is not null and coalesce(app.holds(me, 'certificate_designs', true, null), false);
begin
  if not (edits or (me is not null and coalesce(app.holds(me, 'certificate_designs', false, null), false))) then
    raise exception 'Designs need the certificate designs power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'may_edit', edits,
    -- The workshops with the standard one: those posted that chose no other.
    'standard_uses', (select count(*) from public.workshops w
                       where w.published_at is not null
                         and not exists (select 1 from public.workshop_certificate_designs u where u.workshop = w.id)),
    'designs', coalesce((select jsonb_agg(app.certificate_design_json(d) order by d.added_at desc, d.id desc)
                           from public.certificate_designs d), '[]'::jsonb),
    'fonts', app.certificate_fonts_json());
end;
$$;
comment on function public.certificate_designs() is 'P4.10: every uploaded certificate design and who uses it.';

-- What the editor opens: a workshop's design (null: the standard one), or one by itself.
-- Errors: 42501 (without the power), P0002 (no such workshop or design).
create function public.certificate_editor(workshop uuid default null, design uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean := me is not null and coalesce(app.holds(me, 'certificate_designs', true, null), false);
  place public.workshops;
  shown public.certificate_designs;
begin
  if not (edits or (me is not null and coalesce(app.holds(me, 'certificate_designs', false, null), false))) then
    raise exception 'Designs need the certificate designs power' using errcode = '42501';
  end if;
  if certificate_editor.workshop is not null then
    select * into place from public.workshops w where w.id = certificate_editor.workshop;
    if not found then raise exception 'No such workshop' using errcode = 'P0002'; end if;
    select d.* into shown from public.workshop_certificate_designs u
      join public.certificate_designs d on d.id = u.design where u.workshop = place.id;
  elsif certificate_editor.design is not null then
    select * into shown from public.certificate_designs d where d.id = certificate_editor.design;
    if not found then raise exception 'No such design' using errcode = 'P0002'; end if;
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'may_edit', edits,
    'workshop', case when place.id is not null then jsonb_build_object('id', place.id, 'name', place.name,
      -- The month its certificates say: the last session's.
      'month', (select to_char(max(s.day), 'YYYY-MM')
                  from public.workshop_sessions s where s.workshop = place.id)) end,
    'design', case when shown.id is not null then app.certificate_design_json(shown) end,
    -- The longest name of an account: what a design has to have room for.
    'longest', (select p.full_name from public.profiles p order by length(p.full_name) desc, p.id limit 1),
    -- Who signs the standard one.
    'president', (select p.full_name from public.title_holders h
                    join public.titles t on t.id = h.title and t.builtin = 'president'
                    join public.profiles p on p.id = h.person
                   where h.event is null order by h.since desc, p.id limit 1),
    'fonts', app.certificate_fonts_json()));
end;
$$;
comment on function public.certificate_editor(uuid, uuid) is 'P4.01: the certificate design a workshop has, or one design, with the fonts.';

-- The name and the zones of a design.
-- Errors: 42501, P0002, 22023 (zones the app can't draw, or a font or picture that isn't there).
create function public.save_certificate_design(design uuid, name text, layout jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not coalesce(app.holds(me, 'certificate_designs', true, null), false) then
    raise exception 'Designs need the certificate designs power' using errcode = '42501';
  end if;
  if not app.is_certificate_layout(save_certificate_design.layout)
     or coalesce(length(btrim(save_certificate_design.name)), 0) not between 1 and 120 then
    raise exception 'Not a certificate design' using errcode = '22023';
  end if;
  if exists (select 1 from jsonb_path_query(save_certificate_design.layout, '$.zones[*].**.font') f
              where f #>> '{}' !~ '^plex' and not exists (select 1 from public.certificate_fonts t where t.id::text = f #>> '{}'))
     or exists (select 1 from jsonb_path_query(save_certificate_design.layout, '$.zones[*].file') i
                 where not exists (select 1 from public.files t where t.id::text = i #>> '{}' and t.purpose = 'certificate_image')) then
    raise exception 'A font or a picture is gone' using errcode = '22023';
  end if;
  update public.certificate_designs d
     set name = btrim(save_certificate_design.name), layout = save_certificate_design.layout
   where d.id = save_certificate_design.design;
  if not found then raise exception 'No such design' using errcode = 'P0002'; end if;
end;
$$;
comment on function public.save_certificate_design(uuid, text, jsonb) is 'P4.01: the zones placed on a design, and its name.';

-- The design a workshop's certificates have; null is the standard one.
create function public.choose_certificate_design(workshop uuid, design uuid default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not coalesce(app.holds(me, 'certificate_designs', true, null), false) then
    raise exception 'Designs need the certificate designs power' using errcode = '42501';
  end if;
  if not exists (select 1 from public.workshops w where w.id = choose_certificate_design.workshop)
     or (choose_certificate_design.design is not null
         and not exists (select 1 from public.certificate_designs d where d.id = choose_certificate_design.design)) then
    raise exception 'No such workshop or design' using errcode = 'P0002';
  end if;
  if choose_certificate_design.design is null then
    delete from public.workshop_certificate_designs u where u.workshop = choose_certificate_design.workshop;
  else
    insert into public.workshop_certificate_designs as u (workshop, design)
    values (choose_certificate_design.workshop, choose_certificate_design.design)
    on conflict on constraint workshop_certificate_designs_pkey do update set design = excluded.design
      where u.design is distinct from excluded.design;
  end if;
end;
$$;
comment on function public.choose_certificate_design(uuid, uuid) is 'P4.01: which design a workshop''s certificates have.';

revoke all on function public.certificate_designs(), public.certificate_editor(uuid, uuid),
  public.save_certificate_design(uuid, text, jsonb), public.choose_certificate_design(uuid, uuid)
  from public, anon, service_role;
grant execute on function public.certificate_designs(), public.certificate_editor(uuid, uuid),
  public.save_certificate_design(uuid, text, jsonb), public.choose_certificate_design(uuid, uuid) to authenticated;

-- The functions below are the server's: it says who is asking.

create function public.edits_certificate_designs(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select viewer is not null and coalesce(app.holds(viewer, 'certificate_designs', true, null), false);
$$;

-- A page the Drive has. With `design`, it takes that one's place under the same zones (P4.01
-- Replace) and `old` answers the files that go to the trash; else a new design, which the
-- workshop, when there is one, takes at once. Null: not theirs to add.
create function public.certificate_design_add(viewer uuid, name text, file jsonb, workshop uuid default null, design uuid default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
  f jsonb := certificate_design_add.file;
  sent uuid;
  before public.files;
begin
  if not public.edits_certificate_designs(certificate_design_add.viewer) then return null; end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
  values (f ->> 'drive_id', f ->> 'thumb', f ->> 'name', f ->> 'mime', (f ->> 'size')::bigint, 'certificate_design', viewer)
  returning id into sent;
  if certificate_design_add.design is not null then
    select x.* into before from public.certificate_designs d join public.files x on x.id = d.file
     where d.id = certificate_design_add.design for update of d;
    if not found then raise exception 'No such design' using errcode = 'P0002'; end if;
    update public.certificate_designs d
       set file = sent, width = (f ->> 'width')::int, height = (f ->> 'height')::int,
           fitted = coalesce((f ->> 'fitted')::boolean, false), paper = f ->> 'paper', added_by = viewer, added_at = now()
     where d.id = certificate_design_add.design returning d.id into made;
    delete from public.files x where x.id = before.id;
  else
    insert into public.certificate_designs (name, file, width, height, fitted, paper, added_by)
    values (btrim(certificate_design_add.name), sent, (f ->> 'width')::int, (f ->> 'height')::int,
            coalesce((f ->> 'fitted')::boolean, false), f ->> 'paper', viewer)
    returning id into made;
    if certificate_design_add.workshop is not null then
      insert into public.workshop_certificate_designs (workshop, design) values (certificate_design_add.workshop, made)
      on conflict on constraint workshop_certificate_designs_pkey do update set design = excluded.design;
    end if;
  end if;
  return jsonb_build_object('design', made,
    'old', to_jsonb(array_remove(array[before.drive_id, before.thumb_drive_id], null)));
end;
$$;

-- A font's style the Drive has. The same style sent again replaces the one before.
create function public.certificate_font_add(viewer uuid, family text, weight int, italic boolean, file jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  f jsonb := certificate_font_add.file;
  sent uuid;
  made uuid;
  before public.files;
begin
  if not public.edits_certificate_designs(certificate_font_add.viewer) then return null; end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (f ->> 'drive_id', f ->> 'name', f ->> 'mime', (f ->> 'size')::bigint, 'certificate_font', viewer)
  returning id into sent;
  select x.* into before from public.certificate_fonts t join public.files x on x.id = t.file
   where t.family = btrim(certificate_font_add.family) and t.weight = certificate_font_add.weight
     and t.italic = certificate_font_add.italic for update of t;
  insert into public.certificate_fonts as t (file, family, weight, italic, added_by)
  values (sent, btrim(certificate_font_add.family), certificate_font_add.weight, certificate_font_add.italic, viewer)
  on conflict on constraint certificate_fonts_family_weight_italic_key
    do update set file = excluded.file, added_by = excluded.added_by, added_at = now()
  returning t.id into made;
  delete from public.files x where x.id = before.id;
  return jsonb_build_object('font', made, 'old', to_jsonb(array_remove(array[before.drive_id], null)));
end;
$$;

-- A picture for an image zone.
create function public.certificate_image_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  f jsonb := certificate_image_add.file;
  made uuid;
begin
  if not public.edits_certificate_designs(certificate_image_add.viewer) then return null; end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
  values (f ->> 'drive_id', f ->> 'thumb', f ->> 'name', f ->> 'mime', (f ->> 'size')::bigint, 'certificate_image', viewer)
  returning id into made;
  return made;
end;
$$;

-- Where a design's page, a font or a zone's picture is on the Drive, for who sees designs.
create function public.certificate_part(viewer uuid, part text, id uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'mime', f.mime, 'name', f.name)
    from public.files f
   where certificate_part.viewer is not null
     and (coalesce(app.holds(certificate_part.viewer, 'certificate_designs', false, null), false)
          or coalesce(app.holds(certificate_part.viewer, 'certificate_designs', true, null), false))
     and f.id = case certificate_part.part
       when 'design' then (select d.file from public.certificate_designs d where d.id = certificate_part.id)
       when 'font' then (select t.file from public.certificate_fonts t where t.id = certificate_part.id)
       when 'image' then (select x.id from public.files x where x.id = certificate_part.id and x.purpose = 'certificate_image') end;
$$;

comment on function public.edits_certificate_designs(uuid) is 'P4.01: whether someone may upload designs; the server asks.';
comment on function public.certificate_design_add(uuid, text, jsonb, uuid, uuid) is 'P4.01: records an uploaded design, or a new page under the same zones; the server asks.';
comment on function public.certificate_font_add(uuid, text, int, boolean, jsonb) is 'P4.01: records an uploaded certificate font; the server asks.';
comment on function public.certificate_image_add(uuid, jsonb) is 'P4.01: records an image zone''s picture; the server asks.';
comment on function public.certificate_part(uuid, text, uuid) is 'P4.01: where a design''s page, font or picture is; the server asks.';
revoke all on function public.edits_certificate_designs(uuid), public.certificate_design_add(uuid, text, jsonb, uuid, uuid),
  public.certificate_font_add(uuid, text, int, boolean, jsonb), public.certificate_image_add(uuid, jsonb),
  public.certificate_part(uuid, text, uuid) from public, anon, authenticated;
grant execute on function public.edits_certificate_designs(uuid), public.certificate_design_add(uuid, text, jsonb, uuid, uuid),
  public.certificate_font_add(uuid, text, int, boolean, jsonb), public.certificate_image_add(uuid, jsonb),
  public.certificate_part(uuid, text, uuid) to service_role;
