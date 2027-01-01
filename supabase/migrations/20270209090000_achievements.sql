-- P6.03 to P6.05 Achievements (R62, R75, R77, R78): what the club won, with its pictures, its
-- team, its project and its files. The power `club_posts` writes them. Only the competition's
-- name is needed; whatever is empty shows nothing.

create table public.achievements (
  id uuid primary key default app.uuid_v7(),
  event text not null check (length(btrim(event)) between 1 and 120),
  -- "1st place".
  result text check (length(result) between 1 and 80),
  day date,
  location text check (length(location) between 1 and 120),
  strong text check (length(strong) between 1 and 1000),
  about text check (length(about) between 1 and 3000),
  -- The media team's own poster: in place of the cover and the title.
  poster uuid references public.files (id) on delete set null,
  project text check (length(project) between 1 and 120),
  repository text check (repository ~* '^https?://[^\s"<>]+$' and length(repository) <= 500),
  files jsonb not null default '[]' check (app.valid_attached(files)),
  -- What was added: {kind: text, title, body}, {kind: fact, label, value}.
  parts jsonb not null default '[]' check (jsonb_typeof(parts) = 'array'),
  audience jsonb not null default '{"see": {"mode": "anyone", "groups": []}}'::jsonb,
  published_at timestamptz,
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index achievements_day on public.achievements (day desc nulls last);
create index achievements_poster on public.achievements (poster);
create index achievements_created_by on public.achievements (created_by);
create trigger achievements_touch before update on public.achievements for each row execute function app.touch_updated_at();
comment on table public.achievements is 'P6.05: what the club won or finished; a draft until published_at.';

-- Its covers (three at most) and its moments: a picture or a video of Media, or one sent here.
create table public.achievement_media (
  achievement uuid not null references public.achievements (id) on delete cascade,
  cover boolean not null,
  place int not null,
  item uuid references public.media_items (id) on delete cascade,
  file uuid references public.files (id) on delete cascade,
  caption text check (length(caption) between 1 and 300),
  check (num_nonnulls(item, file) = 1),
  primary key (achievement, cover, place)
);
create index achievement_media_item on public.achievement_media (item);
create index achievement_media_file on public.achievement_media (file);
comment on table public.achievement_media is 'P6.05: the covers and the moments of an achievement, in order.';

-- Who did it: somebody with an account, or a name from another university.
create table public.achievement_people (
  achievement uuid not null references public.achievements (id) on delete cascade,
  place int not null,
  person uuid references public.profiles (id) on delete cascade,
  name text check (length(btrim(name)) between 1 and 120),
  part text check (length(part) between 1 and 120),
  check (num_nonnulls(person, name) = 1),
  primary key (achievement, place)
);
create unique index achievement_people_once on public.achievement_people (achievement, person) where person is not null;
create index achievement_people_person on public.achievement_people (person);
comment on table public.achievement_people is 'P6.05: the team of an achievement.';

-- No foreign key to the achievement: a file is sent before a new one is saved.
create table public.achievement_files (
  file uuid primary key references public.files (id) on delete cascade,
  achievement uuid not null,
  sent_at timestamptz not null default now()
);
create index achievement_files_achievement on public.achievement_files (achievement);
comment on table public.achievement_files is 'P6.05: the files sent for an achievement.';

alter table public.achievements enable row level security;
alter table public.achievement_media enable row level security;
alter table public.achievement_people enable row level security;
alter table public.achievement_files enable row level security;
revoke all on public.achievements, public.achievement_media, public.achievement_people, public.achievement_files
  from public, anon, authenticated, service_role;

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''achievement_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

-- Who may what ---------------------------------------------------------------------------

create function app.posts_for_club(person uuid)
returns boolean language sql stable security definer set search_path = ''
as $$ select posts_for_club.person is not null and coalesce(app.holds(posts_for_club.person, 'club_posts', true, null), false) $$;

-- A draft: whoever has the power, to see or to edit.
create function app.sees_achievement(person uuid, a public.achievements)
returns boolean language sql stable security definer set search_path = ''
as $$
  select (a.published_at is not null and coalesce(app.audience_can(sees_achievement.person, a.audience, false), false))
      or (sees_achievement.person is not null and (app.posts_for_club(sees_achievement.person)
          or coalesce(app.holds(sees_achievement.person, 'club_posts', false, null), false)));
$$;
revoke all on function app.posts_for_club(uuid), app.sees_achievement(uuid, public.achievements) from public, anon, authenticated;

-- Shown in an achievement, a picture members may see is seen by whoever sees the achievement.
do $do$
declare
  was text := replace(pg_get_functiondef('app.sees_media(uuid,public.media_items)'::regprocedure), E'\r', '');
  a text := 'when exists (select 1 from public.about_pictures x where x.item = item.id) then true';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'sees_media has changed'; end if;
  execute replace(was, a, a || '
    when exists (select 1 from public.achievement_media x join public.achievements c on c.id = x.achievement
                  where x.item = item.id and app.sees_achievement(sees_media.person, c)) then true');
end;
$do$;

-- Reading --------------------------------------------------------------------------------

-- One that Media hides since isn't shown: {item or file, kind, seconds, caption, by}.
create function app.achievement_shows(achievement uuid, cover boolean)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('item', m.id, 'file', f.id,
           'kind', coalesce(m.kind, case when f.mime like 'video/%' then 'video' else 'picture' end), 'seconds', m.seconds,
           'caption', x.caption, 'album', app.album_name(m.album),
           'by', coalesce((select p.full_name from public.profiles p where p.id = m.photographer), m.photographer_name))) order by x.place), '[]'::jsonb)
    from public.achievement_media x
    left join public.media_items m on m.id = x.item
    left join public.files f on f.id = x.file
   where x.achievement = achievement_shows.achievement and x.cover = achievement_shows.cover
     and (f.id is not null or (m.rating is not null and not m.hidden and m.shared_with = 'album'));
