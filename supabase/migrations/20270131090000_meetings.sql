-- P7.14 Meetings (R136): whoever has the meetings power calls one, with a day, a time, a place
-- and the people concerned, by name or by title. They get it in Inbox and see it under
-- Upcoming; they add to it; who came is ticked; it stays in History.
--
-- Who sees one is the choice of whoever called it, or the app admin, at any time: the people
-- invited (as it starts), the board too, every member too, or nobody. Closed to everyone, only
-- those two still find it, and read no more than its day and place until they open it again.
--
-- The programme, the report and what is added are formatted text, as a task's. The report is
-- written by whoever called it or anyone invited, once it has begun; it says who wrote it last.
--
-- Nobody reads or writes the tables themselves: the functions below decide.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('meetings', 74, false, 'operations',
    '{"en": "Meetings", "fr": "Réunions", "ar": "الاجتماعات"}',
    '{"en": "Call a meeting and invite people to it.", "fr": "Convoquer une réunion et y inviter des personnes.", "ar": "الدعوة إلى اجتماع ودعوة الأشخاص إليه."}');

-- The Chairman too (R136); the President has every power already.
insert into public.title_powers (title, power, can_view, can_edit)
select t.id, 'meetings', true, true from public.titles t where t.builtin in ('chairman', 'vice_president');

create table public.meetings (
  id uuid primary key default app.uuid_v7(),
  title text not null check (length(btrim(title)) between 1 and 120),
  day date not null,
  starts time not null,
  place text not null check (length(btrim(place)) between 1 and 160),
  called_by uuid references public.profiles (id) on delete set null,
  programme jsonb not null default '[]',
  report jsonb,
  report_by uuid references public.profiles (id) on delete set null,
  report_at timestamptz,
  seen_by text not null default 'invited' check (seen_by in ('invited', 'board', 'members', 'nobody')),
  -- Who closed it to everyone, and when.
  closed_by uuid references public.profiles (id) on delete set null,
  closed_at timestamptz,
  created_at timestamptz not null default now()
);
create index meetings_day on public.meetings (day desc, starts);
comment on table public.meetings is 'P7.14: a meeting of the club.';

-- Who it was sent to, as chosen: a person or a title.
create table public.meeting_to (
  meeting uuid not null references public.meetings (id) on delete cascade,
  person uuid references public.profiles (id) on delete cascade,
  title uuid references public.titles (id) on delete cascade,
  position int not null default 0,
  check (num_nonnulls(person, title) = 1),
  constraint meeting_to_once unique nulls not distinct (meeting, person, title)
);
create index meeting_to_person on public.meeting_to (person);
create index meeting_to_title on public.meeting_to (title);
comment on table public.meeting_to is 'P7.14: the people and titles a meeting was called for.';

