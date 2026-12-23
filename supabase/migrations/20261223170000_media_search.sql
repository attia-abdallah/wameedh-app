-- P5.13 Search pictures (190:30284, R61): albums, sessions, days and people, all of them or
-- any of them. Searching by person is a power of its own, the app admin's until they give it
-- (R91).

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('search_by_person', 51, false, 'media',
    '{"en": "Search pictures by person", "fr": "Rechercher des photos par personne", "ar": "البحث عن الصور حسب الشخص"}',
    '{"en": "Type a name and see every picture that person is in.", "fr": "Taper un nom et voir toutes les photos où cette personne apparaît.", "ar": "كتابة اسم ورؤية كل الصور التي يظهر فيها صاحبه."}');

-- The day of a picture: its session's, or its album's, or the day it was added.
create function app.media_day(item public.media_items)
returns date
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(
    (select s.day from public.workshop_sessions s where s.id = item.session),
    (select a.day from public.media_albums a where a.id = item.album),
    (item.created_at at time zone 'Africa/Algiers')::date);
$$;
revoke all on function app.media_day(public.media_items) from public, anon, authenticated;

-- What can be searched besides people: only what has pictures this person sees. The app
-- matches what is typed against these itself, so dates work in the reader's language.
create function public.media_places()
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
    raise exception 'Searching pictures needs the pictures power' using errcode = '42501';
  end if;
  return (
    with seen as materialized (
      select i.album, i.session, i.kind, app.media_day(i) as day
        from public.media_items i where not i.hidden and app.sees_media(me, i)
    ), numbered as (
      select s.id, s.day, s.workshop, row_number() over (partition by s.workshop order by s.position, s.id) as n
        from public.workshop_sessions s
    )
    select jsonb_build_object(
      'albums', coalesce((
        select jsonb_agg(jsonb_build_object('id', x.id, 'kind', x.kind, 'name', x.name, 'day', x.day) order by x.day desc, x.id desc)
          from (select a.id, a.kind, coalesce(w.name, a.name) as name,
                       coalesce((select min(s.day) from public.workshop_sessions s where s.workshop = a.workshop), a.day,
                                (a.created_at at time zone 'Africa/Algiers')::date) as day
                  from public.media_albums a left join public.workshops w on w.id = a.workshop
                 where exists (select 1 from seen where seen.album = a.id)) x), '[]'::jsonb),
      'sessions', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', n.id, 'name', w.name, 'n', n.n, 'day', n.day)) order by w.name, n.n)
          from numbered n join public.workshops w on w.id = n.workshop
         where exists (select 1 from seen where seen.session = n.id)), '[]'::jsonb),
      'days', coalesce((
        select jsonb_agg(jsonb_build_object('day', d.day, 'pictures', d.pictures, 'videos', d.videos) order by d.day desc)
          from (select day, count(*) filter (where kind = 'picture') as pictures, count(*) filter (where kind = 'video') as videos
                  from seen group by day) d), '[]'::jsonb)));
end;
$$;
comment on function public.media_places() is 'P5.13: the albums, sessions and days a search can be about.';
revoke all on function public.media_places() from public, anon;
grant execute on function public.media_places() to authenticated;

-- The pictures that match every term, or at least one; newest first. Hidden ones stay in Hidden.
create function public.media_search(terms jsonb, every boolean default true)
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
    raise exception 'Searching pictures needs the pictures power' using errcode = '42501';
  end if;
  if jsonb_typeof(terms) is distinct from 'array' or jsonb_array_length(terms) not between 1 and 20
     or exists (select 1 from jsonb_array_elements(terms) x
                 where coalesce(x ->> 'kind', '') not in ('album', 'session', 'day', 'person') or x ->> 'id' is null) then
    raise exception 'These aren''t search terms' using errcode = '22023';
  end if;
  if exists (select 1 from jsonb_array_elements(terms) x where x ->> 'kind' = 'person')
     and not app.holds(me, 'search_by_person', false, null) then
    raise exception 'Searching by person needs its own power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', i.id, 'kind', i.kind, 'seconds', i.seconds))
             order by i.created_at desc, i.id desc)
      from public.media_items i
      cross join lateral (
        select bool_and(x.hit) as all_of, bool_or(x.hit) as any_of
          from (select coalesce(case t ->> 'kind'
                         when 'album' then i.album = (t ->> 'id')::uuid
                         when 'session' then i.session = (t ->> 'id')::uuid
                         when 'day' then app.media_day(i) = (t ->> 'id')::date
                         else exists (select 1 from public.media_tags g where g.item = i.id and g.person = (t ->> 'id')::uuid)
                       end, false) as hit
                  from jsonb_array_elements(terms) t) x) m
     where not i.hidden and case when every then m.all_of else m.any_of end and app.sees_media(me, i)), '[]'::jsonb);
end;
$$;
comment on function public.media_search(jsonb, boolean) is 'P5.13: the pictures of these albums, sessions, days and people.';
revoke all on function public.media_search(jsonb, boolean) from public, anon;
grant execute on function public.media_search(jsonb, boolean) to authenticated;