$$;

create function app.achievement_poster(a public.achievements)
returns jsonb language sql stable security definer set search_path = ''
as $$ select jsonb_build_object('file', f.id, 'name', f.name, 'mime', f.mime, 'size', f.size) from public.files f where f.id = a.poster $$;

-- "Roboko 2026" and "Roboko 2025" are the same competition.
create function app.same_competition(event text)
returns text language sql immutable set search_path = ''
as $$ select btrim(regexp_replace(lower(btrim(event)), '[\s,]+[0-9]+([.,][0-9]+)?$', '')) $$;

create function app.achievement_row(a public.achievements)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('id', a.id, 'event', a.event, 'result', a.result, 'day', a.day,
    'cover', app.achievement_shows(a.id, true) -> 0, 'poster', app.achievement_poster(a),
    'draft', case when a.published_at is null then true end,
    'project', a.project,
    'names', (select jsonb_agg(coalesce(p.full_name, x.name) order by x.place)
                from public.achievement_people x left join public.profiles p on p.id = x.person where x.achievement = a.id)));
$$;
revoke all on function app.achievement_shows(uuid, boolean), app.achievement_poster(public.achievements), app.same_competition(text),
  app.achievement_row(public.achievements) from public, anon, authenticated;

create function public.achievements_home()
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  return case when app.posts_for_club(me) then jsonb_build_object('edits', true,
      -- How big what its editor sends can be.
      'limits', jsonb_strip_nulls(jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos'))))
    else '{}'::jsonb end || jsonb_build_object('results', coalesce((
    select jsonb_agg(app.achievement_row(a) order by a.day desc nulls last, a.created_at desc, a.id)
      from public.achievements a where app.sees_achievement(me, a)), '[]'::jsonb));
end;
$$;
comment on function public.achievements_home() is 'P6.03: the results somebody sees, the latest first.';

create function public.achievement_page(achievement uuid)
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  a public.achievements;
  edits boolean := app.posts_for_club(me);
begin
  select * into a from public.achievements x where x.id = achievement_page.achievement;
  if a.id is null or not app.sees_achievement(me, a) then
    raise exception 'No such result' using errcode = 'P0002';
  end if;
  return app.achievement_row(a) || jsonb_strip_nulls(jsonb_build_object(
    'edits', case when edits then true end,
    'location', a.location, 'strong', a.strong, 'about', a.about, 'repository', a.repository,
    'covers', app.achievement_shows(a.id, true), 'moments', app.achievement_shows(a.id, false),
    'files', app.session_attached(a.files), 'parts', a.parts,
    -- A profile opens for who is signed in.
    'team', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', case when me is not null and p.closed_at is null then p.id end, 'name', coalesce(p.full_name, x.name), 'part', x.part)) order by x.place)
               from public.achievement_people x left join public.profiles p on p.id = x.person where x.achievement = a.id),
    'others', (select jsonb_agg(jsonb_build_object('id', o.id, 'result', o.result, 'year', extract(year from o.day)::int) order by o.day desc)
                 from public.achievements o
                where o.day is not null and o.result is not null and o.published_at is not null
                  and app.same_competition(o.event) = app.same_competition(a.event) and app.sees_achievement(me, o)),
    'audience', case when edits then a.audience end,
    'asked', case when edits then (
       select jsonb_build_object('task', t.id, 'on', app.at_day(t.created_at), 'mine', t.opened_by is not distinct from me) from public.tasks t
        where t.about ->> 'kind' = 'achievement' and t.about ->> 'id' = a.id::text and t.status <> 'done'
        order by t.created_at desc limit 1) end));
end;
$$;
comment on function public.achievement_page(uuid) is 'P6.04: one result, as somebody sees it.';

-- Writing --------------------------------------------------------------------------------

create function app.valid_achievement_part(x jsonb)
returns boolean language sql immutable set search_path = ''
as $$
  select jsonb_typeof(x) = 'object' and pg_column_size(x) <= 60000 and case x ->> 'kind'
    when 'text' then not exists (select 1 from jsonb_object_keys(x) k where k not in ('kind', 'title', 'body'))
         and length(coalesce(x ->> 'title', '')) <= 120 and app.valid_blocks(x -> 'body') and not jsonb_path_exists(x, '$.body[*].file')
    when 'fact' then not exists (select 1 from jsonb_object_keys(x) k where k not in ('kind', 'label', 'value'))
         and length(btrim(coalesce(x ->> 'label', ''))) between 1 and 80 and length(btrim(coalesce(x ->> 'value', ''))) between 1 and 300
    else false end;
$$;
revoke all on function app.valid_achievement_part(jsonb) from public, anon, authenticated;

-- A new one's id is made on the device: sent twice, it is made once. `entry`: {id, event, result,
-- day, location, strong, about, poster, project, repository, files, parts, audience, publish,
-- covers and moments: [{item or file, caption}], team: [{person or name, part}]}.
-- What is published stays so. Errors: 42501, 22023.
create function public.save_achievement(entry jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  it uuid := (entry ->> 'id')::uuid;
  the_event text := btrim(coalesce(entry ->> 'event', ''));
  the_poster uuid := (entry ->> 'poster')::uuid;
  the_files jsonb := coalesce(nullif(entry -> 'files', 'null'), '[]');
  the_parts jsonb := coalesce(nullif(entry -> 'parts', 'null'), '[]');
  the_covers jsonb := coalesce(nullif(entry -> 'covers', 'null'), '[]');
  the_moments jsonb := coalesce(nullif(entry -> 'moments', 'null'), '[]');
  the_team jsonb := coalesce(nullif(entry -> 'team', 'null'), '[]');
  the_audience jsonb := entry -> 'audience';
begin
  if not app.posts_for_club(me) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  if it is null or length(the_event) not between 1 and 120
     or jsonb_typeof(the_parts) <> 'array' or jsonb_array_length(the_parts) > 40
     or jsonb_typeof(the_covers) <> 'array' or jsonb_array_length(the_covers) > 3
     or jsonb_typeof(the_moments) <> 'array' or jsonb_array_length(the_moments) > 100
     or jsonb_typeof(the_team) <> 'array' or jsonb_array_length(the_team) > 60
     or not app.valid_attached(the_files)
     or coalesce(the_audience -> 'see' ->> 'mode', '') not in ('anyone', 'accounts', 'members', 'conditions') then
    raise exception 'A result needs its competition' using errcode = '22023';
  end if;
  if exists (select 1 from jsonb_array_elements(the_parts) p where not coalesce(app.valid_achievement_part(p), false)) then
    raise exception 'A part isn''t complete' using errcode = '22023';
  end if;
  perform 1 from public.achievements a where a.id = it for update;
  -- Files sent for it, or that it has already.
  if exists (select 1 from (select b ->> 'file' as f from jsonb_array_elements(the_files || the_covers || the_moments) b where b ? 'file'
                            union all select the_poster::text where the_poster is not null) s
              where not exists (select 1 from public.achievement_files x where x.achievement = it and x.file::text = s.f)) then
    raise exception 'Not files sent for it' using errcode = '22023';
  end if;
  if the_poster is not null and not exists (select 1 from public.files f where f.id = the_poster
       and f.mime in ('image/png', 'image/jpeg', 'application/pdf')) then
    raise exception 'A poster is a picture or a PDF' using errcode = '22023';
  end if;
  -- A picture of Media: one members see, or one it has already, even hidden since.
  if exists (select 1 from jsonb_array_elements(the_covers || the_moments) b where b ? 'item'
              and not exists (select 1 from public.achievement_media x where x.achievement = it and x.item::text = b ->> 'item')
              and not exists (select 1 from public.media_items m where m.id::text = b ->> 'item'
                               and m.rating is not null and not m.hidden and m.shared_with = 'album' and app.sees_media(me, m))) then
    raise exception 'Only pictures shared with members' using errcode = '22023';
  end if;
  if exists (select 1 from jsonb_array_elements(the_team) b where b ? 'person'
              and not exists (select 1 from public.profiles p where p.id::text = b ->> 'person')) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  insert into public.achievements as a (id, event, result, day, location, strong, about, poster, project, repository, files, parts,
      audience, published_at, created_by)
  values (it, the_event, nullif(btrim(entry ->> 'result'), ''), nullif(entry ->> 'day', '')::date, nullif(btrim(entry ->> 'location'), ''),
      nullif(btrim(entry ->> 'strong'), ''), nullif(btrim(entry ->> 'about'), ''), the_poster, nullif(btrim(entry ->> 'project'), ''),
      nullif(btrim(entry ->> 'repository'), ''), the_files, the_parts, jsonb_build_object('see', the_audience -> 'see'),
      case when (entry ->> 'publish')::boolean then now() end, me)
  on conflict (id) do update set event = excluded.event, result = excluded.result, day = excluded.day, location = excluded.location,
      strong = excluded.strong, about = excluded.about, poster = excluded.poster, project = excluded.project, repository = excluded.repository,
      files = excluded.files, parts = excluded.parts, audience = excluded.audience, published_at = coalesce(a.published_at, excluded.published_at);
  delete from public.achievement_media x where x.achievement = it;
  insert into public.achievement_media (achievement, cover, place, item, file, caption)
  select it, s.cover, s.n, (s.v ->> 'item')::uuid, (s.v ->> 'file')::uuid, nullif(btrim(s.v ->> 'caption'), '')
    from (select true as cover, c.v, c.n from jsonb_array_elements(the_covers) with ordinality c (v, n)
          union all select false, m.v, m.n from jsonb_array_elements(the_moments) with ordinality m (v, n)) s;
  delete from public.achievement_people x where x.achievement = it;
  insert into public.achievement_people (achievement, place, person, name, part)
  select it, t.n, (t.v ->> 'person')::uuid, case when not t.v ? 'person' then btrim(t.v ->> 'name') end, nullif(btrim(t.v ->> 'part'), '')
    from jsonb_array_elements(the_team) with ordinality t (v, n);
  return it;
end;
$$;
comment on function public.save_achievement(jsonb) is 'P6.05: writes a result, a draft or published.';

revoke all on function public.achievements_home(), public.achievement_page(uuid), public.save_achievement(jsonb) from public, anon;
grant execute on function public.achievements_home(), public.achievement_page(uuid) to anon, authenticated;
grant execute on function public.save_achievement(jsonb) to authenticated;

-- What its editor chooses from, the pictures power or not: what members see of Media, the latest
-- albums first. {albums: [{id, name}], items: [{id, kind, seconds, album, rating, by}]}.
create function public.achievement_media_choices()
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not app.posts_for_club(me) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  return (
    with i as (
      select m.*, a.day from public.media_items m join public.media_albums a on a.id = m.album
       where m.rating is not null and not m.hidden and m.shared_with = 'album' and app.sees_media(me, m))
    select jsonb_build_object(
      'albums', coalesce((select jsonb_agg(jsonb_build_object('id', x.album, 'name', app.album_name(x.album)) order by x.day desc, x.album)
                            from (select distinct i.album, i.day from i) x), '[]'::jsonb),
      'items', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', i.id, 'kind', i.kind, 'seconds', i.seconds,
                  'album', i.album, 'rating', i.rating)) order by i.day desc, i.created_at desc, i.id) from i), '[]'::jsonb)));
