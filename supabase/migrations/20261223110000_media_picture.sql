-- P5.04 Picture (phone 163:3703, PC 163:3785; a member 163:3757): one picture or video, with
-- its credit. Whoever holds the pictures power also gets its rating, who can see it and the
-- media team's comments. Who is on it comes with tagging (P5.06).

create function public.media_item(item uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  i public.media_items;
  a public.media_albums;
  runs boolean;
begin
  select * into i from public.media_items x where x.id = media_item.item;
  if i.id is null or not coalesce(app.sees_media(me, i), false) then
    raise exception 'No such picture' using errcode = 'P0002';
  end if;
  select * into a from public.media_albums x where x.id = i.album;
  runs := coalesce(app.holds(me, 'pictures', false, a.workshop), false);
  return jsonb_strip_nulls(jsonb_build_object(
    'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'at', i.created_at,
    'name', (select f.name from public.files f where f.id = i.file),
    'by', coalesce((select p.full_name from public.profiles p where p.id = i.photographer), i.photographer_name),
    'album', a.id, 'album_kind', a.kind,
    'album_name', coalesce(a.name, (select w.name from public.workshops w where w.id = a.workshop)),
    'n', (select s.n from (select x.id, row_number() over (order by x.position, x.id) as n
                           from public.workshop_sessions x where x.workshop = a.workshop) s
          where s.id = i.session),
    'day', coalesce((select x.day from public.workshop_sessions x where x.id = i.session), a.day),
    'runs', runs,
    'edits', coalesce(app.holds(me, 'pictures', true, a.workshop), false)))
    || case when runs then jsonb_strip_nulls(jsonb_build_object(
      'rating', i.rating, 'hidden', i.hidden, 'shared_with', i.shared_with,
      'comments', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('by', p.full_name, 'at', c.created_at, 'body', c.body))
                 order by c.created_at, c.id)
        from public.media_comments c left join public.profiles p on p.id = c.person
        where c.item = i.id), '[]'::jsonb))) else '{}'::jsonb end;
end;
$$;
comment on function public.media_item(uuid) is 'P5.04: one picture or video, as this person may see it.';
revoke all on function public.media_item(uuid) from public;
grant execute on function public.media_item(uuid) to anon, authenticated;

-- As in P5.03, with "say": one more comment, for one picture. Sent twice (the answer was lost
-- on the way), the same words are kept once.
create or replace function public.media_mark(items uuid[], change jsonb)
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
  more text := nullif(btrim(change ->> 'say'), '');
  mine public.media_comments;
begin
  if asked = 0 or asked > 500 then
    raise exception 'Between 1 and 500 pictures' using errcode = '22023';
  end if;
  if (change ?| array['comment', 'say']) and asked > 1 then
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
  if change ?| array['comment', 'say'] then
    select * into mine from public.media_comments c
     where c.item = any (items) and c.person = me order by c.created_at desc, c.id desc limit 1;
  end if;
  if change ? 'comment' then
    if said is null then
      delete from public.media_comments c where c.id = mine.id;
    elsif mine.id is null then
      insert into public.media_comments (item, person, body) values (items[1], me, said);
    else
      update public.media_comments c set body = said where c.id = mine.id;
    end if;
  end if;
  if more is not null and more is distinct from mine.body then
    insert into public.media_comments (item, person, body) values (items[1], me, more);
  end if;
end;
$$;