-- The people that made, on the day they were invited: who joins a title later wasn't invited.
create table public.meeting_people (
  meeting uuid not null references public.meetings (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  came boolean not null default false,
  primary key (meeting, person)
);
create index meeting_people_person on public.meeting_people (person);
comment on table public.meeting_people is 'P7.14: who was invited to a meeting, and who came.';

-- What the people invited added to it.
create table public.meeting_added (
  id uuid primary key default app.uuid_v7(),
  meeting uuid not null references public.meetings (id) on delete cascade,
  author uuid references public.profiles (id) on delete set null,
  body jsonb,
  created_at timestamptz not null default clock_timestamp()
);
create index meeting_added_meeting on public.meeting_added (meeting, created_at);
create index meeting_added_author on public.meeting_added (author);
comment on table public.meeting_added is 'P7.14: what someone invited added to a meeting: words, or files.';

-- Its files are sent, kept and deleted as the tickets' are.
alter table public.task_files add column meeting_added uuid references public.meeting_added (id) on delete set null;
create index task_files_meeting on public.task_files (meeting_added);
drop index public.task_files_loose;
create index task_files_loose on public.task_files (sent_at) where task is null and meeting_added is null;
comment on table public.task_files is 'P7.02, P7.03, P7.14: the files of tickets, their replies and meetings.';

alter table public.meetings enable row level security;
alter table public.meeting_to enable row level security;
alter table public.meeting_people enable row level security;
alter table public.meeting_added enable row level security;
revoke all on public.meetings, public.meeting_to, public.meeting_people, public.meeting_added
  from public, anon, authenticated, service_role;
create trigger meetings_audit after insert or update or delete on public.meetings
  for each row execute function app.audit();

-- Who ------------------------------------------------------------------------------------

create function app.meeting_run_by(person uuid, meeting uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.is_app_admin(meeting_run_by.person)
      or exists (select 1 from public.meetings m where m.id = meeting_run_by.meeting and m.called_by = meeting_run_by.person);
$$;

create function app.meeting_invited(person uuid, meeting uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.meeting_people p where p.meeting = meeting_invited.meeting and p.person = meeting_invited.person);
$$;

-- Reads what is in it.
create function app.meeting_seen_by(person uuid, meeting uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.meetings m
     where m.id = meeting_seen_by.meeting and m.seen_by <> 'nobody'
       and (app.meeting_run_by(meeting_seen_by.person, m.id) or app.meeting_invited(meeting_seen_by.person, m.id)
            or m.seen_by in ('board', 'members') and app.has_title(meeting_seen_by.person, (select t.id from public.titles t where t.builtin = 'board_member'))
            or m.seen_by = 'members' and exists (select 1 from public.title_holders h where h.person = meeting_seen_by.person and h.event is null)));
$$;

-- It is over once its day is; a meeting of today is still one to come to.
create function app.meeting_over(m public.meetings)
returns boolean
language sql
stable
set search_path = ''
as $$ select m.day < (now() at time zone 'Africa/Algiers')::date $$;

-- It has begun: who came can be said.
create function app.meeting_begun(m public.meetings)
returns boolean
language sql
stable
set search_path = ''
as $$ select (m.day + m.starts) <= (now() at time zone 'Africa/Algiers') $$;

revoke all on function app.meeting_run_by(uuid, uuid), app.meeting_invited(uuid, uuid), app.meeting_seen_by(uuid, uuid),
  app.meeting_over(public.meetings), app.meeting_begun(public.meetings) from public, anon, authenticated;

-- What happened, for the Inbox of its people; one unread note a meeting. An invitation not
-- read yet stays one, with the day and place as they are now.
create function app.meeting_tell(meeting uuid, people uuid[], what text, by uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  m public.meetings;
  said jsonb;
begin
  select * into m from public.meetings x where x.id = meeting_tell.meeting;
  said := jsonb_strip_nulls(jsonb_build_object('meeting', m.id, 'title', m.title, 'what', meeting_tell.what, 'by', meeting_tell.by,
    'by_name', (select p.full_name from public.profiles p where p.id = meeting_tell.by),
    'on_day', m.day, 'at', to_char(m.starts, 'HH24:MI'), 'place', m.place));
  if meeting_tell.what <> 'cancelled' then
    update public.inbox_notes n set data = said || jsonb_build_object('what', 'invited')
     where n.kind = 'meeting' and n.read_at is null and n.data ->> 'meeting' = m.id::text and n.data ->> 'what' = 'invited'
       and n.person = any (meeting_tell.people);
  end if;
  delete from public.inbox_notes n
   where n.kind = 'meeting' and n.read_at is null and n.data ->> 'meeting' = m.id::text and n.person = any (meeting_tell.people)
     and (n.data ->> 'what' <> 'invited' or meeting_tell.what = 'cancelled');
  insert into public.inbox_notes (person, kind, data)
  select p.id, 'meeting', said from public.profiles p
   where p.id = any (meeting_tell.people) and p.closed_at is null and p.id is distinct from meeting_tell.by
     and not exists (select 1 from public.inbox_notes n
                      where n.person = p.id and n.kind = 'meeting' and n.read_at is null and n.data ->> 'meeting' = m.id::text);
end;
$$;
revoke all on function app.meeting_tell(uuid, uuid[], text, uuid) from public, anon, authenticated;

-- Reading --------------------------------------------------------------------------------

create function app.meeting_row(viewer uuid, m public.meetings)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('id', m.id, 'title', m.title, 'day', m.day, 'time', to_char(m.starts, 'HH24:MI'), 'place', m.place,
    'invited', (select count(*) from public.meeting_people p where p.meeting = m.id),
    'closed', case when m.seen_by = 'nobody' then true end,
    'reported', case when m.seen_by <> 'nobody' and m.report is not null then true end,
    'report_by', case when m.seen_by <> 'nobody' and m.report is not null then (select p.full_name from public.profiles p where p.id = m.report_by) end,
    -- The report's words, for the same search.
    'words', case when m.seen_by <> 'nobody' then (select string_agg(x #>> '{}', ' ') from jsonb_path_query(m.report, 'strict $.**.t') x where jsonb_typeof(x) = 'string') end,
    -- What the search of History reads: who called it and who was invited.
    'names', case when m.seen_by <> 'nobody' then (
      select jsonb_agg(distinct p.full_name) from public.profiles p
       where p.id = m.called_by or exists (select 1 from public.meeting_people x where x.meeting = m.id and x.person = p.id)) end));
$$;
revoke all on function app.meeting_row(uuid, public.meetings) from public, anon, authenticated;

-- `upcoming`, the soonest first; `history`, the latest first. `call`: may call one.
create function public.meetings_list()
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
    raise exception 'Meetings need an account' using errcode = '42501';
  end if;
  return (
    with seen as (
      select m, app.meeting_over(m) as over from public.meetings m
       where app.meeting_seen_by(me, m.id) or app.meeting_run_by(me, m.id))
    select jsonb_build_object(
      'call', coalesce(app.holds(me, 'meetings', true, null), false),
      'upcoming', (select coalesce(jsonb_agg(app.meeting_row(me, s.m) order by (s.m).day, (s.m).starts, (s.m).id), '[]'::jsonb) from seen s where not s.over),
      'history', (select coalesce(jsonb_agg(app.meeting_row(me, s.m) order by (s.m).day desc, (s.m).starts desc, (s.m).id), '[]'::jsonb) from seen s where s.over)));
end;
$$;
comment on function public.meetings_list() is 'P7.14: the meetings I see, to come and past.';

create function public.meeting_page(meeting uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  m public.meetings;
  runs boolean;
  mine boolean;
begin
  if me is null then
    raise exception 'Meetings need an account' using errcode = '42501';
  end if;
  select * into m from public.meetings x where x.id = meeting_page.meeting;
  runs := app.meeting_run_by(me, m.id);
  if m.id is null or not (runs or app.meeting_seen_by(me, m.id)) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  mine := app.meeting_invited(me, m.id);
  if m.seen_by = 'nobody' then
    return app.meeting_row(me, m) || jsonb_strip_nulls(jsonb_build_object('runs', runs, 'seen_by', m.seen_by, 'called_by', app.task_who(m.called_by),
      'closed_by', app.task_who(m.closed_by), 'closed_on', app.at_day(m.closed_at)));
  end if;
  return app.meeting_row(me, m) || jsonb_strip_nulls(jsonb_build_object(
    'runs', runs, 'mine', mine, 'seen_by', m.seen_by, 'called_by', app.task_who(m.called_by),
    'begun', app.meeting_begun(m), 'over', app.meeting_over(m),
    'programme', nullif(m.programme, '[]'::jsonb), 'report', m.report,
    'report_on', to_char(m.report_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    -- A title with how many of those invited it brought is said once: "The board (9)".
    'to', (select coalesce(jsonb_agg(case when x.person is not null then app.task_who(x.person)
              else jsonb_strip_nulls(jsonb_build_object('title', t.id, 'name', t.name, 'builtin', t.builtin,
                     'people', (select count(*) from public.meeting_people p where p.meeting = m.id and app.has_title(p.person, t.id)))) end
              order by x.position), '[]'::jsonb)
             from public.meeting_to x left join public.titles t on t.id = x.title where x.meeting = m.id),
    'people', (select coalesce(jsonb_agg(app.task_who(p.id) || case when x.came then '{"came": true}'::jsonb else '{}'::jsonb end order by p.full_name, p.id), '[]'::jsonb)
                 from public.meeting_people x join public.profiles p on p.id = x.person where x.meeting = m.id),
    'added', (select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', a.id, 'by', app.task_who(a.author), 'body', a.body,
                       'mine', case when a.author = me or runs then true end,
                       'files', (select jsonb_agg(app.task_file(f.file) order by f.position) from public.task_files f where f.meeting_added = a.id and not f.dropped)))
                       order by a.created_at, a.id), '[]'::jsonb)
                from public.meeting_added a where a.meeting = m.id)));
end;
$$;
comment on function public.meeting_page(uuid) is 'P7.14: a meeting, who was invited, who came and what was added.';

-- The titles to invite, with how many people hold each.
create function public.meeting_titles()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not coalesce(app.holds((select auth.uid()), 'meetings', true, null), false)
     and not app.is_app_admin((select auth.uid()))
     and not exists (select 1 from public.meetings m where m.called_by = (select auth.uid())) then
    raise exception 'Calling a meeting needs its power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin, 'people', to_jsonb(h.ids))) order by t.sort, t.name)
      from public.titles t
      cross join lateral (select array_agg(p.id order by p.id) as ids from public.profiles p where p.closed_at is null and app.has_title(p.id, t.id)) h
     where t.builtin is distinct from 'app_admin' and h.ids is not null), '[]'::jsonb);
