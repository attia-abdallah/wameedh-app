-- P6.19 The project space (R65): a project's tasks, handed in once for everyone each is for
-- and checked by its mentor, its team, and leaving it.
-- * A task is for everyone on the project or for some of them, and has one hand-in.
-- * After its day it is still taken, and says it was late.
-- * What is put together stays here, so two people fill it from their own phones.
-- Errors: P0002 (no such project, task or person), 42501, 22023, 23505 (on a project already,
-- no place), 55000 (it can't be handed in, or checked, now).

create table public.project_tasks (
  id uuid primary key default app.uuid_v7(),
  project uuid not null references public.projects (id) on delete cascade,
  title text not null check (length(btrim(title)) between 1 and 160),
  body jsonb not null default '[]' check (app.valid_blocks(body) and not jsonb_path_exists(body, '$[*].file')),
  files jsonb not null default '[]' check (app.valid_attached(files)),
  -- Kept apart from the list of people, so that its last person leaving never gives it to all.
  for_all boolean not null default true,
  due_at timestamptz,
  made_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  draft_files jsonb not null default '[]' check (app.valid_attached(draft_files)),
  draft_note text check (length(draft_note) <= 4000),
  work_files jsonb not null default '[]' check (app.valid_attached(work_files)),
  note text,
  handed_at timestamptz,
  handed_by uuid references public.profiles (id) on delete set null,
  late boolean not null default false,
  -- Handed in, and opened again by who checked it.
  again boolean not null default false,
  done_at timestamptz,
  checked_by uuid references public.profiles (id) on delete set null,
  comment text check (length(comment) between 1 and 2000)
);
create index project_tasks_project on public.project_tasks (project);
create index project_tasks_made_by on public.project_tasks (made_by);
create index project_tasks_handed_by on public.project_tasks (handed_by);
create index project_tasks_checked_by on public.project_tasks (checked_by);
create trigger project_tasks_audit after insert or delete on public.project_tasks for each row execute function app.audit();
comment on table public.project_tasks is 'P6.19: the tasks of a project, with what is handed in for each.';

create table public.project_task_people (
  task uuid not null references public.project_tasks (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  primary key (task, person)
);
create index project_task_people_person on public.project_task_people (person);
comment on table public.project_task_people is 'P6.19: who a task is for, when it isn''t for everyone.';

create table public.project_task_files (
  file uuid primary key references public.files (id) on delete cascade,
  project uuid not null references public.projects (id) on delete cascade,
  -- The task it is work for; none: it goes with a task itself.
  task uuid references public.project_tasks (id) on delete cascade,
  sent_at timestamptz not null default now()
);
create index project_task_files_project on public.project_task_files (project);
create index project_task_files_task on public.project_task_files (task);
comment on table public.project_task_files is 'P6.19: the files sent for a project''s tasks and hand-ins.';

alter table public.project_tasks enable row level security;
alter table public.project_task_people enable row level security;
alter table public.project_task_files enable row level security;
revoke all on public.project_tasks, public.project_task_people, public.project_task_files from public, anon, authenticated, service_role;

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''project_task_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

-- Who may what ---------------------------------------------------------------------------

-- Inside it: its team, its mentor, and whoever sees or makes every project.
create function app.in_project(person uuid, project uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select in_project.person is not null and exists (select 1 from public.projects p where p.id = in_project.project and p.removed_at is null)
     and (app.on_project(in_project.person, in_project.project) or app.runs_project(in_project.person, in_project.project)
          or coalesce(app.holds(in_project.person, 'projects', false, null), false));
$$;

create function app.does_task(person uuid, t public.project_tasks)
returns boolean language sql stable security definer set search_path = ''
as $$
  select app.on_project(does_task.person, t.project)
     and (t.for_all or exists (select 1 from public.project_task_people x where x.task = t.id and x.person = does_task.person));
$$;

-- open, overdue (still taken), reopened, handed, done: the words of the learning space.
create function app.project_task_state(t public.project_tasks)
returns text language sql stable set search_path = ''
as $$
  select case when t.done_at is not null then 'done' when t.handed_at is not null and not t.again then 'handed'
              when t.again then 'reopened' when app.is_over(t.due_at) then 'overdue' else 'open' end;
$$;

create function app.the_project_task(viewer uuid, task uuid)
returns public.project_tasks language plpgsql stable security definer set search_path = ''
as $$
declare
  t public.project_tasks;
begin
  select * into t from public.project_tasks x where x.id = the_project_task.task;
  if t.id is null or not coalesce(app.in_project(the_project_task.viewer, t.project), false) then
    raise exception 'No such task' using errcode = 'P0002';
  end if;
  return t;
end;
$$;

create function app.project_task_line(viewer uuid, t public.project_tasks)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('id', t.id, 'title', t.title, 'state', app.project_task_state(t),
    'due', app.clock(t.due_at), 'at', app.clock(t.handed_at), 'late', nullif(t.late, false), 'done_at', app.clock(t.done_at),
    'everyone', nullif(t.for_all, false), 'mine', nullif(app.does_task(project_task_line.viewer, t), false),
    'for_team', nullif(t.for_all or (select count(*) from public.project_task_people x where x.task = t.id) > 1, false),
    'to', case when not t.for_all then (
      select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name) order by p.full_name, p.id)
        from public.project_task_people x join public.profiles p on p.id = x.person where x.task = t.id) end));
