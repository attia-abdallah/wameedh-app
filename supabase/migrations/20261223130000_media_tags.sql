-- P5.05 Hidden (166:4665), P5.06 Tag people (164:4362) and P5.09 Tags to confirm (166:4914).
-- Whoever sees a picture can say who is on it; who is on it shows only to the pictures power.
-- A guest types a name, which waits until the media team says who it is or drops it.

create table public.media_tags (
  id uuid primary key default app.uuid_v7(),
  item uuid not null references public.media_items (id) on delete cascade,
  person uuid references public.profiles (id) on delete cascade,
  -- A guest's own words, until someone confirms them.
  typed text check (length(btrim(typed)) between 2 and 80),
  tagged_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  check ((person is null) <> (typed is null))
);
create unique index media_tags_person_once on public.media_tags (item, person) where person is not null;
create unique index media_tags_typed_once on public.media_tags (item, lower(btrim(typed))) where typed is not null;
create index media_tags_person on public.media_tags (person);
create index media_tags_tagged_by on public.media_tags (tagged_by);
comment on table public.media_tags is 'P5.06: who is on a picture, and the names guests typed that wait (P5.09).';
alter table public.media_tags enable row level security;
revoke all on public.media_tags from anon, authenticated;
create trigger media_tags_audit after update or delete on public.media_tags
  for each row execute function app.audit();

-- The people on a picture, first tagged first; "no_posts" when they don't want to appear.
create function app.media_people(item uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name,
           'no_posts', case when exists (
             select 1 from public.admin_answers a join public.admin_fields f on f.id = a.field and f.key = 'no_posts'
              where a.person = p.id and a.value = 'true'::jsonb) then true end))
         order by t.created_at, t.id)
    from public.media_tags t join public.profiles p on p.id = t.person
   where t.item = media_people.item and p.closed_at is null;
$$;
revoke all on function app.media_people(uuid) from public, anon, authenticated;

