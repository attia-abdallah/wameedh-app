-- P5.03 Review (PC 162:3428, phone 162:4417): rate A, B, C or F, hide, who can see it and a
-- comment, for the edit part of the pictures power. One picture at a time or a selection.
-- Who is on a picture comes with tagging (P5.06).

-- The media team's comments, a line each with who and when (the picture page, 163:3703).
-- Review's box is the reviewer's own latest one.
create table public.media_comments (
  id uuid primary key default app.uuid_v7(),
  item uuid not null references public.media_items (id) on delete cascade,
  person uuid references public.profiles (id) on delete set null,
  body text not null check (length(btrim(body)) between 1 and 500),
  created_at timestamptz not null default now()
);
create index media_comments_item on public.media_comments (item, created_at);
create index media_comments_person on public.media_comments (person);
comment on table public.media_comments is
  'P5.03 and P5.04: what the media team says about a picture; members never see it.';
alter table public.media_comments enable row level security;
revoke all on public.media_comments from anon, authenticated;
create trigger media_comments_audit after update or delete on public.media_comments
  for each row execute function app.audit();

-- What there is to review in an album, or in one of its sessions, hidden ones included. With
-- no album: the one with the newest picture still waiting, else nothing.
create function public.media_review(album uuid default null, session uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  a public.media_albums;
begin
  if media_review.album is null then
    select x.* into a
      from public.media_albums x join public.media_items i on i.album = x.id
     where i.rating is null and not i.hidden
       and app.holds(me, 'pictures', true, x.workshop) and app.sees_media(me, i)
     order by i.created_at desc, i.id desc limit 1;
    if a.id is null then
      return null;
    end if;
  else
    select * into a from public.media_albums x
     where x.id = media_review.album or x.workshop = media_review.album;
    if a.id is null then
      raise exception 'No such album' using errcode = 'P0002';
    end if;
  end if;
  if not coalesce(app.holds(me, 'pictures', true, a.workshop), false) then
    raise exception 'Reviewing needs the pictures power' using errcode = '42501';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'album', a.id,
    'name', coalesce(a.name, (select w.name from public.workshops w where w.id = a.workshop)),
    'kind', a.kind,
    'session', media_review.session,
    'n', (select s.n from (select x.id, row_number() over (order by x.position, x.id) as n
                           from public.workshop_sessions x where x.workshop = a.workshop) s
          where s.id = media_review.session),
    'items', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'name', f.name,
               'by', coalesce(p.full_name, i.photographer_name), 'at', i.created_at,
               'rating', i.rating, 'hidden', i.hidden, 'shared_with', i.shared_with,
               'comment', (select c.body from public.media_comments c
                           where c.item = i.id and c.person = me
                           order by c.created_at desc, c.id desc limit 1))) order by i.created_at, i.id)
      from public.media_items i
      join public.files f on f.id = i.file
      left join public.profiles p on p.id = i.photographer
      where i.album = a.id and (media_review.session is null or i.session = media_review.session)
        and app.sees_media(me, i)), '[]'::jsonb)));
end;
$$;
comment on function public.media_review(uuid, uuid) is 'P5.03: the pictures of an album or session, with their marks.';
revoke all on function public.media_review(uuid, uuid) from public, anon;
grant execute on function public.media_review(uuid, uuid) to authenticated;

-- One change for one picture or a selection: only the keys sent change. A rating sent as
-- null, or a comment sent empty, is taken away. All of them, or none.
create function public.media_mark(items uuid[], change jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  asked int := (select count(distinct x) from unnest(items) x);
  may int;
  said text := nullif(btrim(change ->> 'comment'), '');
  mine uuid;
begin
  if asked = 0 or asked > 500 then
    raise exception 'Between 1 and 500 pictures' using errcode = '22023';
  end if;
  if (change ? 'comment') and asked > 1 then
    raise exception 'A comment is for one picture' using errcode = '22023';
  end if;
  select count(*) into may
    from public.media_items i join public.media_albums a on a.id = i.album
   where i.id = any (items) and app.holds(me, 'pictures', true, a.workshop) and app.sees_media(me, i);
  if may <> asked then
    raise exception 'Not a picture this person reviews' using errcode = '42501';
  end if;
  update public.media_items i set
    rating = case when change ? 'rating' then change ->> 'rating' else i.rating end,
    hidden = case when change ? 'hidden' then (change ->> 'hidden')::boolean else i.hidden end,
    shared_with = case when change ? 'shared_with' then change ->> 'shared_with' else i.shared_with end
  where change ?| array['rating', 'hidden', 'shared_with'] and i.id = any (items);
  if change ? 'comment' then
    select c.id into mine from public.media_comments c
     where c.item = any (items) and c.person = me order by c.created_at desc, c.id desc limit 1;
    if said is null then
      delete from public.media_comments c where c.id = mine;
    elsif mine is null then
      insert into public.media_comments (item, person, body) values (items[1], me, said);
    else
      update public.media_comments c set body = said where c.id = mine;
    end if;
  end if;
end;
$$;
comment on function public.media_mark(uuid[], jsonb) is 'P5.03: rate, hide, share or comment.';
revoke all on function public.media_mark(uuid[], jsonb) from public, anon;
grant execute on function public.media_mark(uuid[], jsonb) to authenticated;

-- The file itself, for the server to have Drive draw it larger than the small copy.
create function public.media_original(viewer uuid, item uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select f.drive_id
  from public.media_items i
  join public.files f on f.id = i.file
  where i.id = media_original.item and app.sees_media(media_original.viewer, i);
$$;
comment on function public.media_original(uuid, uuid) is
  'P5.03: the Drive id of a picture or video, for the server functions only.';
revoke all on function public.media_original(uuid, uuid) from public, anon, authenticated;
grant execute on function public.media_original(uuid, uuid) to service_role;