$$;

revoke all on function app.in_project(uuid, uuid), app.does_task(uuid, public.project_tasks), app.project_task_state(public.project_tasks),
  app.the_project_task(uuid, uuid), app.project_task_line(uuid, public.project_tasks) from public, anon, authenticated;

-- One unread note of the same thing a project, and a task: two new tasks are two notes.
do $do$
declare
  was text := pg_get_functiondef('app.project_tell(uuid, uuid[], text, jsonb)'::regprocedure);
  old text := 'and n.data ->> ''what'' = project_tell.what';
begin
  if (length(was) - length(replace(was, old, ''))) / length(old) <> 1 then raise exception 'project_tell isn''t as expected'; end if;
  execute replace(was, old, old || ' and n.data ->> ''task'' is not distinct from project_tell.more ->> ''task''');
end;
$do$;

-- Reading --------------------------------------------------------------------------------

-- Your project says what comes next; its mentor, how many hand-ins wait.
create or replace function app.project_row(viewer uuid, p public.projects)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.name, 'about', app.project_words(p.objective),
    'mentor', app.task_who(p.mentor), 'looking', p.looking, 'places', p.places, 'left', app.project_left(p),
    'hidden_on', app.at_day(p.hidden_at), 'show_team', case when p.show_team then true end,
    'people', (select nullif(count(*), 0) from public.project_people x where x.project = p.id),
    'mine', case when p.mentor = viewer or app.on_project(viewer, p.id) then true end,
    'next', case when p.mentor = viewer or app.on_project(viewer, p.id) then (
      select jsonb_strip_nulls(jsonb_build_object('title', t.title, 'due', app.clock(t.due_at))) from public.project_tasks t
       where t.project = p.id and (t.handed_at is null or t.again) and (p.mentor = viewer or app.does_task(viewer, t))
       order by t.due_at nulls last, t.created_at, t.id limit 1) end));
$$;

create function public.project_space(project uuid)
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  p public.projects;
  runs boolean;
begin
  select * into p from public.projects x where x.id = project_space.project;
  if p.id is null or not coalesce(app.in_project(me, p.id), false) then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  runs := app.runs_project(me, p.id);
  return jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.name, 'now', app.clock(now()), 'mentor', app.task_who(p.mentor),
    'runs', nullif(runs, false), 'inside', nullif(app.on_project(me, p.id), false), 'started', app.at_day(p.created_at),
    'repository', p.repository, 'left', app.project_left(p),
    'waiting', case when runs then (select nullif(count(*), 0) from public.project_requests r where r.project = p.id and r.status = 'waiting') end,
    'limits', jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))) || jsonb_build_object(
    'objective', p.objective, 'parts', p.parts,
    'team', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', q.id, 'name', q.full_name, 'part', x.part)) order by x.joined_at, q.id)
                        from public.project_people x join public.profiles q on q.id = x.person where x.project = p.id), '[]'::jsonb),
    -- What is left to do first, the soonest at the top; then what waits for the mentor; then the last validated.
    'tasks', coalesce((select jsonb_agg(app.project_task_line(me, t) order by
                         case app.project_task_state(t) when 'handed' then 1 when 'done' then 2 else 0 end,
                         case when t.done_at is null and (t.handed_at is null or t.again) then t.due_at end nulls last,
                         coalesce(t.done_at, t.handed_at) desc nulls last, t.created_at, t.id)
                         from public.project_tasks t where t.project = p.id), '[]'::jsonb));
