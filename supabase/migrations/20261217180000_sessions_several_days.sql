-- A session can last several days (abdallah, 17 Dec: "an event that will start from date to
-- date shows like in Google Calendar"), and the Workshops timetable gains a month (Figma
-- 827:336 PC, 828:433 phone; the week with a bar over several days 826:405, 828:631; the
-- session editor's Last day 829:515).
-- * `ends_day`: the session's last day, after `day`; null for one day. Its start time is on
--   the first day and its end time on the last, so the end may be before the start.
-- * `app.workshop_items(from, to)`: what the week and the month show, sessions that overlap
--   the days asked; `workshops_week` uses it, and `workshops_month` shows the weeks (from
--   Saturday) that hold a month's days.

alter table public.workshop_sessions add column ends_day date;
alter table public.workshop_sessions drop constraint workshop_sessions_check;
alter table public.workshop_sessions add constraint workshop_sessions_check
  check (ends_day is null or (day is not null and ends_day > day)),
  add constraint workshop_sessions_times
  check (starts is null or ends is null or ends_day is not null or ends > starts);

create or replace function public.save_workshop_sessions(workshop uuid, default_room text, sessions jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  s jsonb;
  i int := 0;
  keep uuid[] := '{}';
  sid uuid;
  last date;
begin
  perform app.must_edit_workshop(save_workshop_sessions.workshop);
  update public.workshops w set default_room = nullif(btrim(save_workshop_sessions.default_room), ''), updated_at = now()
   where w.id = save_workshop_sessions.workshop;
  for s in select value from jsonb_array_elements(coalesce(sessions, '[]'::jsonb)) loop
    i := i + 1;
    -- A last day on or before the first means one day.
    last := nullif(s ->> 'ends_day', '')::date;
    if last is not null and (nullif(s ->> 'day', '') is null or last <= (s ->> 'day')::date) then
      last := null;
    end if;
    if last is null and nullif(s ->> 'starts', '') is not null and nullif(s ->> 'ends', '') is not null
       and (s ->> 'ends')::time <= (s ->> 'starts')::time then
      raise exception 'A session ends after it starts' using errcode = '22007';
    end if;
    sid := nullif(s ->> 'id', '')::uuid;
    if sid is not null and exists (select 1 from public.workshop_sessions x
                                   where x.id = sid and x.workshop = save_workshop_sessions.workshop) then
      update public.workshop_sessions x set
        position = i,
        title = nullif(btrim(s ->> 'title'), ''),
        day = nullif(s ->> 'day', '')::date,
        ends_day = last,
        starts = nullif(s ->> 'starts', '')::time,
        ends = nullif(s ->> 'ends', '')::time,
        room = nullif(btrim(s ->> 'room'), ''),
        prepare = nullif(btrim(s ->> 'prepare'), '')
      where x.id = sid;
    else
      insert into public.workshop_sessions (workshop, position, title, day, ends_day, starts, ends, room, prepare)
      values (save_workshop_sessions.workshop, i, nullif(btrim(s ->> 'title'), ''), nullif(s ->> 'day', '')::date, last,
              nullif(s ->> 'starts', '')::time, nullif(s ->> 'ends', '')::time,
              nullif(btrim(s ->> 'room'), ''), nullif(btrim(s ->> 'prepare'), ''))
      returning id into sid;
    end if;
    keep := keep || sid;
  end loop;
  delete from public.workshop_sessions x
   where x.workshop = save_workshop_sessions.workshop and not (x.id = any (keep));
end;
$$;

create or replace function public.workshop_editor(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  n_sessions int;
  n_questions int;
begin
  select * into w from public.workshops x where x.id = workshop_editor.workshop;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.works_on(me, w.id) then
    raise exception 'This draft is for the workshops power' using errcode = '42501';
  end if;
  select count(*) into n_sessions from public.workshop_sessions s where s.workshop = w.id;
  select count(*) into n_questions from public.workshop_questions q where q.workshop = w.id;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id,
    'name', w.name,
    'summary', w.summary,
    'description', w.description,
    'cover', w.cover is not null,
    'artwork', w.artwork is not null,
    'audience', w.audience,
    'default_room', w.default_room,
    'seats', w.seats,
    'seats_public', w.seats_public,
    'closes', w.closes,
    'closes_at', to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'closes_hours', w.closes_hours,
    'published', w.published_at is not null,
    'can_edit', app.edits_workshop(me, w.id),
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', s.id, 'title', s.title, 'day', s.day, 'ends_day', s.ends_day, 'starts', to_char(s.starts, 'HH24:MI'),
        'ends', to_char(s.ends, 'HH24:MI'), 'room', s.room, 'prepare', s.prepare)) order by s.position)
      from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'groups', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', g.id, 'name', g.name, 'seats', g.seats, 'room', g.room,
        'times', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                    'session', t.session, 'day', t.day, 'starts', to_char(t.starts, 'HH24:MI'),
                    'ends', to_char(t.ends, 'HH24:MI'), 'room', t.room)))
                  from public.workshop_group_times t where t.grp = g.id))) order by g.position)
      from public.workshop_groups g where g.workshop = w.id), '[]'::jsonb),
    'no_questions', w.no_questions,
    'questions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', q.id, 'kind', q.kind, 'label', q.label, 'help', q.help, 'required', q.required,
        'flag', q.flag, 'settings', q.settings)) order by q.position)
      from public.workshop_questions q where q.workshop = w.id), '[]'::jsonb),
    'filled', jsonb_build_object(
      'basics', w.summary is not null and w.description is not null,
      'artwork', w.artwork is not null,
      'audience', w.audience is not null,
      'sessions', n_sessions > 0,
      'seats', w.seats is not null and w.closes is not null,
      'form', w.no_questions or n_questions > 0)));