end;
$$;
comment on function public.achievement_media_choices() is 'P6.05: the pictures a result can show.';

-- "Ask Media for pictures" opens a ticket about it, to the Media team.
do $do$
declare
  was text := replace(pg_get_functiondef('public.save_task(jsonb)'::regprocedure), E'\r', '');
  a text := 'not in (''workshop'', ''album'', ''contact'')';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'save_task has changed'; end if;
  execute replace(was, a, 'not in (''workshop'', ''album'', ''contact'', ''achievement'')');
end;
$do$;

-- `title` in the words of who asks: "Pictures of Roboko 2026".
create function public.ask_achievement_pictures(achievement uuid, event text, title text, what text, due date)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  it uuid;
  the_title text := left(btrim(coalesce(ask_achievement_pictures.title, '')), 200);
  the_what text := nullif(left(btrim(coalesce(ask_achievement_pictures.what, '')), 8000), '');
begin
  -- Writing the results is enough, whoever opens tickets to the team otherwise.
  if not app.posts_for_club(me) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  if the_title = '' or ask_achievement_pictures.achievement is null then
    raise exception 'The ticket isn''t complete' using errcode = '22023';
  end if;
  insert into public.tasks (title, body, due_on, about, opened_by)
  values (the_title, the_what, ask_achievement_pictures.due, jsonb_build_object('kind', 'achievement',
            'id', ask_achievement_pictures.achievement, 'name', left(btrim(coalesce(ask_achievement_pictures.event, '')), 200)), me)
  returning id into it;
  insert into public.task_people (task, person, follows, seen_at) values (it, me, true, clock_timestamp());
  insert into public.task_to (task, title, position) select it, t.id, 1 from public.titles t where t.builtin = 'media_team';
  perform app.task_tell(it, app.task_everyone(it), 'new', me, the_what);
  return it;
