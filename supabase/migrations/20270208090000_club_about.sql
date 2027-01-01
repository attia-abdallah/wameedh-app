-- P6.02 About Wameedh and P6.17 First-year guide (R68, R69): the club's own words, for
-- everyone, visitors too. The app carries a text for each in the three languages; what
-- whoever has the club's pages writes replaces it, one language at a time. The board on
-- About is read from the titles shown on the board (R76), so it changes with a mandate.

create table public.club_texts (
  page text not null check (page in ('about', 'what', 'why', 'when', 'videos')),
  lang text not null check (lang in ('en', 'fr', 'ar')),
  -- About has none.
  title text check (length(btrim(title)) between 1 and 120),
  body jsonb not null default '[]',
  written_by uuid references public.profiles (id) on delete set null,
  written_at timestamptz not null default now(),
  primary key (page, lang)
);
comment on table public.club_texts is 'P6.02, P6.17: what the club wrote on About and in the first-year guide, in each language.';
alter table public.club_texts enable row level security;
revoke all on public.club_texts from public, anon, authenticated;

-- The pictures on About, in order, out of Media.
create table public.about_pictures (
  item uuid primary key references public.media_items (id) on delete cascade,
  place int not null
);
comment on table public.about_pictures is 'P6.02: the pictures chosen for About. Everyone sees them while Media shares them with members.';
alter table public.about_pictures enable row level security;
revoke all on public.about_pictures from public, anon, authenticated;

-- A video on YouTube or Drive in a text: {k: "clip", at, id, name}.
do $do$
declare
  was text := replace(pg_get_functiondef('app.valid_blocks(jsonb)'::regprocedure), E'\r', '');
  a text := 'when b ->> ''k'' in (''picture'', ''video'') then';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'valid_blocks has changed'; end if;
  execute replace(was, a, $x$when b ->> 'k' = 'clip' then
           exists (select 1 from jsonb_object_keys(b) k where k not in ('k', 'at', 'id', 'name'))
           or coalesce(b ->> 'at', '') not in ('youtube', 'drive')
           or coalesce(b ->> 'id', '') !~ '^[A-Za-z0-9_-]{6,100}$'
           or (b ? 'name' and (jsonb_typeof(b -> 'name') <> 'string' or length(b ->> 'name') > 300))
         $x$ || a);
end;
$do$;
alter table public.club_texts add constraint club_texts_body check (app.valid_blocks(body));

create function app.edits_club_pages(person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select edits_club_pages.person is not null and app.holds(edits_club_pages.person, 'club_pages', true, null);
$$;
revoke all on function app.edits_club_pages(uuid) from public, anon, authenticated;

-- Chosen for About, a picture members may see is everyone's.
do $do$
declare
  was text := replace(pg_get_functiondef('app.sees_media(uuid,public.media_items)'::regprocedure), E'\r', '');
  a text := 'else exists (
      select 1 from public.media_albums a left join';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'sees_media has changed'; end if;
  execute replace(was, a, 'when exists (select 1 from public.about_pictures x where x.item = item.id) then true
    ' || a);
end;
$do$;

-- {lang: {title, body}} of a page.
create function app.club_text(page text)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_object_agg(c.lang, jsonb_strip_nulls(jsonb_build_object('title', c.title, 'body', c.body))), '{}'::jsonb)
  from public.club_texts c where c.page = club_text.page;
$$;
revoke all on function app.club_text(text) from public, anon, authenticated;

create function public.about_page()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'edits', app.edits_club_pages((select auth.uid())),
    'text', app.club_text('about'),
    'year', app.mandate_now(),
    'pictures', coalesce((
      select jsonb_agg(m.id order by x.place) from public.about_pictures x join public.media_items m on m.id = x.item
      where m.kind = 'picture' and m.rating is not null and not m.hidden and m.shared_with = 'album'), '[]'::jsonb),
    'board', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name, 'title', t.name,
        'builtin', t.builtin, 'fr', t.name_fr, 'ar', t.name_ar)) order by t.sort, t.name, p.full_name)
      from public.title_holders h
      join app.board_titles() t on t.id = h.title
      join public.profiles p on p.id = h.person and p.closed_at is null
      where h.event is null and btrim(coalesce(p.full_name, '')) <> ''), '[]'::jsonb));
