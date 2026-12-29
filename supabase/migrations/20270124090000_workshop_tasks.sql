-- P3.01 to P3.06: a workshop's tasks, what is handed in, the job of a team, and the mentor's
-- sign-off (R33 to R40, R147; vision 8; details of 25 Dec in docs/for-abdallah.md).
-- * A task is for everyone accepted, some groups, some teams (one hand-in for the team, or
--   one each) or chosen people.
-- * Work is handed in once: what is being put together is a draft, kept here so a team fills
--   it from several phones. Reopening copies the hand-in back into the draft; when nobody
--   hands in again before its end, the first hand-in stands.
-- * A team's hand-in keeps who was in the team then, so changing teams later loses nothing.
-- * Whoever edits the workshop makes and checks tasks; an instructor for their groups, a
--   mentor for their team. No power of its own.
-- * Nothing here goes with a deleted account: profiles stay (20261225020000).
-- Errors: P0002 (no such workshop, task or person), 42501, 22023 (not a task, not a date),
-- 55000 (it can't be handed in now).

alter table public.workshop_teams
  add column job_title text check (job_title is null or length(btrim(job_title)) between 1 and 160),
  add column job_body jsonb not null default '[]' check (app.valid_blocks(job_body) and not jsonb_path_exists(job_body, '$[*].file')),
  add column job_files jsonb not null default '[]' check (app.valid_attached(job_files));
comment on column public.workshop_teams.job_title is 'P3.03: what the team works on, by its mentor; none is no job yet.';

create table public.workshop_tasks (
  id uuid primary key default app.uuid_v7(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  session uuid references public.workshop_sessions (id) on delete set null,
  position int not null,
  title text not null check (length(btrim(title)) between 1 and 160),
  body jsonb not null default '[]' check (app.valid_blocks(body) and not jsonb_path_exists(body, '$[*].file')),
  files jsonb not null default '[]' check (app.valid_attached(files)),
  scope text not null default 'all' check (scope in ('all', 'groups', 'teams', 'people')),
  -- Of "teams": all of them. Kept apart from a list of teams, so that removing the last team
  -- of a list never gives the task to every team.
  every_team boolean not null default false,
  one_each boolean not null default false,
  closes_at timestamptz,
  late boolean not null default false,
  counts boolean not null default true,
  -- Closed by hand, before its end or without one.
  closed_at timestamptz,
  closed_by uuid references public.profiles (id) on delete set null,
  made_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now()
);
create index workshop_tasks_workshop on public.workshop_tasks (workshop, position);
create index workshop_tasks_session on public.workshop_tasks (session);
create index workshop_tasks_closed_by on public.workshop_tasks (closed_by);
create index workshop_tasks_made_by on public.workshop_tasks (made_by);
comment on table public.workshop_tasks is 'P3.04: the tasks of a workshop; read and written by the functions only.';

create table public.workshop_task_for (
  id bigint generated always as identity primary key,
  task uuid not null references public.workshop_tasks (id) on delete cascade,
  grp uuid references public.workshop_groups (id) on delete cascade,
  team uuid references public.workshop_teams (id) on delete cascade,
  person uuid references public.profiles (id) on delete cascade,
  check (num_nonnulls(grp, team, person) = 1),
  unique nulls not distinct (task, grp, team, person)
);
create index workshop_task_for_grp on public.workshop_task_for (grp);
create index workshop_task_for_team on public.workshop_task_for (team);
create index workshop_task_for_person on public.workshop_task_for (person);
comment on table public.workshop_task_for is 'P3.04: the groups, teams or people a task is for.';

create table public.task_work (
  id uuid primary key default app.uuid_v7(),
  task uuid not null references public.workshop_tasks (id) on delete cascade,
  -- Whose it is: one of the two. A team that was removed leaves its hand-in to `people`.
  person uuid references public.profiles (id) on delete set null,
  team uuid references public.workshop_teams (id) on delete set null,
  people uuid[] not null default '{}',
  draft_files jsonb not null default '[]' check (app.valid_attached(draft_files)),
  draft_note text check (draft_note is null or length(draft_note) <= 4000),
  files jsonb not null default '[]' check (app.valid_attached(files)),
  note text,
  handed_at timestamptz,
  handed_by uuid references public.profiles (id) on delete set null,
  late boolean not null default false,
  reopened_until timestamptz,
  reopened_by uuid references public.profiles (id) on delete set null,
  done_at timestamptz,
  done_by uuid references public.profiles (id) on delete set null,
  comment text check (comment is null or length(comment) <= 2000)
);
create unique index task_work_person on public.task_work (task, person) where person is not null;
create unique index task_work_team on public.task_work (task, team) where team is not null;
create index task_work_people on public.task_work using gin (people);
create index task_work_of_person on public.task_work (person);
create index task_work_of_team on public.task_work (team);
create index task_work_handed_by on public.task_work (handed_by);
create index task_work_reopened_by on public.task_work (reopened_by);
create index task_work_done_by on public.task_work (done_by);
comment on table public.task_work is 'P3.02: what a person, or a team, puts together and hands in for a task, and what the organisers said.';

create table public.workshop_sign_offs (
  workshop uuid not null references public.workshops (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  by uuid references public.profiles (id) on delete set null,
  at timestamptz not null default now(),
  primary key (workshop, person)
);
create index workshop_sign_offs_person on public.workshop_sign_offs (person);
create index workshop_sign_offs_by on public.workshop_sign_offs (by);
comment on table public.workshop_sign_offs is 'P3.06: who a mentor or an organiser signed off, for the certificates.';

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''workshop_task_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create table public.workshop_task_files (
  file uuid primary key references public.files (id) on delete cascade,
  workshop uuid not null references public.workshops (id) on delete cascade,
  -- The task it is work for; none: it goes with a task or a team's job.
  task uuid references public.workshop_tasks (id) on delete cascade,
  sent_at timestamptz not null default now()
);
create index workshop_task_files_workshop on public.workshop_task_files (workshop);
create index workshop_task_files_task on public.workshop_task_files (task);
comment on table public.workshop_task_files is 'P3.02, P3.04: the files sent for a workshop''s tasks, its teams'' jobs and the hand-ins.';

alter table public.workshop_tasks enable row level security;
alter table public.workshop_task_for enable row level security;
alter table public.task_work enable row level security;
alter table public.workshop_sign_offs enable row level security;
alter table public.workshop_task_files enable row level security;
revoke all on public.workshop_tasks, public.workshop_task_for, public.task_work, public.workshop_sign_offs, public.workshop_task_files
  from public, anon, authenticated, service_role;

create trigger workshop_tasks_audit after insert or update or delete on public.workshop_tasks
  for each row execute function app.audit();
create trigger workshop_sign_offs_audit after insert or update or delete on public.workshop_sign_offs
  for each row execute function app.audit();

-- Who may do what -------------------------------------------------------------------------

-- An instructor of that group; with no group, one who teaches them all.
create function app.instructs(viewer uuid, w uuid, grp uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.workshop_team m
     where m.workshop = instructs.w and m.person = instructs.viewer and m.role = 'instructor'
       and (not exists (select 1 from public.workshop_team_groups g where g.workshop = m.workshop and g.person = m.person)
            or exists (select 1 from public.workshop_team_groups g
                        where g.workshop = m.workshop and g.person = m.person and g.grp = instructs.grp)));
$$;

create function app.checks_team(viewer uuid, team uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.workshop_teams t
     where t.id = checks_team.team
       and (t.mentor = checks_team.viewer or app.edits_workshop(checks_team.viewer, t.workshop)
            or app.instructs(checks_team.viewer, t.workshop, t.grp)));
$$;

-- Nobody but who edits the workshop checks their own work.
create function app.checks_person(viewer uuid, w uuid, person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.edits_workshop(checks_person.viewer, checks_person.w), false)
      or (checks_person.viewer <> checks_person.person and exists (
        select 1 from public.workshop_applications a
          left join public.workshop_places l on l.application = a.id
         where a.workshop = checks_person.w and a.person = checks_person.person and a.status = 'accepted'
           and (app.instructs(checks_person.viewer, a.workshop, l.grp)
                or exists (select 1 from public.workshop_teams t where t.id = l.team and t.mentor = checks_person.viewer))));
$$;

-- Whether there is anybody in the workshop whose work is theirs to check.
create function app.checks_some(viewer uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.edits_workshop(checks_some.viewer, checks_some.w), false)
      or exists (select 1 from public.workshop_teams t where t.workshop = checks_some.w and t.mentor = checks_some.viewer)
      or exists (select 1 from public.workshop_team m
                  where m.workshop = checks_some.w and m.person = checks_some.viewer and m.role = 'instructor');
$$;

-- Whether a task is only for people of theirs, so theirs to change, close and delete.
create function app.manages_task(viewer uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.workshop_tasks t
     where t.id = manages_task.task
       and (app.edits_workshop(manages_task.viewer, t.workshop)
            or case
              when t.scope = 'all' or t.every_team then app.instructs(manages_task.viewer, t.workshop, null)
              else exists (select 1 from public.workshop_task_for f where f.task = t.id)
                   and not exists (
                     select 1 from public.workshop_task_for f
                      where f.task = t.id
                        and not case t.scope
                          when 'groups' then app.instructs(manages_task.viewer, t.workshop, f.grp)
                          when 'teams' then app.checks_team(manages_task.viewer, f.team)
                          else app.checks_person(manages_task.viewer, t.workshop, f.person) end) end));
$$;

-- A mentor has something to do in the workshop's management too.
do $do$
declare
  was text := pg_get_functiondef('app.helps_run(uuid, uuid)'::regprocedure);
  old text := 'or exists (select 1 from public.person_powers';
  now_is text := replace(was, old, 'or exists (select 1 from public.workshop_teams t where t.workshop = helps_run.w and t.mentor = helps_run.person)
    ' || old);
begin
  if now_is = was then raise exception 'helps_run isn''t as expected'; end if;
  execute now_is;
end;
$do$;

-- How everyone stands ---------------------------------------------------------------------

create function app.clock(at timestamptz)
returns text
language sql
stable
set search_path = ''
as $$ select to_char(clock.at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI') $$;

-- "Until 23:59" holds to the end of that minute.
create function app.is_over(at timestamptz)
returns boolean
language sql
stable
set search_path = ''
as $$ select coalesce(now() >= is_over.at + interval '1 minute', false) $$;

create function app.for_team(t public.workshop_tasks)
returns boolean
language sql
immutable
set search_path = ''
as $$ select t.scope = 'teams' and not t.one_each $$;

-- open, overdue (still taken, late), closed, reopened, handed, done.
create function app.work_state(t public.workshop_tasks, k public.task_work)
returns text
language sql
stable
set search_path = ''
as $$
  select case
    when k.reopened_until is not null and not app.is_over(k.reopened_until) then 'reopened'
    when k.done_at is not null then 'done'
    when k.handed_at is not null then 'handed'
    when t.closed_at is not null then 'closed'
    when not app.is_over(t.closes_at) then 'open'
    when t.late then 'overdue'
    else 'closed' end;
$$;

-- Each task with each accepted person it is for, and the work that counts for them: their
-- team's when it is one for the team, or what their team of then handed in. Who handed in a
-- task keeps it when they change groups. Everything below counts from here.
create function app.task_standing(w uuid, task uuid default null, person uuid default null)
returns table (task uuid, person uuid, grp uuid, team uuid, work uuid, state text)
language sql
stable
security definer
set search_path = ''
as $$
  select t.id, a.person, l.grp, l.team, k.id, app.work_state(t, k)
    from public.workshop_tasks t
    join public.workshop_applications a on a.workshop = t.workshop and a.status = 'accepted' and a.answered_at is not null
    join public.profiles p on p.id = a.person and p.closed_at is null
    left join public.workshop_places l on l.application = a.id
    left join lateral (
      select x.* from public.task_work x
       where x.task = t.id and (x.person = a.person or x.team = l.team or a.person = any (x.people))
       order by x.handed_at is not null desc, x.team is not distinct from l.team desc, x.id limit 1) k on true
   where t.workshop = task_standing.w
     and (task_standing.task is null or t.id = task_standing.task)
     and (task_standing.person is null or a.person = task_standing.person)
     and (k.handed_at is not null
          or case
            when t.scope = 'all' then true
            when t.every_team then l.team is not null
            else exists (select 1 from public.workshop_task_for f
                          where f.task = t.id and (f.person = a.person or f.grp = l.grp or f.team = l.team)) end);
$$;

-- "tasks done of all, and signed off" for each accepted person of a workshop, or for one:
-- what the certificates count (P4). `counting`: only the tasks that count for them.
create function app.learning_record(w uuid, person uuid default null, counting boolean default true)
returns table (person uuid, tasks int, handed_in int, done int, signed_at timestamptz, signed_by uuid)
language sql
stable
security definer
set search_path = ''
as $$
  select a.person, count(t.id)::int,
         (count(*) filter (where t.id is not null and s.state in ('handed', 'done')))::int,
         (count(*) filter (where t.id is not null and s.state = 'done'))::int,
         max(o.at), (array_agg(o.by))[1]
    from public.workshop_applications a
    left join app.task_standing(learning_record.w, null, learning_record.person) s on s.person = a.person
    left join public.workshop_tasks t on t.id = s.task and (t.counts or not learning_record.counting)
    left join public.workshop_sign_offs o on o.workshop = a.workshop and o.person = a.person
   where a.workshop = learning_record.w and a.status = 'accepted' and a.answered_at is not null
     and (learning_record.person is null or a.person = learning_record.person)
   group by a.person;
$$;
comment on function app.learning_record(uuid, uuid, boolean) is 'P3.06, P4: how many tasks each accepted person has, handed in and done, and who signed them off.';

-- Tasks for everyone are numbered in their order; the others go by their title.
create function app.task_number(t public.workshop_tasks)
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select case when t.scope = 'all' then (
    select count(*)::int from public.workshop_tasks x
     where x.workshop = t.workshop and x.scope = 'all' and (x.position, x.id) <= (t.position, t.id)) end;
$$;

create function app.name_of(person uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$ select p.full_name from public.profiles p where p.id = name_of.person $$;

create function app.team_words(team uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name,
           -- Its place among its group's, as Groups and teams counts them.
           'n', (select count(*) from public.workshop_teams o
                  where o.workshop = t.workshop and o.grp is not distinct from t.grp and (o.position, o.id) <= (t.position, t.id)),
           'grp', (select g.name from public.workshop_groups g where g.id = t.grp), 'job', t.job_title,
           'mentor', (select jsonb_build_object('id', m.id, 'name', m.full_name)
                        from public.profiles m where m.id = t.mentor and m.closed_at is null)))
    from public.workshop_teams t where t.id = team_words.team;
$$;

-- A line of a task: what every list says of it. With someone, how it stands for them.
create function app.task_line(t public.workshop_tasks, state text, k public.task_work, team uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', t.id, 'n', app.task_number(t), 'title', t.title, 'session', t.session,
    'for_team', nullif(app.for_team(t), false),
    'team', case when t.scope = 'teams' then app.team_words(coalesce(k.team, task_line.team)) end,
    'due', app.clock(t.closes_at), 'state', task_line.state,
    'until', case when task_line.state = 'reopened' then app.clock(k.reopened_until) end,
    'reopened_by', case when task_line.state = 'reopened' then app.name_of(k.reopened_by) end,
    'at', app.clock(k.handed_at), 'late', nullif(k.late, false),
    'done_at', case when task_line.state = 'done' then app.clock(k.done_at) end));
$$;

-- What is in a team or a person's work.
create function app.work_words(k public.task_work)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'files', app.session_attached(k.files), 'note', k.note, 'by', app.name_of(k.handed_by),
    'comment', k.comment, 'done_by', app.name_of(k.done_by), 'done_at', app.clock(k.done_at)));
$$;

-- The team, or the people, whose hand-ins a task waits for, and how each stands: the list of
-- P3.05 and every "31 of 58". Only those `viewer` checks; null counts everyone.
create function app.task_units(t uuid, viewer uuid default null)
returns table (who uuid, team uuid, person uuid, people uuid[], work uuid, state text)
language sql
stable
security definer
set search_path = ''
as $$
  with j as (select x.* from public.workshop_tasks x where x.id = task_units.t),
  s as (select z.* from j, app.task_standing(j.workshop, j.id) z),
  units as (
    select s.person as who, null::uuid as team, s.person, array[s.person] as people, s.work, s.state
      from s, j where not app.for_team(j)
    union all
    select m.id, m.id, null, (select array_agg(l.person) from s l where l.team = m.id), k.id, app.work_state(j, k)
      from j join public.workshop_teams m on m.workshop = j.workshop
      left join public.task_work k on k.task = j.id and k.team = m.id
     where app.for_team(j)
       and (k.handed_at is not null
            or (exists (select 1 from s where s.team = m.id)
                and (j.every_team or exists (select 1 from public.workshop_task_for f where f.task = j.id and f.team = m.id))))
    union all
    -- Handed in by a team that was removed, or before the task became one for the team.
    select k.id, null, k.person, case when k.person is null then k.people else array[k.person] end, k.id, app.work_state(j, k)
      from j join public.task_work k on k.task = j.id and k.handed_at is not null and k.team is null
     where app.for_team(j) or k.person is null
  )
  select u.* from units u, j
   where task_units.viewer is null or app.edits_workshop(task_units.viewer, j.workshop)
      or (u.team is not null and app.checks_team(task_units.viewer, u.team))
      or exists (select 1 from unnest(u.people) p where app.checks_person(task_units.viewer, j.workshop, p));
$$;

create function app.unit_counts(t uuid, viewer uuid default null)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('of', count(*),
    'handed', count(*) filter (where u.state in ('handed', 'done')),
    'to_check', count(*) filter (where u.state = 'handed'),
    'done', count(*) filter (where u.state = 'done'))
    from app.task_units(unit_counts.t, unit_counts.viewer) u;
$$;

-- Hand-ins waiting for someone to check them, of a workshop or of one team.
create function app.to_check(viewer uuid, w uuid, team uuid default null)
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select count(*)::int
    from public.workshop_tasks t, app.task_units(t.id, to_check.viewer) u
   where t.workshop = to_check.w and u.state = 'handed'
     and (to_check.team is null or u.team = to_check.team
          or exists (select 1 from public.workshop_places l join public.workshop_applications a on a.id = l.application
                      where l.team = to_check.team and a.person = u.person));
$$;

-- What the task or the job shows its files from: only those sent for this workshop.
create function app.task_attached(w uuid, files jsonb)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if task_attached.files is null or jsonb_typeof(task_attached.files) = 'null' then
    return '[]'::jsonb;
  end if;
  if not app.valid_attached(task_attached.files) or exists (
      select 1 from jsonb_array_elements(task_attached.files) b
       where b ? 'file' and not exists (select 1 from public.workshop_task_files f
                                         where f.workshop = task_attached.w and f.task is null and f.file = (b ->> 'file')::uuid)) then
    raise exception 'Files that were not sent for this workshop' using errcode = '22023';
  end if;
  return task_attached.files;
end;
$$;

create function app.task_body(body jsonb)
returns jsonb
language plpgsql
immutable
set search_path = ''
as $$
begin
  if task_body.body is null or jsonb_typeof(task_body.body) = 'null' then
    return '[]'::jsonb;
  end if;
  if not app.valid_blocks(task_body.body) or jsonb_path_exists(task_body.body, '$[*].file') then
    raise exception 'Not a text the app knows' using errcode = '22023';
  end if;
  return task_body.body;
end;
$$;

-- 'YYYY-MM-DD"T"HH24:MI', the club's time.
create function app.from_clock(at text)
returns timestamptz
language plpgsql
stable
set search_path = ''
as $$
begin
  if nullif(btrim(from_clock.at), '') is null then
    return null;
  end if;
  if from_clock.at !~ '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$' then
    raise exception 'Not a date and time' using errcode = '22023';
  end if;
  return replace(from_clock.at, 'T', ' ')::timestamp at time zone 'Africa/Algiers';
exception
  when datetime_field_overflow or invalid_datetime_format then
    raise exception 'Not a date and time' using errcode = '22023';
end;
$$;

-- A note in Inbox about a task or a team's job: new, reopened, done or job.
create function app.task_note(people uuid[], what text, w uuid, task uuid, more jsonb default '{}')
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  insert into public.inbox_notes (person, kind, data)
  select distinct p.id, 'task', jsonb_strip_nulls(jsonb_build_object('what', task_note.what, 'workshop', task_note.w,
           'task', t.id, 'title', t.title, 'n', app.task_number(t), 'due', app.clock(t.closes_at),
           'by', (select auth.uid()))) || jsonb_strip_nulls(task_note.more)
    from unnest(task_note.people) x
    join public.profiles p on p.id = x and p.closed_at is null
    left join public.workshop_tasks t on t.id = task_note.task
   where p.id is distinct from (select auth.uid());
$$;

create or replace function app.note_type(kind text)
returns text
language sql
immutable
set search_path = ''
as $$
  select case when kind in ('result', 'reminder', 'seat', 'workshop_message', 'task') then 'applied' end
$$;

do $do$
declare
  f regprocedure;
begin
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where n.nspname = 'app' and p.proname in ('instructs', 'checks_team', 'checks_person', 'checks_some', 'manages_task',
              'clock', 'is_over', 'for_team', 'work_state', 'task_standing', 'learning_record', 'task_number', 'name_of',
              'team_words', 'task_line', 'work_words', 'task_units', 'unit_counts', 'to_check', 'task_attached', 'task_body',
              'from_clock', 'task_note') loop
    execute format('revoke all on function %s from public, anon, authenticated', f);
  end loop;
end;
$do$;
