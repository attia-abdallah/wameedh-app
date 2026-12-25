-- P2.17 (R97): a workshop's activity, its part of the audit log, for who sees its
-- applications. What changes in a published workshop and its sessions is written too.

create index audit_log_workshop on app.audit_log ((coalesce(coalesce(new, old) ->> 'workshop', coalesce(new, old) ->> 'event')), at desc);

-- Only what changed, by the name the page gives it; a draft's changes aren't kept.
create function app.audit_workshop()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  kind text;
  parts text[];
begin
  if new.published_at is null then
    return null;
  end if;
  if old.published_at is null then
    kind := 'published';
  elsif old.archived is distinct from new.archived then
    kind := case when new.archived then 'archived' else 'unarchived' end;
  else
    parts := array_remove(array[
      case when old.name is distinct from new.name then 'name' end,
      case when (old.summary, old.description) is distinct from (new.summary, new.description) then 'words' end,
      case when (old.cover, old.artwork) is distinct from (new.cover, new.artwork) then 'picture' end,
      case when old.audience is distinct from new.audience then 'audience' end,
      case when old.default_room is distinct from new.default_room then 'room' end,
      case when (old.seats, old.seats_public) is distinct from (new.seats, new.seats_public) then 'seats' end,
      case when (old.closes, old.closes_at, old.closes_hours, old.closed_by_hand_at)
                is distinct from (new.closes, new.closes_at, new.closes_hours, new.closed_by_hand_at) then 'closing' end,
      case when (old.remind_day, old.remind_hour) is distinct from (new.remind_day, new.remind_hour) then 'reminders' end], null);
    if cardinality(parts) = 0 then
      return null;
    end if;
    kind := 'changed';
  end if;
  insert into app.audit_log (actor, action, subject, row_id, new)
  values (me, 'update', 'workshops', new.id::text,
          jsonb_strip_nulls(jsonb_build_object('workshop', new.id, 'kind', kind, 'parts', to_jsonb(parts))));
  return null;
end;
$$;
revoke all on function app.audit_workshop() from public, anon, authenticated;
create trigger workshops_activity after update on public.workshops
  for each row execute function app.audit_workshop();

create function app.audit_session()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  s public.workshop_sessions := case when tg_op = 'DELETE' then old else new end;
  timed boolean := false;
  roomed boolean := false;
begin
  if not exists (select 1 from public.workshops w where w.id = s.workshop and w.published_at is not null) then
    return null;
  end if;
  if tg_op = 'UPDATE' then
    timed := (old.day, old.ends_day, old.starts, old.ends) is distinct from (new.day, new.ends_day, new.starts, new.ends);
    roomed := old.room is distinct from new.room;
    -- Only its place in the list: another session was added or removed.
    if not timed and not roomed and (old.title, old.prepare) is not distinct from (new.title, new.prepare) then
      return null;
    end if;
  end if;
  insert into app.audit_log (actor, action, subject, row_id, new)
  values (me, lower(tg_op), 'workshop_sessions', s.id::text, jsonb_strip_nulls(jsonb_build_object(
    'workshop', s.workshop, 'n', s.position,
    'day', case when timed then s.day end,
    'starts', case when timed then to_char(s.starts, 'HH24:MI') end,
    'room', case when roomed then s.room end)));
  return null;
end;
$$;
revoke all on function app.audit_session() from public, anon, authenticated;
create trigger workshop_sessions_activity after insert or update or delete on public.workshop_sessions
  for each row execute function app.audit_session();