$$;
comment on function public.about_page() is 'P6.02: what the club is, its pictures and its board now. For everyone.';

create function public.club_guide()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'edits', app.edits_club_pages((select auth.uid())),
    'parts', (select jsonb_object_agg(k, app.club_text(k)) from unnest(array['what', 'why', 'when', 'videos']) k));
$$;
comment on function public.club_guide() is 'P6.17: what the club wrote in the first-year guide. For everyone.';

create function public.save_club_text(page text, lang text, title text, body jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
begin
  if not app.edits_club_pages((select auth.uid())) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  if save_club_text.page <> 'about' and btrim(coalesce(save_club_text.title, '')) = '' then
    raise exception 'Give it a title' using errcode = '22023';
  end if;
  insert into public.club_texts as c (page, lang, title, body, written_by)
  values (save_club_text.page, save_club_text.lang,
    case when save_club_text.page <> 'about' then btrim(save_club_text.title) end,
    app.task_body(save_club_text.body), (select auth.uid()))
  on conflict (page, lang) do update
    set title = excluded.title, body = excluded.body, written_by = excluded.written_by, written_at = now();
end;
$$;
comment on function public.save_club_text(text, text, text, jsonb) is 'P6.02, P6.17: a page of the club, in one language.';

create function public.save_about_pictures(items uuid[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  ids uuid[] := coalesce(save_about_pictures.items, '{}');
begin
  if not app.edits_club_pages(me) then
    raise exception 'Not yours to choose' using errcode = '42501';
  end if;
  if cardinality(ids) > 12 or cardinality(ids) <> (select count(distinct x) from unnest(ids) x) then
    raise exception 'Twelve pictures at most, each once' using errcode = '22023';
  end if;
  -- One that was there and that Media hides since may stay: nobody sees it meanwhile.
  if exists (select 1 from unnest(ids) x
              where not exists (select 1 from public.about_pictures a where a.item = x)
                and not exists (select 1 from public.media_items m where m.id = x and m.kind = 'picture'
                                 and m.rating is not null and not m.hidden and m.shared_with = 'album'
                                 and app.sees_media(me, m))) then
    raise exception 'Only pictures shared with members' using errcode = '22023';
  end if;
  delete from public.about_pictures where true;
  insert into public.about_pictures (item, place) select x, n from unnest(ids) with ordinality u (x, n);
  insert into app.audit_log (actor, action, subject, row_id, new)
  values (me, 'update', 'about_pictures', 'about', jsonb_build_object('items', to_jsonb(ids)));
end;
$$;
comment on function public.save_about_pictures(uuid[]) is 'P6.02: the pictures on About, in this order.';

revoke all on function public.about_page(), public.club_guide(), public.save_club_text(text, text, text, jsonb),
  public.save_about_pictures(uuid[]) from public, anon;
grant execute on function public.about_page(), public.club_guide() to anon, authenticated;
grant execute on function public.save_club_text(text, text, text, jsonb), public.save_about_pictures(uuid[]) to authenticated;

-- The audit log: a page of the club written, its pictures chosen.
create function app.club_text_log()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  if tg_op = 'UPDATE' and (old.title, old.body) is not distinct from (new.title, new.body) then
    return null;
  end if;
  insert into app.audit_log (actor, action, subject, row_id, old, new)
  values ((select auth.uid()), 'update', 'club_texts', new.page, case when tg_op = 'UPDATE' then to_jsonb(old) end, to_jsonb(new));
  return null;
end;
$$;
revoke all on function app.club_text_log() from public, anon, authenticated;
create trigger club_texts_audit after insert or update on public.club_texts for each row execute function app.club_text_log();

do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('when l.subject = ''project_people'' and l.action = ''insert'' then ''project_joined''',
     'when l.subject = ''about_pictures'' or l.subject = ''club_texts'' and l.row_id = ''about'' then ''about_changed''
        when l.subject = ''club_texts'' then ''guide_changed''
        when l.subject = ''project_people'' and l.action = ''insert'' then ''project_joined''')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