end;
$$;
comment on function public.project_space(uuid) is 'P6.19: a project from the inside: its tasks, its team and what it is.';

-- `may`: the reader can hand it in now. Everyone inside reads the work once it is handed in;
-- what is being put together, only who does it.
create function public.project_task_page(task uuid)
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.project_tasks := app.the_project_task(me, project_task_page.task);
  state text := app.project_task_state(t);
  mine boolean := app.does_task(me, t);
  open boolean := app.project_task_state(t) in ('open', 'overdue', 'reopened');
begin
  return app.project_task_line(me, t) || jsonb_strip_nulls(jsonb_build_object(
    'project', t.project, 'name', (select p.name from public.projects p where p.id = t.project), 'now', app.clock(now()),
    'runs', nullif(app.runs_project(me, t.project), false), 'may', nullif(mine and open, false),
    'body', nullif(t.body, '[]'::jsonb), 'files', app.session_attached(t.files),
    'work', case when t.handed_at is not null then jsonb_strip_nulls(jsonb_build_object('files', app.session_attached(t.work_files),
       'note', t.note, 'by', app.name_of(t.handed_by), 'comment', t.comment, 'done_by', app.name_of(t.checked_by), 'done_at', app.clock(t.done_at))) end,
    'draft', case when mine and open then jsonb_strip_nulls(jsonb_build_object('files', app.session_attached(t.draft_files), 'note', t.draft_note)) end,
    'limits', jsonb_strip_nulls(jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))));
end;
$$;
comment on function public.project_task_page(uuid) is 'P6.19: one task of a project, as the person asking has it.';

-- Writing --------------------------------------------------------------------------------

-- The task's row, locked, for who does it, while it can be handed in.
create function app.my_project_task(viewer uuid, task uuid)
returns public.project_tasks language plpgsql volatile security definer set search_path = ''
as $$
declare
  t public.project_tasks := app.the_project_task(my_project_task.viewer, my_project_task.task);
begin
  if not app.does_task(my_project_task.viewer, t) then
    raise exception 'Not a task of theirs' using errcode = '42501';
  end if;
  select * into t from public.project_tasks x where x.id = t.id for update;
  if t.id is null or app.project_task_state(t) not in ('open', 'overdue', 'reopened') then
    raise exception 'It can''t be handed in now' using errcode = '55000';
  end if;
  return t;
end;
$$;

create function public.change_project_work(task uuid, add jsonb default '[]', remove text[] default '{}', note text default null)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.project_tasks := app.my_project_task(me, change_project_work.task);
  now_is jsonb;
begin
  if not app.valid_attached(coalesce(change_project_work.add, '[]')) or length(change_project_work.note) > 4000 or exists (
      select 1 from jsonb_array_elements(change_project_work.add) b
       where b ? 'file' and not exists (select 1 from public.project_task_files p join public.files f on f.id = p.file
                                         where p.task = t.id and p.file = (b ->> 'file')::uuid and f.owner = me)) then
    raise exception 'Not files sent for this task' using errcode = '22023';
  end if;
  select coalesce(jsonb_agg(a.v order by a.n), '[]'::jsonb) into now_is
    from (select o.v, o.n from jsonb_array_elements(t.draft_files) with ordinality o (v, n)
           where not coalesce(o.v ->> 'file', o.v ->> 'link') = any (coalesce(change_project_work.remove, '{}'))
          union all
          select a.v, 1000 + a.n from jsonb_array_elements(coalesce(change_project_work.add, '[]')) with ordinality a (v, n)
           where not exists (select 1 from jsonb_array_elements(t.draft_files) o
                              where coalesce(o ->> 'file', o ->> 'link') = coalesce(a.v ->> 'file', a.v ->> 'link'))) a;
  if jsonb_array_length(now_is) > 50 then
    raise exception 'Too many files' using errcode = '22023';
  end if;
  update public.project_tasks x set draft_files = now_is,
         draft_note = case when change_project_work.note is null then x.draft_note else nullif(btrim(change_project_work.note), '') end
   where x.id = t.id;
  return public.project_task_page(t.id);
