-- P1.01 Workshops (Figma 73:27439 PC, 73:26936 phone, 73:27025 visitor, 73:27139 a day
-- with nothing): the week's sessions of the published workshops the reader can see, for
-- members and for visitors without an account. The week starts on Saturday (R98).
-- * Each session: its workshop, its number when the workshop has several, the day, the
--   start, the room (the session's, else the workshop's), and where applying stands for
--   the reader: open, closes tonight, members (or chosen people) only, closed.
-- * "You're in" joins when applications exist (P1.04, P1.05).
-- * `next`: the first session after the week, for "Next: Tue 8, Embedded Systems at 14:00".

-- Whether applications are still open (seats filling joins with applications).
create function app.workshop_open(w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case w.closes
    when 'date' then now() < w.closes_at
    when 'by_hand' then w.closed_by_hand_at is null
    when 'before_first' then coalesce(now() < (
      select min((s.day + coalesce(s.starts, '00:00')) at time zone 'Africa/Algiers')
        - make_interval(hours => w.closes_hours)
      from public.workshop_sessions s where s.workshop = w.id and s.day is not null), true)
    when 'last' then coalesce(now() < (
      select max((s.day + coalesce(s.starts, '00:00')) at time zone 'Africa/Algiers')
      from public.workshop_sessions s where s.workshop = w.id and s.day is not null), true)
    else w.closed_by_hand_at is null end;
$$;
revoke all on function app.workshop_open(public.workshops) from public, anon, authenticated;

create function public.workshops_week(around date)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  first date := around - ((extract(dow from around)::int + 1) % 7);
  today date := (now() at time zone 'Africa/Algiers')::date;
  items jsonb;
  next jsonb;
begin
  with seen as (
    select w.* from public.workshops w
     where w.published_at is not null
       and (case when w.audience is null then me is not null
                 else app.audience_can(me, w.audience, false) end)
  ), sessions as (
    select s.*, w.name, w.slug, w.default_room, w.audience, w.closes, w.closes_at,
           count(*) over (partition by s.workshop) as many,
           row_number() over (partition by s.workshop order by s.position) as number,
           app.workshop_open(w) as open,
           -- A visitor sees "open to apply": applying asks them to sign in first.
           (me is null or case when w.audience is null then true
                               else app.audience_can(me, w.audience, true) end) as may_apply
      from public.workshop_sessions s join seen w on w.id = s.workshop
     where s.day is not null
  )
  select coalesce(jsonb_agg(jsonb_build_object(
           'workshop', x.workshop, 'name', x.name, 'slug', x.slug,
           'session', case when x.many > 1 then x.number end,
           'title', x.title, 'day', x.day, 'starts', to_char(x.starts, 'HH24:MI'),
           'room', coalesce(x.room, x.default_room),
           'status', case
             when not x.open then 'closed'
             when not x.may_apply then
               case when x.audience -> 'apply' ->> 'mode' = 'members' then 'members' else 'chosen' end
             when x.closes = 'date' and (x.closes_at at time zone 'Africa/Algiers')::date = today then 'tonight'
             else 'open' end)
         order by x.day, x.starts nulls last, x.name), '[]'::jsonb)
    into items
    from sessions x where x.day >= first and x.day < first + 7;
  select jsonb_build_object('name', w.name, 'day', s.day, 'starts', to_char(s.starts, 'HH24:MI'))
    into next
    from public.workshop_sessions s join public.workshops w on w.id = s.workshop
   where w.published_at is not null and s.day >= first + 7
     and (case when w.audience is null then me is not null
               else app.audience_can(me, w.audience, false) end)
   order by s.day, s.starts nulls last
   limit 1;
  return jsonb_strip_nulls(jsonb_build_object('first', first, 'today', today, 'items', items, 'next', next));
end;
$$;
comment on function public.workshops_week(date) is 'P1.01: the week (from Saturday) of published sessions the reader can see.';
grant execute on function public.workshops_week(date) to anon, authenticated;
