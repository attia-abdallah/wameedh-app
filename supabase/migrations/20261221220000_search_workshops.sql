-- P1.02 Search (Figma 53:1995, 453:93698): the published workshops the reader can see that
-- hold every word typed, in their name, summary, session titles or rooms; accents and
-- capitals don't matter. Filters: when (this week from Saturday, this month, past) and open
-- to apply. Those to come first, then the past ones, latest first. Topics and instructors
-- join when workshops carry them.

create function app.plain(words text)
returns text
language sql
immutable
set search_path = ''
as $$
  select translate(lower(coalesce(words, '')), 'àáâäãçèéêëìíîïñòóôöùúûüÿ', 'aaaaaceeeeiiiinoooouuuuy');
$$;
revoke all on function app.plain(text) from public, anon, authenticated;

create function public.search_workshops(words text default '', moment text default '', open_only boolean default false)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  today date := (now() at time zone 'Africa/Algiers')::date;
  parts text[] := array_remove(regexp_split_to_array(btrim(app.plain(left(search_workshops.words, 100))), '\s+'), '');
  from_day date;
  to_day date;
begin
  if coalesce(moment, '') not in ('', 'week', 'month', 'past') then
    raise exception 'Not a filter' using errcode = '22023';
  end if;
  if moment = 'week' then
    from_day := today - ((extract(dow from today)::int + 1) % 7);
    to_day := from_day + 6;
  elsif moment = 'month' then
    from_day := date_trunc('month', today)::date;
    to_day := (from_day + interval '1 month - 1 day')::date;
  end if;
  return coalesce((
    with seen as (
      select w.id, w.name, w.slug, w.default_room, d.first, d.last,
             coalesce(d.last < today, false) as past,
             case
               when a.status in ('accepted', 'declined') and a.answered_at is null then 'applied'
               when a.status = 'sent' then 'applied'
               when a.status = 'waiting' then 'waiting'
               when a.status = 'accepted' then 'in'
               when a.status = 'declined' then null
               when not app.workshop_open(w) then 'closed'
               when me is not null and w.audience is not null and not app.audience_can(me, w.audience, true) then
                 case when w.audience -> 'apply' ->> 'mode' = 'members' then 'members' else 'chosen' end
               when w.closes = 'date' and (w.closes_at at time zone 'Africa/Algiers')::date = today then 'tonight'
               else 'open' end as status
        from public.workshops w
        left join public.workshop_applications a on a.workshop = w.id and a.person = me
        cross join lateral (
          select min(s.day) as first, max(coalesce(s.ends_day, s.day)) as last,
                 string_agg(concat_ws(' ', s.title, s.room), ' ') as said,
                 bool_or(s.day <= to_day and coalesce(s.ends_day, s.day) >= from_day) as during
            from public.workshop_sessions s where s.workshop = w.id) d
       where w.published_at is not null
         and (case when w.audience is null then me is not null
                   else app.audience_can(me, w.audience, false) end)
         and (from_day is null or d.during)
         and not exists (
           select 1 from unnest(parts) q
            where position(q in app.plain(concat_ws(' ', w.name, w.summary, w.default_room, d.said))) = 0)
    ), kept as (
      select * from seen k
       where (moment is distinct from 'past' or k.past)
         and (not coalesce(open_only, false) or (not k.past and k.status in ('open', 'tonight')))
       order by k.past, case when not k.past then k.first end nulls last, k.last desc, k.name, k.id
       limit 50
    )
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'id', k.id, 'name', k.name, 'slug', k.slug, 'first', k.first, 'last', k.last,
             'room', k.default_room, 'past', k.past, 'status', k.status))
           order by k.past, case when not k.past then k.first end nulls last, k.last desc, k.name, k.id)
      from kept k), '[]'::jsonb);
end;
$$;
comment on function public.search_workshops(text, text, boolean) is 'P1.02: the published workshops the reader can see that match.';
revoke all on function public.search_workshops(text, text, boolean) from public;
grant execute on function public.search_workshops(text, text, boolean) to anon, authenticated;