end;
$$;
comment on function public.change_project_work(uuid, jsonb, text[], text) is 'P6.19: what is put together for a task before it is handed in.';

create function public.hand_in_project_task(task uuid)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.project_tasks := app.my_project_task(me, hand_in_project_task.task);
begin
  if t.draft_files = '[]' and t.draft_note is null then
    raise exception 'Nothing to hand in' using errcode = '22023';
  end if;
  update public.project_tasks x set work_files = t.draft_files, note = t.draft_note, draft_files = '[]', draft_note = null,
         handed_at = now(), handed_by = me, late = app.is_over(t.due_at) and not t.again, again = false, done_at = null, checked_by = null, comment = null
   where x.id = t.id;
  perform app.project_tell(t.project, array(select p.mentor from public.projects p where p.id = t.project and p.mentor is not null), 'handed',
                           jsonb_build_object('task', t.id, 'title', t.title));
  return public.project_task_page(t.id);
end;
$$;
comment on function public.hand_in_project_task(uuid) is 'P6.19: hands a task in, for everyone it is for.';

create function app.must_run_project(project uuid)
returns uuid language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not exists (select 1 from public.projects p where p.id = must_run_project.project and p.removed_at is null) then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  if not app.runs_project(me, must_run_project.project) then
    raise exception 'That is its mentor''s' using errcode = '42501';
  end if;
  return me;
end;
$$;

-- Validated, or opened again with what is missing: the work goes back to be changed.
create function public.check_project_task(task uuid, good boolean, comment text default null)
returns void language plpgsql volatile security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.project_tasks := app.the_project_task(me, check_project_task.task);
  said text := nullif(btrim(coalesce(check_project_task.comment, '')), '');
begin
  perform app.must_run_project(t.project);
  if length(said) > 2000 or check_project_task.good is null then
    raise exception 'Too long a comment' using errcode = '22023';
  end if;
  select * into t from public.project_tasks x where x.id = t.id for update;
  if app.project_task_state(t) <> 'handed' and (check_project_task.good or app.project_task_state(t) <> 'done') then
    raise exception 'Nothing to check' using errcode = '55000';
  end if;
  update public.project_tasks x set checked_by = me, comment = said,
         done_at = case when check_project_task.good then now() end, again = not check_project_task.good,
         draft_files = case when check_project_task.good then x.draft_files else x.work_files end,
         draft_note = case when check_project_task.good then x.draft_note else x.note end
   where x.id = t.id;
  perform app.project_tell(t.project, array(select x.person from public.project_people x where x.project = t.project and app.does_task(x.person, t)),
    case when check_project_task.good then 'validated' else 'reopened' end,
    jsonb_strip_nulls(jsonb_build_object('task', t.id, 'title', t.title, 'body', said)));
end;
$$;
comment on function public.check_project_task(uuid, boolean, text) is 'P6.19: a hand-in is validated, or opened again.';

