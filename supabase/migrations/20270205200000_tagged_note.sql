-- Flow map 4.5 and P5.06 ("Tagged; they're notified"): somebody tagged in pictures or videos
-- gets a note once they can open them, one an album however many there are. What waits for
-- review, is hidden or isn't for them says nothing, and neither does tagging yourself.

alter table public.media_tags add column told_at timestamptz;
comment on column public.media_tags.told_at is 'When their Inbox said so; empty while it has not.';
-- Nobody is told now about what was tagged before.
alter table public.media_tags disable trigger media_tags_audit;
update public.media_tags set told_at = now();
alter table public.media_tags enable trigger media_tags_audit;
create index media_tags_untold on public.media_tags (created_at) where told_at is null and person is not null;

-- Telling somebody isn't a change worth a line in the log.
drop trigger media_tags_audit on public.media_tags;
create trigger media_tags_audit after delete or update of item, person, typed, tagged_by on public.media_tags
  for each row execute function app.audit();

-- Ten minutes for whoever tags to take it back. While the last note about an album is unread,
-- more of its pictures change that note rather than add one.
create function app.tell_tagged()
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  r record;
  told int := 0;
begin
  for r in
    with due as (
      update public.media_tags t set told_at = now()
        from public.media_items i, public.profiles p
       where i.id = t.item and p.id = t.person and p.closed_at is null
         and t.told_at is null and t.created_at < now() - interval '10 minutes'
         and i.rating is not null and not i.hidden and app.sees_media(t.person, i)
      returning t.person, t.tagged_by, i.album, i.kind
    )
    select d.person, d.album, coalesce(w.name, a.name) as name,
           count(*) filter (where d.kind = 'picture') as pictures,
           count(*) filter (where d.kind = 'video') as videos
      from due d
      join public.media_albums a on a.id = d.album
      left join public.workshops w on w.id = a.workshop
     where d.tagged_by is distinct from d.person
     group by d.person, d.album, w.name, a.name
  loop
    update public.inbox_notes n
       set data = n.data || jsonb_build_object('name', r.name,
             'pictures', coalesce((n.data ->> 'pictures')::int, 0) + r.pictures,
             'videos', coalesce((n.data ->> 'videos')::int, 0) + r.videos)
     where n.person = r.person and n.kind = 'tagged' and n.read_at is null and n.data ->> 'album' = r.album::text;
    if not found then
      insert into public.inbox_notes (person, kind, data) values (r.person, 'tagged',
        jsonb_build_object('album', r.album, 'name', r.name, 'pictures', r.pictures, 'videos', r.videos));
    end if;
    told := told + 1;
  end loop;
  return told;
end;
$$;
comment on function app.tell_tagged() is 'Flow map 4.5: who was tagged gets a note; pg_cron calls it every 5 minutes.';
revoke all on function app.tell_tagged() from public, anon, authenticated;
select cron.schedule('tagged', '*/5 * * * *', 'select app.tell_tagged()');