end;
$$;
comment on function public.ask_achievement_pictures(uuid, text, text, text, date) is 'P6.05: a ticket to the Media team.';
revoke all on function public.achievement_media_choices(), public.ask_achievement_pictures(uuid, text, text, text, date) from public, anon;
grant execute on function public.achievement_media_choices(), public.ask_achievement_pictures(uuid, text, text, text, date) to authenticated;

-- On a public profile: the results somebody was part of.
do $do$
declare
  was text := replace(pg_get_functiondef('public.public_profile(uuid)'::regprocedure), E'\r', '');
  a text := '''admin_view'', app.holds(me, ''people'', false, null)';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'public_profile has changed'; end if;
  execute replace(was, a, '''results'', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(''id'', r.id, ''event'', r.event, ''result'', r.result,
        ''day'', r.day, ''part'', x.part)) order by r.day desc nulls last, r.id)
      from public.achievement_people x join public.achievements r on r.id = x.achievement
     where x.person = p.id and r.published_at is not null and app.sees_achievement(me, r)),
    ' || a);
end;
$do$;

-- The functions below are the server's: it says who is asking ------------------------------

create function public.achievement_file_place(viewer uuid, achievement uuid, task uuid default null)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_build_object('name', coalesce((select a.event from public.achievements a where a.id = achievement_file_place.achievement), 'New result'),
           'pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos'))
   where app.posts_for_club(achievement_file_place.viewer);