-- Newest first, 50 at a time. What one person did in one go is one line; checking in people
-- and editing the page are one line a day.
create function public.workshop_activity(workshop uuid, before timestamptz default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
begin
  select * into w from public.workshops x where x.id = workshop_activity.workshop and x.published_at is not null;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if me is null or not (app.holds(me, 'workshops', false, w.id) or coalesce(w.created_by = me, false)) then
    raise exception 'The activity needs the workshops power' using errcode = '42501';
  end if;
  return (
    with raw as (
      select l.id, l.at, l.actor, l.person, l.row_id, coalesce(l.new, l.old) as v, k.kind,
             (l.at at time zone 'Africa/Algiers')::date as on_day
        from app.audit_log l
        cross join lateral (select case
          when l.subject = 'workshops' then l.new ->> 'kind'
          when l.subject = 'workshop_sessions' and l.action = 'insert' then 'session_added'
          when l.subject = 'workshop_sessions' and l.action = 'delete' then 'session_removed'
          when l.subject = 'workshop_sessions' and l.new ?| array['day', 'starts', 'room'] then 'session_moved'
          when l.subject = 'workshop_sessions' then 'session_changed'
          when l.subject = 'workshop_applications' and l.new ? 'told' then 'results_sent'
          when l.subject = 'workshop_applications' and l.new ? 'added' then 'applicant_added'
          when l.subject = 'workshop_applications' and l.new ->> 'status' in ('accepted', 'waiting', 'declined') then l.new ->> 'status'
          when l.subject = 'workshop_attendance' and l.action = 'delete' then 'unmarked'
          when l.subject = 'workshop_attendance' then l.new ->> 'status'
          when l.subject = 'workshop_messages' then 'message'
          when l.subject = 'session_reminders' then 'reminder'
          when l.subject = 'people_emails' then 'email'
          when l.subject = 'workshop_certificate_designs' then 'design'
          when l.subject = 'workshop_team' and l.action = 'insert' then 'team_added'
          when l.subject = 'workshop_team' and l.action = 'delete' then 'team_removed'
          when l.subject = 'workshop_team' and l.old -> 'lead' is distinct from l.new -> 'lead' then
            case when (l.new ->> 'lead')::boolean then 'team_leads' else 'team_led' end
          when l.subject = 'workshop_team' then 'team_changed'
          when l.subject = 'person_powers' then 'team_powers' end as kind) k
       where coalesce(coalesce(l.new, l.old) ->> 'workshop', coalesce(l.new, l.old) ->> 'event') = w.id::text
         and k.kind is not null
    ), told as (
      -- Someone added to the team with powers, or taken off with them, is one line.
      select r.* from raw r
       where r.kind <> 'team_powers'
          or not exists (select 1 from raw t where t.at = r.at and t.person = r.person
                            and t.kind in ('team_added', 'team_removed', 'team_leads', 'team_led', 'team_changed'))
    ), one as (
      select max(t.id) as id, max(t.at) as at, t.actor, t.kind,
             count(distinct t.person) as people, (array_agg(t.person))[1] as person,
             (array_agg(t.v order by t.id desc))[1] as v, (array_agg(t.row_id))[1] as row_id,
             array_agg(distinct p.part) filter (where p.part is not null) as parts
        from told t
        left join lateral jsonb_array_elements_text(t.v -> 'parts') as p (part) on true
       group by t.actor, t.kind,
                case when t.kind in ('present', 'absent', 'justified', 'unmarked', 'changed') then t.on_day::text else t.at::text end,
                case when t.kind in ('present', 'absent', 'justified', 'unmarked') or t.kind like 'session%' then t.row_id
                     when t.kind like 'team%' then t.person::text end
    ), page as (
      select o.* from one o
       where workshop_activity.before is null or o.at < workshop_activity.before
       order by o.at desc, o.id desc limit 50
    )
    select jsonb_strip_nulls(jsonb_build_object(
      'id', w.id, 'name', w.name, 'today', (now() at time zone 'Africa/Algiers')::date,
      -- Where the next ones start.
      'next', (select min(p.at) from page p having exists (select 1 from one o where o.at < min(p.at))),
      'entries', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                 'id', p.id, 'kind', p.kind,
                 'at', to_char(p.at at time zone 'Africa/Algiers', 'YYYY-MM-DD HH24:MI'),
                 'by', (select a.full_name from public.profiles a where a.id = p.actor),
                 'person', case when p.people = 1 then (select a.full_name from public.profiles a where a.id = p.person) end,
                 'people', case when p.kind in ('message', 'reminder', 'email') then (p.v ->> 'reached')::int else nullif(p.people, 0) end,
                 'n', coalesce((p.v ->> 'n')::int, case when p.kind in ('present', 'absent', 'justified', 'unmarked', 'reminder') then (
                        select s.position from public.workshop_sessions s where s.id = p.row_id::uuid) end),
                 'day', p.v ->> 'day', 'starts', p.v ->> 'starts', 'room', p.v ->> 'room',
                 'parts', to_jsonb(p.parts))) order by p.at desc, p.id desc)
          from page p), '[]'::jsonb))));
end;
$$;
comment on function public.workshop_activity(uuid, timestamptz) is 'P2.17: what was done in a workshop and by whom, from the audit log, newest first.';
revoke all on function public.workshop_activity(uuid, timestamptz) from public, anon;
grant execute on function public.workshop_activity(uuid, timestamptz) to authenticated;

-- Manage says whether the person sees it.
do $change$
declare
  body text := pg_get_functiondef('public.workshop_manage(uuid)'::regprocedure);
  changed text := replace(body, '''edits'', app.edits_workshop(me, w.id),',
    '''edits'', app.edits_workshop(me, w.id),
    ''activity'', app.holds(me, ''workshops'', false, w.id) or coalesce(w.created_by = me, false),');
begin
  if changed = body then
    raise exception 'workshop_manage has changed';
  end if;
  execute changed;
end;
$change$;
