-- P1.06 My tickets and P1.07 Ticket (Figma 56:2656, 377:103089): the workshops the reader
-- was accepted to, once the organisers sent the answer, with every session. The app sorts
-- them into upcoming and past by the day on the device, so the list stays right offline.
-- One code per person (R21): the ticket shows the member card's.

create function public.my_tickets()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Signed in only' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object(
      'workshop', w.id,
      'name', w.name,
      'sessions', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'n', s.n, 'day', s.day, 'ends_day', s.ends_day,
          'starts', to_char(s.starts, 'HH24:MI'),
          'room', coalesce(s.room, w.default_room))) order by s.n)
        from (select x.*, row_number() over (order by x.position) as n
                from public.workshop_sessions x where x.workshop = w.id) s), '[]'::jsonb))
      order by w.name, w.id)
    from public.workshop_applications a
    join public.workshops w on w.id = a.workshop
    where a.person = me and a.status = 'accepted' and a.answered_at is not null
      and w.published_at is not null), '[]'::jsonb);
end;
$$;
comment on function public.my_tickets() is 'P1.06: the reader''s tickets, a workshop at a time.';
revoke all on function public.my_tickets() from public, anon;
grant execute on function public.my_tickets() to authenticated;
