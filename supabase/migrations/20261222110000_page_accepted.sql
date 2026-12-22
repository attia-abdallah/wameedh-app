-- P1.03 Workshop page, accepted (Figma 55:2373): once the organisers sent the answer, the
-- page says "You're in" and opens the ticket; before that it still reads as applied.

create or replace function public.workshop_page(workshop text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  mine public.workshop_applications;
  today date := (now() at time zone 'Africa/Algiers')::date;
  last_day date;
  first_day date;
begin
  select * into w from public.workshops x
   where x.published_at is not null
     and (x.slug = workshop_page.workshop or x.id::text = workshop_page.workshop);
  if not found or not (case when w.audience is null then me is not null
                            else app.audience_can(me, w.audience, false) end) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  select * into mine from public.workshop_applications a
   where a.workshop = w.id and a.person = me and a.status <> 'withdrawn';
  select min(s.day), max(coalesce(s.ends_day, s.day)) into first_day, last_day
    from public.workshop_sessions s where s.workshop = w.id;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id,
    'name', w.name,
    'slug', w.slug,
    'summary', w.summary,
    'description', w.description,
    'room', w.default_room,
    'seats', case when w.seats_public then w.seats end,
    'waiting', case when w.seats_public then (
      select count(*) from public.workshop_applications a where a.workshop = w.id and a.status = 'waiting') end,
    'closes', w.closes,
    'closes_at', to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'closes_hours', w.closes_hours,
    'closed_on', to_char(coalesce(w.closed_by_hand_at, case when w.closes = 'date' then w.closes_at end)
                         at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'first_day', first_day,
    'last_day', last_day,
    'today', today,
    -- An acceptance or a decline shows only once the organisers send the answers (P2).
    'applied', case when mine.id is not null then case
      when mine.status = 'waiting' then 'waiting'
      when mine.status = 'accepted' and mine.answered_at is not null then 'accepted'
      else 'sent' end end,
    'applied_on', to_char(mine.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'day', s.day, 'ends_day', s.ends_day, 'starts', to_char(s.starts, 'HH24:MI'),
        'title', s.title, 'room', s.room)) order by s.position)
      from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'status', case
      when last_day is not null and last_day < today then 'past'
      when mine.id is null and me is not null and w.audience is not null
           and not app.audience_can(me, w.audience, true) and (app.workshop_open(w) or app.workshop_full(w)) then
        case when w.audience -> 'apply' ->> 'mode' = 'members' then 'members' else 'chosen' end
      when w.closed_by_hand_at is null and app.workshop_full(w) then 'full'
      when not app.workshop_open(w) then 'closed'
      when w.closes = 'date' and (w.closes_at at time zone 'Africa/Algiers')::date = today then 'tonight'
      else 'open' end));
end;
$$;