$$;
comment on function public.achievement_file_place(uuid, uuid, uuid) is 'P6.05: where a file goes and how big it may be; the server asks.';

create function public.achievement_file_add(viewer uuid, achievement uuid, task uuid, file jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
declare
  made uuid;
begin
  if not app.posts_for_club(viewer) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (achievement_file_add.file ->> 'drive_id', achievement_file_add.file ->> 'name', achievement_file_add.file ->> 'mime',
          (achievement_file_add.file ->> 'size')::bigint, 'achievement_file', viewer)
  returning id into made;
  insert into public.achievement_files (file, achievement) values (made, achievement_file_add.achievement);
  return made;
end;
$$;
comment on function public.achievement_file_add(uuid, uuid, uuid, jsonb) is 'P6.05: records a file that was sent; the server asks.';

create function app.achievement_file_kept(file uuid, achievement uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select exists (select 1 from public.achievements a where a.id = achievement_file_kept.achievement
                  and (a.poster = achievement_file_kept.file or a.files @> jsonb_build_array(jsonb_build_object('file', achievement_file_kept.file))))
      or exists (select 1 from public.achievement_media x where x.achievement = achievement_file_kept.achievement and x.file = achievement_file_kept.file);
$$;
revoke all on function app.achievement_file_kept(uuid, uuid) from public, anon, authenticated;

-- What an achievement has, for whoever sees it, a visitor included; before that, for who writes.
create function public.achievement_file_opens(viewer uuid, file uuid)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'name', f.name))
    from public.achievement_files x join public.files f on f.id = x.file
   where x.file = achievement_file_opens.file
     and (app.posts_for_club(achievement_file_opens.viewer)
       or (app.achievement_file_kept(x.file, x.achievement) and exists (
             select 1 from public.achievements a where a.id = x.achievement and app.sees_achievement(achievement_file_opens.viewer, a))));
