-- P2.01, a published workshop in Workshop management: its next session, and its
-- applications for whoever may see them. Each tool's row comes with its own feature.
-- Errors: P0002 (gone, or not published), 42501 (nothing to do in this workshop).
create function public.workshop_manage(workshop uuid)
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
begin
  select * into w from public.workshops x where x.id = workshop_manage.workshop and x.published_at is not null;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.works_on(me, w.id) then
    raise exception 'Managing needs a power in this workshop' using errcode = '42501';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'seats', w.seats, 'today', today,
    'next', (select jsonb_build_object('n', s.n, 'day', s.day, 'starts', to_char(s.starts, 'HH24:MI'), 'room', s.room)
               from (select x.*, row_number() over (order by x.position) as n
                       from public.workshop_sessions x where x.workshop = w.id) s
              where coalesce(s.ends_day, s.day) >= today
              order by s.day, s.starts nulls first, s.n limit 1),
    'last', app.last_day(w.id),
    'applications', case when app.holds(me, 'workshops', false, w.id) or w.created_by = me then (
      select jsonb_build_object('all', count(*),
               'accepted', count(*) filter (where a.status = 'accepted'),
               'waiting', count(*) filter (where a.status = 'waiting'),
               -- Decided, and not told yet (P2.19).
               'to_send', count(*) filter (where a.decided_at is not null and a.answered_at is null))
        from public.workshop_applications a where a.workshop = w.id and a.status <> 'withdrawn') end));
end;
$$;
comment on function public.workshop_manage(uuid) is 'P2.01: what a person manages in a published workshop.';
revoke all on function public.workshop_manage(uuid) from public, anon;
grant execute on function public.workshop_manage(uuid) to authenticated;