-- Tagging the same person twice changes nothing, and doesn't say they were already there.
create function public.tag_person(item uuid, person uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not exists (select 1 from public.media_items i where i.id = tag_person.item and app.sees_media(me, i)) then
    raise exception 'No such picture' using errcode = 'P0002';
  end if;
  if not exists (select 1 from public.profiles p where p.id = tag_person.person and p.closed_at is null) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  insert into public.media_tags (item, person, tagged_by) values (tag_person.item, tag_person.person, me)
  on conflict do nothing;
end;
$$;
comment on function public.tag_person(uuid, uuid) is 'P5.06: this person is on this picture.';
revoke all on function public.tag_person(uuid, uuid) from public, anon;
grant execute on function public.tag_person(uuid, uuid) to authenticated;

-- A guest's name for someone. At most 20 wait on one picture and 500 in all, so nobody can
-- fill the list.
create function public.tag_name(item uuid, typed text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from public.media_items i
                  where i.id = tag_name.item and app.sees_media((select auth.uid()), i)) then
    raise exception 'No such picture' using errcode = 'P0002';
  end if;
  if (select count(*) from public.media_tags t where t.item = tag_name.item and t.typed is not null) >= 20
     or (select count(*) from public.media_tags t where t.typed is not null) >= 500 then
    raise exception 'Too many names are waiting' using errcode = '54000';
  end if;
  insert into public.media_tags (item, typed) values (tag_name.item, btrim(tag_name.typed))
  on conflict do nothing;
end;
$$;
comment on function public.tag_name(uuid, text) is 'P5.06: a name a guest typed; it waits in Tags to confirm.';
revoke all on function public.tag_name(uuid, text) from public, authenticated;
grant execute on function public.tag_name(uuid, text) to anon;

create function public.untag_person(item uuid, person uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not exists (select 1 from public.media_items i join public.media_albums a on a.id = i.album
                  where i.id = untag_person.item and app.holds(me, 'pictures', true, a.workshop) and app.sees_media(me, i)) then
    raise exception 'Taking someone off needs the pictures power' using errcode = '42501';
  end if;
  delete from public.media_tags t where t.item = untag_person.item and t.person = untag_person.person;
end;
$$;
comment on function public.untag_person(uuid, uuid) is 'P5.06: they aren''t on this picture.';
revoke all on function public.untag_person(uuid, uuid) from public, anon;
grant execute on function public.untag_person(uuid, uuid) to authenticated;

-- P5.09: the names waiting, newest first, each with who it probably is: the only person one
-- of whose names is the first word typed, or the only one whose other name starts like the second.
create function public.media_names()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'pictures', true, null) then
    raise exception 'This needs the pictures power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'id', t.id, 'typed', t.typed, 'item', i.id, 'kind', i.kind, 'seconds', i.seconds,
             'album', coalesce(w.name, a.name),
             'day', coalesce((select s.day from public.workshop_sessions s where s.id = i.session), a.day,
                             (i.created_at at time zone 'Africa/Algiers')::date),
             'guess', (select case when count(*) filter (where g.both) = 1
                                     then (jsonb_agg(g.who) filter (where g.both)) -> 0
                                   when count(*) = 1 then jsonb_agg(g.who) -> 0 end
                         from (select jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name, 'username', p.username)) as who,
                                      v.words[2] is not null and exists (
                                        select 1 from unnest(string_to_array(app.plain(p.full_name), ' ')) n
                                         where n <> v.words[1] and starts_with(n, v.words[2])) as both
                                 from public.profiles p
                                where p.closed_at is null and length(v.words[1]) >= 3
                                  and v.words[1] = any (string_to_array(app.plain(p.full_name), ' '))) g)))
           order by t.created_at desc, t.id desc)
      from public.media_tags t
      join public.media_items i on i.id = t.item
      join public.media_albums a on a.id = i.album
      left join public.workshops w on w.id = a.workshop
      cross join lateral (select regexp_split_to_array(app.plain(btrim(t.typed)), '\s+') as words) v
     where t.typed is not null and app.sees_media(me, i)), '[]'::jsonb);
end;
$$;
comment on function public.media_names() is 'P5.09 Tags to confirm: the names guests typed.';
revoke all on function public.media_names() from public, anon;
grant execute on function public.media_names() to authenticated;

-- Says who a typed name is, or drops it (no person).
create function public.settle_name(name uuid, person uuid default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.media_tags;
begin
  if me is null or not app.holds(me, 'pictures', true, null) then
    raise exception 'This needs the pictures power' using errcode = '42501';
  end if;
  select x.* into t from public.media_tags x join public.media_items i on i.id = x.item
   where x.id = settle_name.name and x.typed is not null and app.sees_media(me, i) for update of x;
  if t.id is null then
    raise exception 'No such name waiting' using errcode = 'P0002';
  end if;
  if settle_name.person is null
     or exists (select 1 from public.media_tags x where x.item = t.item and x.person = settle_name.person) then
    delete from public.media_tags x where x.id = t.id;
    return;
  end if;
  if not exists (select 1 from public.profiles p where p.id = settle_name.person and p.closed_at is null) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  update public.media_tags x set person = settle_name.person, typed = null, tagged_by = me where x.id = t.id;
end;
$$;
comment on function public.settle_name(uuid, uuid) is 'P5.09: confirm who a guest meant, or drop the name.';
revoke all on function public.settle_name(uuid, uuid) from public, anon;
grant execute on function public.settle_name(uuid, uuid) to authenticated;

-- P5.05: every hidden picture this person may see, by album and session, latest first.
create function public.media_hidden()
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
    raise exception 'Hidden needs the pictures power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'album', g.album, 'name', g.name, 'n', g.n, 'items', g.items)) order by g.last desc, g.album, g.n)
      from (select i.album, coalesce(w.name, a.name) as name, s.n, max(i.created_at) as last,
                   jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', i.id, 'kind', i.kind, 'seconds', i.seconds))
                     order by i.created_at desc, i.id desc) as items
              from public.media_items i
              join public.media_albums a on a.id = i.album
              left join public.workshops w on w.id = a.workshop
              left join (select x.id, row_number() over (partition by x.workshop order by x.position, x.id) as n
                           from public.workshop_sessions x) s on s.id = i.session
             where i.hidden and app.sees_media(me, i)
             group by i.album, w.name, a.name, s.n) g), '[]'::jsonb);
