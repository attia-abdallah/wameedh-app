-- P1.03 Workshop page (Figma 55:3008 PC, 55:1796 phone, its states 55:1890 to 55:2908,
-- 74:7383, 138:104035 to 138:104469): a published workshop as its audience sees it, by its
-- web address's end (wameedh.tech/w/<slug>) or its id; visitors without an account too
-- when anyone may see it.
-- * Not published, or not for this reader: P0002, the app's "This workshop isn't here
--   anymore" (W-404), so a link never says that something hidden exists.
-- * `status`: open, tonight (closes today), members or chosen (the reader can see but not
--   apply), closed (applications closed), past (its last day is gone).
-- * Seats show only when the organisers show them (`seats_public`); seats left join with
--   applications (P1.04, P1.05). Instructors join with their part (P1.26).

create function public.workshop_page(workshop text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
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
    'closes', w.closes,
    'closes_at', to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'closes_hours', w.closes_hours,
    'closed_on', to_char(coalesce(w.closed_by_hand_at, case when w.closes = 'date' then w.closes_at end)
                         at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'first_day', first_day,
    'last_day', last_day,
    'today', today,
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'day', s.day, 'ends_day', s.ends_day, 'starts', to_char(s.starts, 'HH24:MI'),
        'title', s.title, 'room', s.room)) order by s.position)
      from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'status', case
      when last_day is not null and last_day < today then 'past'
      when not app.workshop_open(w) then 'closed'
      when me is not null and not (case when w.audience is null then true
                                        else app.audience_can(me, w.audience, true) end) then
        case when w.audience -> 'apply' ->> 'mode' = 'members' then 'members' else 'chosen' end
      when w.closes = 'date' and (w.closes_at at time zone 'Africa/Algiers')::date = today then 'tonight'
      else 'open' end));
end;
$$;
comment on function public.workshop_page(text) is 'P1.03: a published workshop as its audience sees it.';
grant execute on function public.workshop_page(text) to anon, authenticated;