end;
$$;

-- Applications close at the start of the last day when that's the rule.
create or replace function app.workshop_open(w public.workshops)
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
      select max((coalesce(s.ends_day, s.day) + coalesce(s.starts, '00:00')) at time zone 'Africa/Algiers')
      from public.workshop_sessions s where s.workshop = w.id and s.day is not null), true)
    else w.closed_by_hand_at is null end;
$$;

-- The published sessions the reader can see that overlap [first, last].
create function app.workshop_items(me uuid, first date, last date)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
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
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'workshop', x.workshop, 'name', x.name, 'slug', x.slug,
           'session', case when x.many > 1 then x.number end,
           'title', x.title, 'day', x.day, 'ends_day', x.ends_day,
           'starts', to_char(x.starts, 'HH24:MI'),
           'room', coalesce(x.room, x.default_room),
           'status', case
             when not x.open then 'closed'
             when not x.may_apply then
               case when x.audience -> 'apply' ->> 'mode' = 'members' then 'members' else 'chosen' end
             when x.closes = 'date' and (x.closes_at at time zone 'Africa/Algiers')::date
                  = (now() at time zone 'Africa/Algiers')::date then 'tonight'
             else 'open' end))
         order by x.day, x.ends_day desc nulls last, x.starts nulls last, x.name), '[]'::jsonb)
    from sessions x where x.day <= last and coalesce(x.ends_day, x.day) >= first;
$$;
revoke all on function app.workshop_items(uuid, date, date) from public, anon, authenticated;

create or replace function public.workshops_week(around date)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  first date := around - ((extract(dow from around)::int + 1) % 7);
  next jsonb;
begin
  select jsonb_build_object('name', w.name, 'day', s.day, 'starts', to_char(s.starts, 'HH24:MI'))
    into next
    from public.workshop_sessions s join public.workshops w on w.id = s.workshop
   where w.published_at is not null and s.day >= first + 7
     and (case when w.audience is null then me is not null
               else app.audience_can(me, w.audience, false) end)
   order by s.day, s.starts nulls last
   limit 1;
  return jsonb_strip_nulls(jsonb_build_object(
    'first', first, 'today', (now() at time zone 'Africa/Algiers')::date,
    'items', app.workshop_items(me, first, first + 6), 'next', next));
end;
$$;

-- The month of `around`: the weeks, from Saturday, that hold its days.
create function public.workshops_month(around date)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  one date := date_trunc('month', around)::date;
  first date := one - ((extract(dow from one)::int + 1) % 7);
  ends date := (one + interval '1 month - 1 day')::date;
  last date := ends + (6 - ((extract(dow from ends)::int + 1) % 7));
begin
  return jsonb_build_object(
    'month', one, 'first', first, 'last', last,
    'today', (now() at time zone 'Africa/Algiers')::date,
    'items', app.workshop_items(me, first, last));
end;
$$;
comment on function public.workshops_month(date) is 'P1.01: the month (weeks from Saturday) of published sessions the reader can see.';
grant execute on function public.workshops_month(date) to anon, authenticated;