end;
$$;
comment on function public.media_hidden() is 'P5.05 Hidden: the hidden pictures, by album and session.';
revoke all on function public.media_hidden() from public, anon;
grant execute on function public.media_hidden() to authenticated;

-- Any member can look for someone to tag, by name or username. A part of an email, phone or
-- student ID finds someone only with the people or pictures power; from others it has to be
-- whole, or anyone could work out a number digit by digit (vision: never expose private fields).
create or replace function public.find_people(words text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  -- Finding someone from a part of their email, phone or student ID.
  parts boolean := app.holds(me, 'people', true, null) or app.holds(me, 'pictures', true, null);
  -- "@meriem.k" is the username meriem.k.
  w text := ltrim(btrim(coalesce(words, '')), '@');
  q text := app.plain(ltrim(btrim(coalesce(words, '')), '@'));
  digits text := regexp_replace(coalesce(words, ''), '[^0-9]', '', 'g');
begin
  if me is null then
    raise exception 'This needs an account' using errcode = '42501';
  end if;
  if w ~ '^[0-9 +]*$' then
    if length(digits) < 4 then
      return '[]'::jsonb;
    end if;
  elsif length(w) < 3 then
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', x.id, 'name', x.full_name, 'username', x.username))
             order by x.rank, lower(x.full_name), x.id)
      from (
        select p.id, p.full_name, p.username,
               case when app.plain(p.full_name) like q || '%' or lower(coalesce(p.username, '')) like q || '%' then 0 else 1 end as rank
          from public.profiles p
         where p.closed_at is null
           and (position(q in app.plain(p.full_name)) > 0
             or position(q in lower(coalesce(p.username, ''))) > 0
             or (position('@' in w) > 0 and exists (
                   select 1 from auth.users u where u.id = p.id
                     and case when parts then position(lower(w) in lower(u.email)) > 0 else lower(u.email) = lower(w) end))
             or (length(digits) >= 4 and case when parts then
                   position(regexp_replace(digits, '^0', '') in coalesce(p.phone, '')) > 0
                 else length(digits) >= 9 and regexp_replace(digits, '^(213)?0?', '') = regexp_replace(coalesce(p.phone, ''), '^\+213', '') end)
             or (length(digits) >= 4 and exists (
                   select 1 from public.profile_answers a join public.profile_questions qq on qq.id = a.question
                    where a.person = p.id and qq.key = 'student_id'
                      and case when parts then position(digits in regexp_replace(a.value #>> '{}', '[^0-9]', '', 'g')) > 0
                               else digits = regexp_replace(a.value #>> '{}', '[^0-9]', '', 'g') end)))
         order by 4, lower(p.full_name), p.id
         limit 8) x), '[]'::jsonb);
end;
$$;

-- Media also counts the names waiting.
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

-- The picture and Review also say who is on it, for the pictures power.
create or replace function public.media_item(item uuid)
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
      'people', app.media_people(i.id),
      'comments', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('by', p.full_name, 'at', c.created_at, 'body', c.body))
                 order by c.created_at, c.id)
        from public.media_comments c left join public.profiles p on p.id = c.person
        where c.item = i.id), '[]'::jsonb))) else '{}'::jsonb end;
end;
$$;

create or replace function public.media_review(album uuid default null, session uuid default null)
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
               'people', app.media_people(i.id),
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
