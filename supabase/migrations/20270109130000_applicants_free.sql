-- P2.02 (Figma 78:508, "Free on Tue 8 Dec, 14:00"): whether each applicant is free at the
-- sessions still to come, from the timetables and their own times. For reviewers who may see
-- when people are free (the schedules power) only: the others read nothing about it, and
-- nobody reads the subject here. Somebody without a timetable: nothing said.

create function app.applicants_free(w uuid, viewer uuid)
returns table (person uuid, free jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  with coming as (
    select s.position, s.day, s.starts,
           -- No end written: two hours, as most sessions last.
           coalesce(s.ends, case when s.starts < time '22:00' then s.starts + interval '2 hours' else time '23:59' end) as ends
      from public.workshop_sessions s
     where s.workshop = applicants_free.w and s.starts is not null
       and s.day >= (now() at time zone 'Africa/Algiers')::date),
  everybody as (
    select array_agg(a.person) as people from public.workshop_applications a
     where a.workshop = applicants_free.w and a.status <> 'withdrawn')
  select b.person, jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'day', to_char(c.day, 'YYYY-MM-DD'), 'starts', to_char(c.starts, 'HH24:MI'),
           'busy', nullif(b.state, 'free'), 'until', to_char(b.until, 'HH24:MI'))) order by c.position)
    from everybody e cross join coming c
    cross join lateral app.busy_at(e.people, c.day, c.starts, c.ends) b
   where coalesce(app.holds(applicants_free.viewer, 'schedules', false, null), false) and b.state <> 'unknown'
   group by b.person;
$$;
comment on function app.applicants_free(uuid, uuid) is 'P2.02: when each applicant is busy at a workshop''s coming sessions, for who may see availability.';
revoke all on function app.applicants_free(uuid, uuid) from public, anon, authenticated;

do $change$
declare
  body text := pg_get_functiondef('public.workshop_applications_list(uuid)'::regprocedure);
  changed text;
begin
  changed := replace(replace(body, 'with info as (', 'with times as materialized (select * from app.applicants_free(w.id, me)), info as ('),
    '''before'', (', '''free'', (select f.free from times f where f.person = a.person),
          ''before'', (');
  if changed not like '%times as materialized%' or changed not like '%from times f%' then
    raise exception 'workshop_applications_list has changed';
  end if;
  execute changed;
end;
$change$;