$$;
comment on function public.achievement_file_opens(uuid, uuid) is 'P6.04: where a file is, for who may open it; the server asks.';

create function public.achievement_files_unused(viewer uuid, achievement uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  asked uuid[] := coalesce(achievement_files_unused.files, '{}');
begin
  if not app.posts_for_club(viewer) then
    return null;
  end if;
  if achievement_files_unused.gone then
    delete from public.files f using public.achievement_files x
     where x.file = f.id and f.id = any (asked) and not app.achievement_file_kept(f.id, x.achievement);
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id))
      from (select f.id, f.drive_id from public.achievement_files x join public.files f on f.id = x.file
             where ((x.achievement = achievement_files_unused.achievement and f.id = any (asked)) or x.sent_at < now() - interval '7 days')
               and not app.achievement_file_kept(f.id, x.achievement)
             order by x.sent_at limit 50) u), '[]'::jsonb);
end;
$$;
comment on function public.achievement_files_unused(uuid, uuid, uuid[], boolean) is 'P6.05: files that go to the Drive''s trash; the server asks.';

-- Its files first, then `gone`: the achievement. Media's pictures stay in their albums.
create function public.achievement_delete(viewer uuid, task uuid, gone boolean default false)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  sent uuid[];
begin
  if not app.posts_for_club(viewer) then
    return null;
  end if;
  perform 1 from public.achievements a where a.id = achievement_delete.task for update;
  select coalesce(array_agg(x.file), '{}') into sent from public.achievement_files x where x.achievement = achievement_delete.task;
  if not achievement_delete.gone then
    return coalesce((select jsonb_agg(jsonb_build_object('file', f.drive_id)) from public.files f where f.id = any (sent)), '[]'::jsonb);
  end if;
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer, 'role', 'service_role')::text, true);
  delete from public.achievements a where a.id = achievement_delete.task;
  delete from public.files f where f.id = any (sent);
  return '[]'::jsonb;
end;
$$;
comment on function public.achievement_delete(uuid, uuid, boolean) is 'P6.05: deletes a result once its files are in the Drive''s trash; the server asks.';

revoke all on function public.achievement_file_place(uuid, uuid, uuid), public.achievement_file_add(uuid, uuid, uuid, jsonb),
  public.achievement_file_opens(uuid, uuid), public.achievement_files_unused(uuid, uuid, uuid[], boolean),
  public.achievement_delete(uuid, uuid, boolean) from public, anon, authenticated;
grant execute on function public.achievement_file_place(uuid, uuid, uuid), public.achievement_file_add(uuid, uuid, uuid, jsonb),
  public.achievement_file_opens(uuid, uuid), public.achievement_files_unused(uuid, uuid, uuid[], boolean),
  public.achievement_delete(uuid, uuid, boolean) to service_role;

-- The audit log: written, published, changed, deleted.
create trigger achievements_audit after insert or update or delete on public.achievements for each row execute function app.audit();
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('''place'', case l.subject when ''projects'' then', '''place'', case l.subject when ''achievements'' then coalesce(l.new, l.old) ->> ''event'' when ''projects'' then'),
    ('when l.subject = ''projects'' and l.action = ''insert'' then ''project_made''',
     'when l.subject = ''achievements'' then case l.action
          when ''insert'' then case when l.new ->> ''published_at'' is null then ''result_written'' else ''result_published'' end
          when ''delete'' then ''result_deleted''
          else case when l.old ->> ''published_at'' is null and l.new ->> ''published_at'' is not null then ''result_published''
                    when l.old - ''updated_at'' <> l.new - ''updated_at'' then ''result_changed'' end end
        when l.subject = ''projects'' and l.action = ''insert'' then ''project_made''')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
