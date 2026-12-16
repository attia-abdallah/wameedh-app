-- P0.44 Fonts, upload a font file (abdallah, 16 Dec; Figma 724:159240 to 724:161058):
-- Upload opens a dialog where the app admin ticks the languages the font covers (Latin,
-- Arabic, one or both) and the kinds of text it is for (one or more). The font is not
-- applied: it shows up only in those choosers, to be picked and applied like any other.
--
-- * The server functions still add the row; the app then sets its uses. Until it does,
--   a font is offered everywhere (the defaults), never nowhere.
-- * Apply refuses an uploaded font for a kind or a script it wasn't ticked for.

alter table public.fonts
  add column scripts text[] not null default '{latin,arabic}'
    check (cardinality(scripts) > 0 and scripts <@ '{latin,arabic}'),
  add column kinds text[] not null default '{club_name,large_titles,headings,body,buttons,labels,codes}'
    check (cardinality(kinds) > 0 and kinds <@ '{club_name,large_titles,headings,body,buttons,labels,codes}');
comment on column public.fonts.scripts is 'P0.44: the languages ticked on upload: latin, arabic.';
comment on column public.fonts.kinds is 'P0.44: the kinds of text ticked on upload.';

create function public.set_font_uses(font uuid, scripts text[], kinds text[])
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
  if coalesce(cardinality(set_font_uses.scripts), 0) = 0 or coalesce(cardinality(set_font_uses.kinds), 0) = 0 then
    raise exception 'Tick at least one language and one kind of text' using errcode = '22023';
  end if;
  update public.fonts f
     set scripts = (select array_agg(distinct s order by s) from unnest(set_font_uses.scripts) s),
         kinds = (select array_agg(distinct k order by k) from unnest(set_font_uses.kinds) k)
   where f.id = set_font_uses.font;
  if not found then
    raise exception 'No such font' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.set_font_uses(uuid, text[], text[]) is 'P0.44: the languages and kinds of text an uploaded font is offered for.';
revoke all on function public.set_font_uses(uuid, text[], text[]) from public, anon;
grant execute on function public.set_font_uses(uuid, text[], text[]) to authenticated;

create or replace function public.font_settings()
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
        'added_on', to_char(f.added_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        'scripts', to_jsonb(f.scripts), 'kinds', to_jsonb(f.kinds)) order by f.added_at)
      from public.fonts f), '[]'::jsonb),
    'choices', coalesce((
      select jsonb_agg(jsonb_build_object('kind', c.kind, 'script', c.script, 'font', c.font) order by c.kind, c.script)
      from public.font_choices c), '[]'::jsonb));
$$;

create or replace function public.save_fonts(choices jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  c jsonb;
  f public.fonts;
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Fonts are the app admin''s' using errcode = '42501';
  end if;
  for c in select value from jsonb_array_elements(coalesce(choices, '[]'::jsonb)) loop
    if c ->> 'font' = 'wordmark' and c ->> 'kind' <> 'club_name' then
      raise exception 'The drawn wordmark is only for the club name' using errcode = '22023';
    end if;
    if c ->> 'font' ~ '^[0-9a-f-]{36}$' then
      select * into f from public.fonts x where x.id::text = c ->> 'font';
      if not found then
        raise exception 'No such font' using errcode = 'P0002';
      end if;
      if not (c ->> 'kind' = any (f.kinds) and c ->> 'script' = any (f.scripts)) then
        raise exception 'This font wasn''t uploaded for that text' using errcode = '22023';
      end if;
    end if;
  end loop;
  delete from public.font_choices where true;
  insert into public.font_choices (kind, script, font)
  select e.pick ->> 'kind', e.pick ->> 'script', e.pick ->> 'font'
  from jsonb_array_elements(coalesce(choices, '[]'::jsonb)) as e (pick);
end;
$$;
