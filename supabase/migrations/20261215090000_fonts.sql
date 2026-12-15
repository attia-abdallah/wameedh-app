-- P0.44 Fonts (PC 73:14296, phone 457:12431; R18, R139; vision 2 "Fonts"): the app admin
-- picks one Latin and one Arabic font for each kind of text (the club name, large
-- titles, headings, body text, buttons, labels, numbers and codes), from IBM Plex
-- (bundled, the default) or a font file they uploaded. Everyone gets the choice the next
-- time the app opens; the club name defaults to the drawn wordmark.
--
-- * Font files go to the club Drive like every upload (`files`, purpose "font"), through
--   the server functions, which add the row here. They are served by /api/font, to
--   anyone: a font is not private, and the app needs it before anyone signs in.
-- * A choice names a bundled font ("wordmark", "plex_sans", "plex_sans_arabic",
--   "plex_mono") or an uploaded one by id. No row means the default.

alter table public.files drop constraint files_purpose_check;
alter table public.files add constraint files_purpose_check check (purpose in ('profile_photo', 'font'));

create table public.fonts (
  id uuid primary key default app.uuid_v7(),
  family text not null check (length(btrim(family)) between 1 and 80),
  file uuid not null unique references public.files (id) on delete cascade,
  format text not null check (format in ('truetype', 'opentype', 'woff', 'woff2')),
  added_at timestamptz not null default now(),
  added_by uuid references public.profiles (id) on delete set null
);
comment on table public.fonts is 'P0.44: font files the app admin uploaded; written by the server functions alone.';
alter table public.fonts enable row level security;
revoke all on public.fonts from anon, authenticated;

create table public.font_choices (
  kind text not null check (kind in ('club_name', 'large_titles', 'headings', 'body', 'buttons', 'labels', 'codes')),
  script text not null check (script in ('latin', 'arabic')),
  font text not null check (font in ('wordmark', 'plex_sans', 'plex_sans_arabic', 'plex_mono')
                            or font ~ '^[0-9a-f-]{36}$'),
  primary key (kind, script)
);
comment on table public.font_choices is 'P0.44: the font for each kind of text, Latin and Arabic; no row is the default.';
alter table public.font_choices enable row level security;
revoke all on public.font_choices from anon, authenticated;

create trigger font_choices_audit after insert or update or delete on public.font_choices
  for each row execute function app.audit();
create trigger fonts_audit after insert or delete on public.fonts
  for each row execute function app.audit();

-- What the app loads at launch, signed in or not: the uploaded fonts and the choices.
create function public.font_settings()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'fonts', coalesce((
      select jsonb_agg(jsonb_build_object(
        'id', f.id, 'family', f.family, 'format', f.format,
        'added_on', to_char(f.added_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')) order by f.added_at)
      from public.fonts f), '[]'::jsonb),
    'choices', coalesce((
      select jsonb_agg(jsonb_build_object('kind', c.kind, 'script', c.script, 'font', c.font) order by c.kind, c.script)
      from public.font_choices c), '[]'::jsonb));
$$;
comment on function public.font_settings() is 'P0.44: the uploaded fonts and the font of each kind of text, for the app at launch.';
revoke all on function public.font_settings() from public;
grant execute on function public.font_settings() to anon, authenticated;

-- Apply: the app admin's choices replace the saved ones. Each is
-- {"kind", "script", "font"}; an uploaded font must exist, and the drawn wordmark is
-- only for the club name.
create function public.save_fonts(choices jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  c jsonb;
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Fonts are the app admin''s' using errcode = '42501';
  end if;
  for c in select value from jsonb_array_elements(coalesce(choices, '[]'::jsonb)) loop
    if c ->> 'font' = 'wordmark' and c ->> 'kind' <> 'club_name' then
      raise exception 'The drawn wordmark is only for the club name' using errcode = '22023';
    end if;
    if c ->> 'font' ~ '^[0-9a-f-]{36}$' and not exists (select 1 from public.fonts f where f.id::text = c ->> 'font') then
      raise exception 'No such font' using errcode = 'P0002';
    end if;
  end loop;
  delete from public.font_choices where true;
  insert into public.font_choices (kind, script, font)
  select e.pick ->> 'kind', e.pick ->> 'script', e.pick ->> 'font'
  from jsonb_array_elements(coalesce(choices, '[]'::jsonb)) as e (pick);
end;
$$;
comment on function public.save_fonts(jsonb) is 'P0.44: the app admin sets the font of each kind of text.';
revoke all on function public.save_fonts(jsonb) from public, anon;
grant execute on function public.save_fonts(jsonb) to authenticated;

-- Reset all: IBM Plex everywhere and the drawn wordmark; uploaded fonts stay in the list.
create function public.reset_fonts()
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if (select auth.uid()) is null or not app.is_app_admin((select auth.uid())) then
    raise exception 'Fonts are the app admin''s' using errcode = '42501';
  end if;
  delete from public.font_choices where true;
end;
$$;
comment on function public.reset_fonts() is 'P0.44: back to IBM Plex everywhere; uploaded fonts stay.';
revoke all on function public.reset_fonts() from public, anon;
grant execute on function public.reset_fonts() to authenticated;

-- For the server functions: whether this person may upload a font.
create function public.uploads_fonts(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.is_app_admin(viewer)
$$;
revoke all on function public.uploads_fonts(uuid) from public, anon, authenticated;
grant execute on function public.uploads_fonts(uuid) to service_role;
