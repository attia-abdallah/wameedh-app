-- P1.10 Manage (Figma 57:3214): on the phone's Manage tab, above the tools, the sessions of
-- the next 7 days for the workshops the reader works on, with how many applied or were
-- accepted, then the drafts and tickets waiting for them (as Workshop management has them).

create function public.manage_today()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  if me is null then
    raise exception 'Sign in first' using errcode = '42501';
  end if;
  return public.workshop_management() || jsonb_build_object(
    'today', today,
    'coming', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'workshop', x.workshop, 'name', x.name, 'slug', x.slug,
               'session', case when x.many > 1 then x.number end,
               'day', x.day, 'starts', to_char(x.starts, 'HH24:MI'), 'room', x.room,
               'open', x.open, 'tonight', x.tonight,
               'applied', x.applied, 'accepted', x.accepted))
             order by x.day, x.starts nulls last, x.name)
        from (
          select s.workshop, w.name, w.slug, s.day, s.starts,
                 coalesce(s.room, w.default_room) as room,
                 count(*) over (partition by s.workshop) as many,
                 row_number() over (partition by s.workshop order by s.position) as number,
                 app.workshop_open(w) as open,
                 w.closes = 'date' and (w.closes_at at time zone 'Africa/Algiers')::date = today as tonight,
                 (select count(*) from public.workshop_applications a
                   where a.workshop = w.id and a.status <> 'withdrawn') as applied,
                 (select count(*) from public.workshop_applications a
                   where a.workshop = w.id and a.status = 'accepted') as accepted
            from public.workshop_sessions s join public.workshops w on w.id = s.workshop
           where w.published_at is not null and s.day is not null and app.works_on(me, w.id)
        ) x
       where x.day between today and today + 7), '[]'::jsonb));
end;
$$;
comment on function public.manage_today() is 'P1.10: the coming week''s sessions of the workshops I work on, and what waits for me.';
revoke all on function public.manage_today() from public, anon;
grant execute on function public.manage_today() to authenticated;