-- { id?, title, body, files, to (nobody: everyone), due }.
create function public.save_project_task(project uuid, task jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := app.must_run_project(save_project_task.project);
  known uuid := nullif(save_project_task.task ->> 'id', '')::uuid;
  ids uuid[] := array(select distinct x::uuid from jsonb_array_elements_text(
    case when jsonb_typeof(save_project_task.task -> 'to') = 'array' then save_project_task.task -> 'to' else '[]' end) x);
  was public.project_tasks;
  now_is public.project_tasks;
  told uuid[] := '{}';
  the_files jsonb := case when jsonb_typeof(save_project_task.task -> 'files') = 'array' then save_project_task.task -> 'files' else '[]' end;
begin
  if length(btrim(coalesce(save_project_task.task ->> 'title', ''))) not between 1 and 160 then
    raise exception 'A task needs a title' using errcode = '22023';
  end if;
  if known is not null then
    select * into was from public.project_tasks t where t.id = known and t.project = save_project_task.project for update;
    if was.id is null then
      raise exception 'No such task' using errcode = 'P0002';
    end if;
    told := array(select x.person from public.project_people x where x.project = was.project and app.does_task(x.person, was));
  end if;
  if exists (select 1 from unnest(ids) i where not app.on_project(i, save_project_task.project)
               -- Chosen before, and not on it any more: they stay in the list.
               and not exists (select 1 from public.project_task_people x where x.task = known and x.person = i)) then
    raise exception 'Not people of this project' using errcode = '22023';
  end if;
  if not app.valid_attached(the_files) or exists (select 1 from jsonb_array_elements(the_files) b
       where b ? 'file' and not exists (select 1 from public.project_task_files f
                                         where f.project = save_project_task.project and f.task is null and f.file = (b ->> 'file')::uuid)) then
    raise exception 'Files that were not sent for this project' using errcode = '22023';
  end if;
  if known is null then
    insert into public.project_tasks (project, title, made_by) values (save_project_task.project, btrim(save_project_task.task ->> 'title'), me)
    returning id into known;
  end if;
  delete from public.project_task_people x where x.task = known;
  insert into public.project_task_people (task, person) select known, i from unnest(ids) i;
  update public.project_tasks t set title = btrim(save_project_task.task ->> 'title'), body = app.task_body(save_project_task.task -> 'body'),
         files = the_files, for_all = cardinality(ids) = 0, due_at = app.from_clock(save_project_task.task ->> 'due')
   where t.id = known returning * into now_is;
  if app.project_task_state(now_is) in ('open', 'overdue') then
    perform app.project_tell(now_is.project, array(select x.person from public.project_people x
        where x.project = now_is.project and app.does_task(x.person, now_is) and x.person <> all (told)), 'task',
      jsonb_strip_nulls(jsonb_build_object('task', now_is.id, 'title', now_is.title, 'due', app.clock(now_is.due_at))));
  end if;
  return known;
end;
$$;
comment on function public.save_project_task(uuid, jsonb) is 'P6.19: makes a task or changes one; who it is new for gets a note.';

-- Leaving, or taken off: what wasn't handed in stops being theirs.
create function app.out_of_project(project uuid, person uuid)
returns void language plpgsql volatile security definer set search_path = ''
as $$
begin
  delete from public.project_people x where x.project = out_of_project.project and x.person = out_of_project.person;
  if not found then
    raise exception 'Not on this project' using errcode = 'P0002';
  end if;
  delete from public.project_task_people x using public.project_tasks t
   where t.id = x.task and t.project = out_of_project.project and x.person = out_of_project.person and (t.handed_at is null or t.again);
end;
$$;

create function public.leave_project(project uuid)
returns void language plpgsql volatile security definer set search_path = ''
as $$
begin
  if (select auth.uid()) is null then
    raise exception 'Not on this project' using errcode = 'P0002';
  end if;
  perform app.out_of_project(leave_project.project, (select auth.uid()));
  perform app.project_tell(leave_project.project, array(select p.mentor from public.projects p where p.id = leave_project.project and p.mentor is not null), 'left');
end;
$$;
comment on function public.leave_project(uuid) is 'P6.19: I leave it; its mentor gets a note, and what I handed in stays.';

create function public.project_mate_off(project uuid, person uuid)
returns void language plpgsql volatile security definer set search_path = ''
as $$
begin
  perform app.must_run_project(project_mate_off.project);
  perform app.out_of_project(project_mate_off.project, project_mate_off.person);
  perform app.project_tell(project_mate_off.project, array[project_mate_off.person], 'off');
end;
$$;
comment on function public.project_mate_off(uuid, uuid) is 'P6.19: the mentor takes somebody off the team.';

-- Added by its mentor, without asking; or the part of somebody who is on it.
create function public.project_mate(project uuid, person uuid, part text default null)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := app.must_run_project(project_mate.project);
  p public.projects;
  the_part text := nullif(btrim(coalesce(project_mate.part, '')), '');
begin
  if length(the_part) > 120 then
    raise exception 'Too long' using errcode = '22023';
  end if;
  select * into p from public.projects x where x.id = project_mate.project for update;
  update public.project_people x set part = the_part where x.project = p.id and x.person = project_mate.person;
  if found then
    return;
  end if;
  perform 1 from public.profiles x where x.id = project_mate.person and x.closed_at is null for update;
  if not found then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  if p.mentor is not distinct from project_mate.person or app.project_left(p) = 0 or app.project_of(project_mate.person) is not null then
    raise exception 'No place, or on a project already' using errcode = '23505';
  end if;
  insert into public.project_people (project, person, part, added_by) values (p.id, project_mate.person, the_part, me);
  update public.project_requests x set status = case when x.project = p.id then 'accepted' else 'withdrawn' end,
         answered_by = case when x.project = p.id then me end, answered_at = now()
   where x.person = project_mate.person and x.status = 'waiting';
  perform app.project_tell(p.id, array[project_mate.person], 'added');
end;
$$;
comment on function public.project_mate(uuid, uuid, text) is 'P6.19: the mentor adds somebody, or writes the part they do.';

revoke all on function app.my_project_task(uuid, uuid), app.must_run_project(uuid), app.out_of_project(uuid, uuid) from public, anon, authenticated;
revoke all on function public.project_space(uuid), public.project_task_page(uuid), public.change_project_work(uuid, jsonb, text[], text),
  public.hand_in_project_task(uuid), public.check_project_task(uuid, boolean, text), public.save_project_task(uuid, jsonb),
  public.leave_project(uuid), public.project_mate_off(uuid, uuid), public.project_mate(uuid, uuid, text) from public, anon;
grant execute on function public.project_space(uuid), public.project_task_page(uuid), public.change_project_work(uuid, jsonb, text[], text),
  public.hand_in_project_task(uuid), public.check_project_task(uuid, boolean, text), public.save_project_task(uuid, jsonb),
  public.leave_project(uuid), public.project_mate_off(uuid, uuid), public.project_mate(uuid, uuid, text) to authenticated;

-- The functions below are the server's: it says who is asking ------------------------------

create function app.project_file_kept(file uuid, project uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select exists (select 1 from public.project_tasks t cross join lateral (select jsonb_build_array(jsonb_build_object('file', project_file_kept.file)) as v) one
                  where t.project = project_file_kept.project and (t.files @> one.v or t.draft_files @> one.v or t.work_files @> one.v));
$$;

create function app.sends_project_file(viewer uuid, project uuid, task uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select exists (select 1 from public.projects p where p.id = sends_project_file.project and p.removed_at is null)
     and case when sends_project_file.task is null then app.runs_project(viewer, sends_project_file.project)
              else exists (select 1 from public.project_tasks t where t.id = sends_project_file.task and t.project = sends_project_file.project
                              and app.does_task(viewer, t) and app.project_task_state(t) in ('open', 'overdue', 'reopened')) end;
$$;
revoke all on function app.project_file_kept(uuid, uuid), app.sends_project_file(uuid, uuid, uuid) from public, anon, authenticated;

create function public.project_task_file_place(viewer uuid, project uuid, task uuid default null)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('name', p.name,
           'title', (select t.title from public.project_tasks t where t.id = project_task_file_place.task and t.project = p.id),
           'pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))
    from public.projects p
   where p.id = project_task_file_place.project and app.sends_project_file(project_task_file_place.viewer, p.id, project_task_file_place.task);
$$;
comment on function public.project_task_file_place(uuid, uuid, uuid) is 'P6.19: where a file goes and how big it may be; the server asks.';

create function public.project_task_file_add(viewer uuid, project uuid, task uuid, file jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
declare
  made uuid;
begin
  if not coalesce(app.sends_project_file(viewer, project_task_file_add.project, project_task_file_add.task), false) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (project_task_file_add.file ->> 'drive_id', project_task_file_add.file ->> 'name', project_task_file_add.file ->> 'mime',
          (project_task_file_add.file ->> 'size')::bigint, 'project_task_file', viewer)
  returning id into made;
  insert into public.project_task_files (file, project, task) values (made, project_task_file_add.project, project_task_file_add.task);
  return made;
end;
$$;
comment on function public.project_task_file_add(uuid, uuid, uuid, jsonb) is 'P6.19: records a file that was sent; the server asks.';

-- One's own; a task's and what was handed in, for everyone inside; what is being put
-- together, for who does it.
create function public.project_task_file_opens(viewer uuid, file uuid)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'name', f.name))
    from public.project_task_files p
    join public.files f on f.id = p.file
    cross join lateral (select jsonb_build_array(jsonb_build_object('file', p.file)) as v) one
   where p.file = project_task_file_opens.file and project_task_file_opens.viewer is not null
     and (f.owner = project_task_file_opens.viewer
       or (coalesce(app.in_project(project_task_file_opens.viewer, p.project), false) and exists (
             select 1 from public.project_tasks t where t.project = p.project
                and (t.files @> one.v or t.work_files @> one.v or (t.draft_files @> one.v and app.does_task(project_task_file_opens.viewer, t))))));
$$;
comment on function public.project_task_file_opens(uuid, uuid) is 'P6.19: where a file is, for who may open it; the server asks.';

-- As `workshop_task_files_unused`: those nothing has, for the trash; then `gone`.
create function public.project_task_files_unused(viewer uuid, project uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  asked uuid[] := coalesce(project_task_files_unused.files, '{}');
  runs boolean := app.runs_project(viewer, project_task_files_unused.project);
begin
  if not (runs or app.on_project(viewer, project_task_files_unused.project)) then
    return null;
  end if;
  if project_task_files_unused.gone then
    delete from public.files f using public.project_task_files p
     where p.file = f.id and p.project = project_task_files_unused.project and f.id = any (asked)
       and (f.owner = viewer or p.sent_at < now() - interval '7 days' or runs)
       and not app.project_file_kept(f.id, p.project);
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id))
      from (select f.id, f.drive_id from public.project_task_files p join public.files f on f.id = p.file
             where p.project = project_task_files_unused.project
               and ((f.id = any (asked) and (f.owner = viewer or runs)) or p.sent_at < now() - interval '7 days')
               and not app.project_file_kept(f.id, p.project)
             order by p.sent_at limit 50) u), '[]'::jsonb);
