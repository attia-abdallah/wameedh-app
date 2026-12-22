-- P5.01 Media and its albums (vision 10; phone 157:204, PC 157:425, album 157:313).
--
-- * An album is a workshop's (one each) or stands on its own: an event, a competition or a
--   trip. A picture belongs to an album and, when there is one, to a session.
-- * Files are on the club Drive; only the server functions add rows (public.files).
-- * Pictures and videos live in one table (R127).
-- * The pictures power runs Media: view sees every album, what waits for review and what
--   is hidden; edit rates, hides and uploads (their screens come next).
-- * Everyone else opens an album from its workshop and gets only what is shared with them.

alter table public.files drop constraint files_purpose_check;
alter table public.files add constraint files_purpose_check
  check (purpose in ('profile_photo', 'font', 'application_file', 'media'));

create table public.media_albums (
  id uuid primary key default app.uuid_v7(),
  kind text not null check (kind in ('workshop', 'event', 'competition', 'trip')),
  -- A workshop with pictures is not deleted under them.
  workshop uuid unique references public.workshops (id) on delete restrict,
  name text check (name is null or length(btrim(name)) between 1 and 80),
  day date,
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  check ((kind = 'workshop') = (workshop is not null)),
  -- A workshop's album takes the workshop's name and days, so a rename follows.
  check (workshop is not null or name is not null)
);
comment on table public.media_albums is 'P5.01: a workshop''s album, or an event, a competition or a trip.';

create table public.media_items (
  id uuid primary key default app.uuid_v7(),
  album uuid not null references public.media_albums (id) on delete restrict,
  session uuid references public.workshop_sessions (id) on delete set null,
  file uuid not null unique references public.files (id) on delete cascade,
  kind text not null check (kind in ('picture', 'video')),
  seconds int check (seconds is null or (kind = 'video' and seconds >= 0)),
  photographer uuid references public.profiles (id) on delete set null,
  -- Someone without an account, typed by hand (P5.02 Other).
  photographer_name text check (photographer_name is null or length(btrim(photographer_name)) between 1 and 80),
  -- Who can see it: everyone who sees the album, the board, the media team, the app admin.
  shared_with text not null default 'album' check (shared_with in ('album', 'board', 'media', 'admin')),
  rating text check (rating in ('A', 'B', 'C', 'F')),
  hidden boolean not null default false,
  uploaded_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now()
);
create index media_items_album on public.media_items (album, created_at desc);
comment on table public.media_items is 'P5.01: one picture or video of an album; the file itself is on the club Drive.';

alter table public.media_albums enable row level security;
alter table public.media_items enable row level security;
revoke all on public.media_albums, public.media_items from anon, authenticated;

create trigger media_albums_audit after insert or update or delete on public.media_albums
  for each row execute function app.audit();
create trigger media_items_audit after update or delete on public.media_items
  for each row execute function app.audit();

-- Whether a person sees one picture. Hidden ones, and ones for the media team, need the
-- pictures power; one kept for the app admin is seen by nobody else, the media team included.
create function app.sees_media(person uuid, item public.media_items)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case
    when app.is_app_admin(sees_media.person) then true
    when item.shared_with = 'admin' then false
    when app.holds(sees_media.person, 'pictures', false,
           (select a.workshop from public.media_albums a where a.id = item.album)) then true
    when item.hidden or item.shared_with = 'media' then false
    when item.shared_with = 'board' then exists (
      select 1 from public.title_holders h join public.titles t on t.id = h.title
      where h.person = sees_media.person and h.event is null
        and (t.on_board or t.all_powers or t.builtin = 'board_member'))
    else exists (
      select 1 from public.media_albums a left join public.workshops w on w.id = a.workshop
      where a.id = item.album
        and case when a.workshop is null or w.audience is null then sees_media.person is not null
                 else app.audience_can(sees_media.person, w.audience, false) end
        and (a.workshop is null or w.published_at is not null))
  end;
