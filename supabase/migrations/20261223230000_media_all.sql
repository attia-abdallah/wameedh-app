-- abdallah, 23 Dec: a workshop shows in Media as soon as it exists, before its first picture,
-- with its sessions inside; and All shows every picture of the club in one place (P5.16).

-- Every workshop has its album from the start. An empty one goes with its workshop; one with
-- pictures still keeps the workshop from being deleted (media_items restricts it).
alter table public.media_albums drop constraint media_albums_workshop_fkey;
alter table public.media_albums add constraint media_albums_workshop_fkey
  foreign key (workshop) references public.workshops (id) on delete cascade;

-- Nobody made these by hand, so they aren't in the audit log.
drop trigger media_albums_audit on public.media_albums;
create trigger media_albums_audit after update or delete on public.media_albums
  for each row execute function app.audit();
create trigger media_albums_made after insert on public.media_albums
  for each row when (new.workshop is null) execute function app.audit();

create function app.workshop_album()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  insert into public.media_albums (kind, workshop, created_by) values ('workshop', new.id, new.created_by)
    on conflict (workshop) do nothing;
  return new;
end;
$$;
revoke all on function app.workshop_album() from public, anon, authenticated;

insert into public.media_albums (kind, workshop, created_by)
  select 'workshop', w.id, w.created_by from public.workshops w
  on conflict (workshop) do nothing;
create trigger workshops_album after insert on public.workshops
  for each row execute function app.workshop_album();

-- A draft's album takes pictures too, from whoever works on the draft.
create or replace function app.media_place(viewer uuid, place uuid)
returns table (kind text, workshop uuid, album uuid, name text, day date)
language sql
stable
security definer
set search_path = ''
as $$
  select 'workshop', w.id, a.id, w.name,
         (select min(s.day) from public.workshop_sessions s where s.workshop = w.id)
    from public.workshops w left join public.media_albums a on a.workshop = w.id
   where (media_place.place is null or media_place.place in (w.id, a.id))
     and app.holds(media_place.viewer, 'pictures', true, w.id)
  union all
  select a.kind, null, a.id, a.name, a.day
    from public.media_albums a
   where a.workshop is null
     and (media_place.place is null or media_place.place = a.id)
     and app.holds(media_place.viewer, 'pictures', true, null);
$$;

create or replace function public.media_home()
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
    'tags', (select count(*) from public.media_tags t join public.media_items i on i.id = t.item
             join public.media_albums l on l.id = i.album
             where t.person is null and app.holds(me, 'pictures', true, l.workshop) and app.sees_media(me, i)),
    'albums', coalesce((
      select jsonb_agg(l.line || jsonb_build_object('strip', coalesce((
               select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                        'id', p.id, 'kind', p.kind, 'seconds', p.seconds)) order by p.created_at desc, p.id desc)
               from (select i.* from public.media_items i
                     where i.album = l.id and not i.hidden and app.sees_media(me, i)
                     order by i.created_at desc, i.id desc limit 4) p), '[]'::jsonb))
             order by l.line ->> 'day' desc, l.id desc)
      from (select a.id, app.album_line(a, me) as line,
                   -- A draft shows to whoever works on it.
                   exists (select 1 from public.workshops w where w.id = a.workshop
                            and (w.published_at is not null or app.works_on(me, w.id))) as workshop
            from public.media_albums a) l
      where l.workshop or (l.line ->> 'pictures')::int + (l.line ->> 'videos')::int > 0), '[]'::jsonb));
end;
$$;

-- P5.16 All: every picture this person sees, newest first, each with its album and what the
-- filter asks. Hidden ones come marked, to show when they're asked for. Who is on them only
-- with "Search pictures by person": over the whole club, that is what filtering by person is.
create function public.media_all()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  names boolean;
begin
  if me is null or not app.holds(me, 'pictures', false, null) then
    raise exception 'Media needs the pictures power' using errcode = '42501';
  end if;
  names := app.holds(me, 'search_by_person', false, null);
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'album', i.album, 'rating', i.rating,
             'hidden', case when i.hidden then true end,
             'size', f.size, 'by', coalesce(p.full_name, i.photographer_name),
             'people', case when names then app.media_people(i.id) end))
             order by i.created_at desc, i.id desc)
      from public.media_items i
      join public.files f on f.id = i.file
      left join public.profiles p on p.id = i.photographer
     where app.sees_media(me, i)), '[]'::jsonb);
end;
$$;
comment on function public.media_all() is 'P5.16: every picture of the club this person sees, with its album.';
revoke all on function public.media_all() from public, anon;
grant execute on function public.media_all() to authenticated;
