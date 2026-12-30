-- P7.10 (294:41826): under the free time, "Embedded Systems at the club at 18:00". My own
-- week says my sessions at the club: accepted, the answer sent, at my group's own time.
do $do$
declare
  was text := replace(pg_get_functiondef('public.schedule_week(date, uuid)'::regprocedure), E'\r', '');
  now_is text;
begin
  now_is := replace(was, '''pieces'', coalesce((', replace('''club'', case when mine then (
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(''day'', c.day - week, ''from'', to_char(c.starts, ''HH24:MI''),
               ''to'', to_char(c.ends, ''HH24:MI''), ''name'', c.name, ''room'', c.room)) order by c.day, c.starts, c.name)
        from (select w.name, coalesce(t.day, s.day) as day, coalesce(t.starts, s.starts) as starts, coalesce(t.ends, s.ends) as ends,
                     coalesce(t.room, g.room, s.room, w.default_room) as room
                from public.workshop_applications a
                join public.workshops w on w.id = a.workshop and w.published_at is not null
                join public.workshop_sessions s on s.workshop = w.id
                left join public.workshop_places l on l.application = a.id
                left join public.workshop_groups g on g.id = l.grp
                left join public.workshop_group_times t on t.grp = g.id and t.session = s.id
               where a.person = me and a.status = ''accepted'' and a.answered_at is not null) c
       where c.day between week and week + 6 and c.starts is not null) end,
    ''pieces'', coalesce((', E'\r', ''));
  if now_is = was then
    raise exception 'schedule_week has changed';
  end if;
  execute now_is;
end;
$do$;