end;
$$;
comment on function public.meeting_titles() is 'P7.14: the titles a meeting can be called for, and who holds each.';

-- Writing --------------------------------------------------------------------------------

-- Calls one, or changes one of mine. Who is invited is worked out again only when the choice
-- of people changed; those who were there before keep whether they came.
create function public.save_meeting(entry jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  it uuid := (entry ->> 'id')::uuid;
  was public.meetings;
  the_title text := btrim(coalesce(entry ->> 'title', ''));
  the_place text := btrim(coalesce(entry ->> 'place', ''));
  the_day date;
  the_time time;
  chosen jsonb := coalesce(entry -> 'to', '[]'::jsonb);
  people uuid[];
  before uuid[];
begin
  if it is null then
    if me is null or not coalesce(app.holds(me, 'meetings', true, null), false) then
      raise exception 'Calling a meeting needs its power' using errcode = '42501';
    end if;
  else
    select * into was from public.meetings m where m.id = it for update;
    if was.id is null or me is null or not (app.meeting_run_by(me, it) or app.meeting_seen_by(me, it)) then
      raise exception 'No such meeting' using errcode = 'P0002';
    end if;
    if not app.meeting_run_by(me, it) then
      raise exception 'Only who called it changes it' using errcode = '42501';
    end if;
  end if;
  begin
    the_day := (entry ->> 'day')::date;
    the_time := (entry ->> 'time')::time;
  exception when others then
    raise exception 'A meeting needs its day and time' using errcode = '22023';
  end;
  if length(the_title) not between 1 and 120 or length(the_place) not between 1 and 160 or the_day is null or the_time is null
     or jsonb_typeof(chosen) is distinct from 'array' or jsonb_array_length(chosen) not between 1 and 500
     or (it is null and the_day < (now() at time zone 'Africa/Algiers')::date) then
    raise exception 'A meeting needs a title, a day, a time, a place and people' using errcode = '22023';
  end if;
  people := array(
    select p.id from public.profiles p
     where p.closed_at is null
       and exists (select 1 from jsonb_array_elements(chosen) x
                    where x ->> 'person' = p.id::text or (x ->> 'title') is not null and app.has_title(p.id, (x ->> 'title')::uuid))
     order by p.id);
  if cardinality(people) = 0 then
    raise exception 'A meeting needs people' using errcode = '22023';
  end if;
  if it is null then
    insert into public.meetings (title, day, starts, place, programme, called_by)
    values (the_title, the_day, the_time, the_place, app.task_body(entry -> 'programme'), me) returning id into it;
  else
    update public.meetings m set title = the_title, day = the_day, starts = the_time, place = the_place,
           programme = case when entry ? 'programme' then app.task_body(entry -> 'programme') else m.programme end where m.id = it;
  end if;
  before := array(select p.person from public.meeting_people p where p.meeting = it);
  if was.id is null or (select coalesce(jsonb_agg(coalesce(t.person, t.title) order by coalesce(t.person, t.title)), '[]'::jsonb) from public.meeting_to t where t.meeting = it)
       is distinct from (select jsonb_agg(distinct coalesce(x ->> 'person', x ->> 'title')::uuid) from jsonb_array_elements(chosen) x) then
    delete from public.meeting_to t where t.meeting = it;
    insert into public.meeting_to (meeting, person, title, position)
    select it, (x.v ->> 'person')::uuid, case when x.v ->> 'person' is null then (x.v ->> 'title')::uuid end, min(x.n)
      from jsonb_array_elements(chosen) with ordinality as x (v, n) group by 1, 2, 3;
    delete from public.meeting_people p where p.meeting = it and not p.person = any (people);
    insert into public.meeting_people (meeting, person) select it, p from unnest(people) p on conflict do nothing;
    -- Its invitation goes with it for who isn't invited any more.
    delete from public.inbox_notes n where n.kind = 'meeting' and n.data ->> 'meeting' = it::text and n.read_at is null
       and n.person = any (before) and not n.person = any (people);
  else
    people := before;
  end if;
  if the_day >= (now() at time zone 'Africa/Algiers')::date and was.seen_by is distinct from 'nobody' then
    perform app.meeting_tell(it, array(select p from unnest(people) p where not p = any (before)), 'invited', me);
    if was.id is not null and (was.day, was.starts, was.place) is distinct from (the_day, the_time, the_place) then
      perform app.meeting_tell(it, array(select p from unnest(people) p where p = any (before)), 'moved', me);
    end if;
  end if;
  return it;
end;
$$;
comment on function public.save_meeting(jsonb) is 'P7.14: calls a meeting, or changes one.';

create function public.delete_meeting(meeting uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  m public.meetings;
begin
  select * into m from public.meetings x where x.id = meeting for update;
  if m.id is null or me is null or not (app.meeting_run_by(me, m.id) or app.meeting_seen_by(me, m.id)) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if not app.meeting_run_by(me, m.id) then
    raise exception 'Only who called it cancels it' using errcode = '42501';
  end if;
  if app.meeting_over(m) then
    -- What was is kept (R136): it can be closed to everyone.
    raise exception 'A meeting that was stays in the history' using errcode = '22023';
  end if;
  perform app.meeting_tell(m.id, array(select p.person from public.meeting_people p where p.meeting = m.id), 'cancelled', me);
  update public.task_files f set dropped = true from public.meeting_added a where a.meeting = m.id and f.meeting_added = a.id;
  delete from public.meetings x where x.id = m.id;
end;
$$;
comment on function public.delete_meeting(uuid) is 'P7.14: cancels a meeting to come; its people are told.';

-- The people invited add to it: words, or files they sent for it.
create function public.meeting_add(meeting uuid, body jsonb, files uuid[] default '{}')
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  said jsonb := app.task_body(body);
  mine uuid[] := array(select f.file from public.task_files f join public.files o on o.id = f.file
                        where f.file = any (coalesce(files, '{}')) and f.task is null and f.meeting_added is null and not f.dropped and o.owner = (select auth.uid()));
  made uuid;
begin
  if me is null or not app.meeting_seen_by(me, meeting) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if not (app.meeting_invited(me, meeting) or app.meeting_run_by(me, meeting)) then
    raise exception 'The people invited add to it' using errcode = '42501';
  end if;
  if cardinality(mine) > 20 or (said = '[]' and cardinality(mine) = 0) then
    raise exception 'Nothing to add' using errcode = '22023';
  end if;
  insert into public.meeting_added (meeting, author, body) values (meeting, me, nullif(said, '[]')) returning id into made;
  update public.task_files f set meeting_added = made, position = array_position(files, f.file) where f.file = any (mine);
  perform app.meeting_tell(meeting, array(select p.person from public.meeting_people p where p.meeting = meeting_add.meeting
    union select m.called_by from public.meetings m where m.id = meeting_add.meeting and m.called_by is not null), 'added', me);
  return public.meeting_page(meeting);
end;
$$;
comment on function public.meeting_add(uuid, jsonb, uuid[]) is 'P7.14: adds words or files to a meeting.';

-- Taken off by who added it, or by who called the meeting.
create function public.meeting_take_off(added uuid)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  a public.meeting_added;
begin
  select * into a from public.meeting_added x where x.id = added for update;
  if a.id is null or me is null or not app.meeting_seen_by(me, a.meeting) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if a.author is distinct from me and not app.meeting_run_by(me, a.meeting) then
    raise exception 'Only who added it takes it off' using errcode = '42501';
  end if;
  update public.task_files f set dropped = true where f.meeting_added = a.id;
  delete from public.meeting_added x where x.id = a.id;
  return public.meeting_page(a.meeting);
end;
$$;
comment on function public.meeting_take_off(uuid) is 'P7.14: takes something added off a meeting.';

-- Who came: ticked by who called it or by anyone invited, once it has begun.
create function public.meeting_came(meeting uuid, people uuid[])
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  m public.meetings;
begin
  select * into m from public.meetings x where x.id = meeting for update;
  if m.id is null or me is null or not app.meeting_seen_by(me, m.id) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if not (app.meeting_invited(me, m.id) or app.meeting_run_by(me, m.id)) then
    raise exception 'The people invited say who came' using errcode = '42501';
  end if;
  if not app.meeting_begun(m) then
    raise exception 'It hasn''t begun' using errcode = '22023';
  end if;
  update public.meeting_people p set came = p.person = any (coalesce(people, '{}')) where p.meeting = m.id;
  return public.meeting_page(m.id);
end;
$$;
comment on function public.meeting_came(uuid, uuid[]) is 'P7.14: who came to a meeting.';

-- What was said and decided, with who came when that is said on the same page.
create function public.meeting_report(meeting uuid, body jsonb, people uuid[] default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  m public.meetings;
  said jsonb := app.task_body(body);
begin
  select * into m from public.meetings x where x.id = meeting for update;
  if m.id is null or me is null or not app.meeting_seen_by(me, m.id) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if not (app.meeting_invited(me, m.id) or app.meeting_run_by(me, m.id)) then
    raise exception 'The people invited write its report' using errcode = '42501';
  end if;
  if not app.meeting_begun(m) or said = '[]' then
    raise exception 'A report needs its words, once the meeting has begun' using errcode = '22023';
  end if;
  update public.meetings x set report = said, report_by = me, report_at = now() where x.id = m.id;
  if people is not null then
    update public.meeting_people p set came = p.person = any (people) where p.meeting = m.id;
  end if;
  return public.meeting_page(m.id);
end;
$$;
comment on function public.meeting_report(uuid, jsonb, uuid[]) is 'P7.14: writes a meeting''s report, and who came.';

create function public.meeting_shown_to(meeting uuid, who text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.meeting_run_by(me, meeting) or app.meeting_seen_by(me, meeting)) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if not app.meeting_run_by(me, meeting) then
    raise exception 'Only who called it chooses who sees it' using errcode = '42501';
  end if;
  if who is null or who not in ('invited', 'board', 'members', 'nobody') then
    raise exception 'Nobody of that name' using errcode = '22023';
  end if;
  update public.meetings m set seen_by = who,
         closed_by = case when who = 'nobody' then coalesce(case when m.seen_by = 'nobody' then m.closed_by end, me) end,
         closed_at = case when who = 'nobody' then coalesce(case when m.seen_by = 'nobody' then m.closed_at end, now()) end
   where m.id = meeting;
  if who = 'nobody' then
    delete from public.inbox_notes n where n.kind = 'meeting' and n.data ->> 'meeting' = meeting::text and n.read_at is null;
  end if;
  return public.meeting_page(meeting);
end;
$$;
comment on function public.meeting_shown_to(uuid, text) is 'P7.14: who can see a meeting, down to nobody.';

revoke all on function public.meetings_list(), public.meeting_page(uuid), public.meeting_titles(), public.save_meeting(jsonb), public.delete_meeting(uuid),
  public.meeting_add(uuid, jsonb, uuid[]), public.meeting_take_off(uuid), public.meeting_came(uuid, uuid[]), public.meeting_report(uuid, jsonb, uuid[]), public.meeting_shown_to(uuid, text)
  from public, anon, service_role;
grant execute on function public.meetings_list(), public.meeting_page(uuid), public.meeting_titles(), public.save_meeting(jsonb), public.delete_meeting(uuid),
  public.meeting_add(uuid, jsonb, uuid[]), public.meeting_take_off(uuid), public.meeting_came(uuid, uuid[]), public.meeting_report(uuid, jsonb, uuid[]), public.meeting_shown_to(uuid, text)
  to authenticated;

-- The tickets' files, and now the meetings': whoever reads the meeting opens its files, and one
-- a meeting has isn't loose.
create or replace function public.task_file_opens(viewer uuid, file uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.task_files x join public.files f on f.id = x.file
                  where x.file = task_file_opens.file and not x.dropped
                    and case when x.task is not null then app.task_seen_by(task_file_opens.viewer, x.task)
                             when x.meeting_added is not null then app.meeting_seen_by(task_file_opens.viewer,
                               (select a.meeting from public.meeting_added a where a.id = x.meeting_added))
                             else f.owner = task_file_opens.viewer end);
$$;

create or replace function public.task_files_unused(viewer uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  asked uuid[] := coalesce(task_files_unused.files, '{}');
begin
  if task_files_unused.gone then
    delete from public.files f using public.task_files s
     where s.file = f.id and f.id = any (asked) and s.task is null and s.meeting_added is null
       and (s.dropped or f.owner = task_files_unused.viewer or s.sent_at < now() - interval '7 days');
    return '[]'::jsonb;
  end if;
  return (select coalesce(jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id)), '[]'::jsonb)
    from (select f.id, f.drive_id
            from public.task_files s join public.files f on f.id = s.file
           where s.task is null and s.meeting_added is null
             and (s.dropped or (f.id = any (asked) and f.owner = task_files_unused.viewer)
                  or s.sent_at < now() - interval '7 days')
           order by s.sent_at limit 50) u);
end;
$$;

create or replace function app.task_file(file uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('id', f.id, 'name', f.name, 'mime', f.mime, 'size', f.size)
    from public.files f join public.task_files x on x.file = f.id
   where f.id = task_file.file and (x.task is not null or x.meeting_added is not null) and not x.dropped;
$$;