$$;
revoke all on function app.sees_media(uuid, public.media_items) from public, anon, authenticated;

-- An album's own line: "Workshop, Dec 2026. 146 pictures and 4 videos in 3 sessions".
create function app.album_line(a public.media_albums, viewer uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', a.id, 'kind', a.kind,
    'name', coalesce(w.name, a.name),
    'day', coalesce(
      (select min(s.day) from public.workshop_sessions s where s.workshop = a.workshop),
      a.day, (a.created_at at time zone 'Africa/Algiers')::date),
    'pictures', c.pictures, 'videos', c.videos, 'sessions', c.sessions))
  from (select count(*) filter (where i.kind = 'picture') as pictures,
               count(*) filter (where i.kind = 'video') as videos,
               count(distinct i.session) as sessions
        from public.media_items i
        where i.album = a.id and not i.hidden and app.sees_media(viewer, i)) c
  left join public.workshops w on w.id = a.workshop;
$$;
revoke all on function app.album_line(public.media_albums, uuid) from public, anon, authenticated;

-- P5.01 Media: every album with pictures, latest first, each with its four newest; how many
-- wait for a rating and how many are hidden.
create function public.media_home()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'pictures', false, null) then
    raise exception 'Media needs the pictures power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'to_review', (select count(*) from public.media_items i
                  where i.rating is null and not i.hidden and app.sees_media(me, i)),
    'hidden', (select count(*) from public.media_items i where i.hidden and app.sees_media(me, i)),
    'albums', coalesce((
      select jsonb_agg(l.line || jsonb_build_object('strip', (
               select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                        'id', p.id, 'kind', p.kind, 'seconds', p.seconds)) order by p.created_at desc, p.id desc)
               from (select i.* from public.media_items i
                     where i.album = l.id and not i.hidden and app.sees_media(me, i)
                     order by i.created_at desc, i.id desc limit 4) p))
             order by l.line ->> 'day' desc, l.id desc)
      from (select a.id, app.album_line(a, me) as line from public.media_albums a) l
      where (l.line ->> 'pictures')::int + (l.line ->> 'videos')::int > 0), '[]'::jsonb));
end;
$$;
comment on function public.media_home() is 'P5.01 Media: the albums, for the pictures power.';
revoke all on function public.media_home() from public, anon;
grant execute on function public.media_home() to authenticated;

-- P5.01 an album: by its id, or by its workshop's (from the workshop page). Someone who may
-- see nothing in it is told it isn't there. Tools and what waits are for the pictures power.
create function public.media_album(album uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  a public.media_albums;
  runs boolean;
  items jsonb;
begin
  select * into a from public.media_albums x
   where x.id = media_album.album or x.workshop = media_album.album;
  runs := app.holds(me, 'pictures', false, a.workshop);
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'session', i.session))
           order by i.created_at desc, i.id desc)
    into items
    from public.media_items i
   where i.album = a.id and not i.hidden and app.sees_media(me, i);
  if a.id is null or (items is null and not coalesce(runs, false)) then
    raise exception 'No such album' using errcode = 'P0002';
  end if;
  return app.album_line(a, me) || jsonb_strip_nulls(jsonb_build_object(
    'edits', app.holds(me, 'pictures', true, a.workshop),
    'to_review', case when runs then (
      select count(*) from public.media_items i
      where i.album = a.id and i.rating is null and not i.hidden and app.sees_media(me, i)) end,
    'days', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', s.id, 'n', s.n, 'day', s.day)) order by s.n)
             from (select x.id, x.day, row_number() over (order by x.position, x.id) as n
                   from public.workshop_sessions x where x.workshop = a.workshop) s),
    'items', coalesce(items, '[]'::jsonb)));
end;
$$;
comment on function public.media_album(uuid) is 'P5.01 an album: what this person may see of it.';
revoke all on function public.media_album(uuid) from public;
grant execute on function public.media_album(uuid) to anon, authenticated;