end;
$$;
comment on function public.project_task_files_unused(uuid, uuid, uuid[], boolean) is 'P6.19: files that go to the Drive''s trash; the server asks.';

-- Its files first, then `gone`: the task and its hand-in. Null: not theirs to delete.
create function public.project_task_delete(viewer uuid, task uuid, gone boolean default false)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  t public.project_tasks;
  sent uuid[];
begin
  select * into t from public.project_tasks x where x.id = project_task_delete.task for update;
  if t.id is null then
    return '[]'::jsonb;
  end if;
  if not coalesce(app.runs_project(viewer, t.project), false) then
    return null;
  end if;
  select coalesce(array_agg(p.file), '{}') into sent
    from public.project_task_files p cross join lateral (select jsonb_build_array(jsonb_build_object('file', p.file)) as v) one
   where p.project = t.project
     and (p.task = t.id or (t.files @> one.v and not exists (
            select 1 from public.project_tasks x where x.id <> t.id and x.project = t.project and x.files @> one.v)));
  if not project_task_delete.gone then
    return coalesce((select jsonb_agg(jsonb_build_object('file', f.drive_id)) from public.files f where f.id = any (sent)), '[]'::jsonb);
  end if;
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer, 'role', 'service_role')::text, true);
  delete from public.project_tasks x where x.id = t.id;
  delete from public.files f where f.id = any (sent);
  return '[]'::jsonb;
end;
$$;
comment on function public.project_task_delete(uuid, uuid, boolean) is 'P6.19: deletes a task once its files are in the Drive''s trash; the server asks.';

do $do$
declare
  f regprocedure;
begin
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where n.nspname = 'public' and p.proname in ('project_task_file_place', 'project_task_file_add', 'project_task_file_opens', 'project_task_files_unused', 'project_task_delete') loop
    execute format('revoke all on function %s from public, anon, authenticated', f);
    execute format('grant execute on function %s to service_role', f);
  end loop;
end;
$do$;

-- The audit log: a task made, a task deleted.
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('when ''project_people'' then (select', 'when ''project_tasks'' then concat_ws('', '', coalesce(l.new, l.old) ->> ''title'', (select j.name from public.projects j where j.id = (coalesce(l.new, l.old) ->> ''project'')::uuid))
          when ''project_people'' then (select'),
    ('when l.subject = ''project_people'' and l.action = ''insert'' then ''project_joined''',
     'when l.subject = ''project_tasks'' and l.action = ''insert'' then ''project_task_made''
        when l.subject = ''project_tasks'' and l.action = ''delete'' then ''project_task_deleted''
        when l.subject = ''project_people'' and l.action = ''insert'' then ''project_joined''')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
