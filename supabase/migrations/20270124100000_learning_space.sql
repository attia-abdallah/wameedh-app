-- P3.01 to P3.07: what the learning space, the tasks, the hand-ins and My team read and
-- write, on the tables of 20270110110000. The functions of the server (files on the Drive)
-- are at the end.

-- Accepted, told so, and the workshop is posted.
create function app.learns(viewer uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.workshop_applications a join public.workshops x on x.id = a.workshop and x.published_at is not null
     where a.workshop = learns.w and a.person = learns.viewer and a.status = 'accepted' and a.answered_at is not null);
$$;

-- The posted workshop, for who is in it or helps to run it.
create function app.must_learn(w uuid)
returns public.workshops
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  found_it public.workshops;
begin
  select * into found_it from public.workshops x where x.id = must_learn.w and x.published_at is not null;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if me is null or not (app.learns(me, w) or coalesce(app.helps_run(me, w), false)) then
    raise exception 'The learning space is for who takes part' using errcode = '42501';
  end if;
  return found_it;
end;
$$;

create function app.must_check(w uuid)
returns public.workshops
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  found_it public.workshops;
begin
  select * into found_it from public.workshops x where x.id = must_check.w and x.published_at is not null;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not coalesce(app.checks_some((select auth.uid()), w), false) then
    raise exception 'Tasks are for who edits the workshop, teaches it or mentors a team' using errcode = '42501';
  end if;
  return found_it;
end;
$$;

create function app.task_must(task uuid)
returns public.workshop_tasks
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  t public.workshop_tasks;
begin
  select x.* into t from public.workshop_tasks x join public.workshops w on w.id = x.workshop and w.published_at is not null
   where x.id = task_must.task;
  if not found then
    raise exception 'No such task' using errcode = 'P0002';
  end if;
  return t;
end;
$$;

-- The tasks `viewer` sees, each as a line. For someone taking part, how it stands for them;
-- for who runs the workshop, only whether it is open. `only_session`: that session's.
create function app.task_lines(viewer uuid, w uuid, only_session uuid default null, only_team uuid default null)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(x.line order by x.position, x.id), '[]'::jsonb) from (
    select t.id, t.position, app.task_line(t, s.state, k, s.team) as line
      from app.task_standing(task_lines.w, null, task_lines.viewer) s
      join public.workshop_tasks t on t.id = s.task
      left join public.task_work k on k.id = s.work
     where app.learns(task_lines.viewer, task_lines.w)
       and (task_lines.only_session is null or t.session = task_lines.only_session)
       and (task_lines.only_team is null or (t.scope = 'teams' and s.team = task_lines.only_team))
    union all
    select t.id, t.position, app.task_line(t, app.work_state(t, null), null,
             (select f.team from public.workshop_task_for f where f.task = t.id and f.team is not null order by f.id limit 1))
      from public.workshop_tasks t
     where t.workshop = task_lines.w and not app.learns(task_lines.viewer, task_lines.w)
       and (task_lines.only_session is null or t.session = task_lines.only_session)
       and (task_lines.only_team is null or (t.scope = 'teams' and (t.every_team or exists (
              select 1 from public.workshop_task_for f where f.task = t.id and f.team = task_lines.only_team))))
       and (t.scope = 'all' or app.works_on(task_lines.viewer, t.workshop)
            or exists (select 1 from app.task_units(t.id, task_lines.viewer)))) x;
$$;

-- A session as this person has it: their group may meet at another time, or in another room.
create function app.session_line(s public.workshop_sessions, viewer uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
           'id', s.id,
           'n', (select count(*) from public.workshop_sessions x where x.workshop = s.workshop and (x.position, x.id) <= (s.position, s.id)),
           'title', s.title, 'day', coalesce(t.day, s.day), 'ends_day', case when t.day is null then s.ends_day end,
           'starts', to_char(coalesce(t.starts, s.starts), 'HH24:MI'),
           'room', coalesce(g.room, s.room, w.default_room),
           'begun', nullif(coalesce(app.starts_at(coalesce(t.day, s.day), coalesce(t.starts, s.starts)) <= now(), false), false)))
    from public.workshops w
    left join public.workshop_applications a on a.workshop = w.id and a.person = session_line.viewer and a.status = 'accepted'
    left join public.workshop_places l on l.application = a.id
    left join public.workshop_groups g on g.id = l.grp
    left join public.workshop_group_times t on t.grp = g.id and t.session = s.id
   where w.id = s.workshop;
$$;

create function public.learning_space(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops := app.must_learn(learning_space.workshop);
begin
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'slug', w.slug, 'now', app.clock(now()),
    'runs', nullif(not app.learns(me, w.id), false),
    -- R38: a small GitHub logo, when a session links to a repository.
    'repo', (select f.v ->> 'link' from public.workshop_sessions s, jsonb_array_elements(s.files) with ordinality f (v, n)
              where s.workshop = w.id and f.v ->> 'link' ~ '^https?://(www\.)?github\.com/[^/?#]+/[^/?#]+'
              order by s.position, f.n limit 1),
    'team', (select app.team_words(l.team) from public.workshop_places l join public.workshop_applications a on a.id = l.application
              where a.workshop = w.id and a.person = me and a.status = 'accepted' and l.team is not null and app.learns(me, w.id)),
    'mentors', (select jsonb_agg(app.team_words(t.id) || jsonb_build_object('to_check', app.to_check(me, w.id, t.id)) order by t.position)
                  from public.workshop_teams t where t.workshop = w.id and t.mentor = me))) || jsonb_build_object(
    'sessions', coalesce((select jsonb_agg(app.session_line(s, me) order by s.position, s.id)
                            from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'tasks', app.task_lines(me, w.id));
end;
$$;
comment on function public.learning_space(uuid) is 'P3.01: a workshop''s sessions and tasks, for who takes part or helps to run it.';

create function public.learning_session(session uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  s public.workshop_sessions;
  w public.workshops;
begin
  select * into s from public.workshop_sessions x where x.id = learning_session.session;
  if not found then
    raise exception 'No such session' using errcode = 'P0002';
  end if;
  w := app.must_learn(s.workshop);
  return app.session_line(s, me) || jsonb_strip_nulls(jsonb_build_object(
    'workshop', w.id, 'name', w.name, 'prepare', s.prepare,
    'body', nullif(s.body, '[]'::jsonb), 'files', app.session_attached(s.files))) || jsonb_build_object(
    'tasks', app.task_lines(me, w.id, s.id));
end;
$$;
comment on function public.learning_session(uuid) is 'P3.07: one session: its text, its files and its tasks.';

-- P3.02. `may` is whether something can be handed in now; `draft` what is there to hand in.
create function public.workshop_task_page(task uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(workshop_task_page.task);
  w public.workshops := app.must_learn(t.workshop);
  standing text;
  in_team uuid;
  on_work uuid;
  k public.task_work;
  runs boolean := not app.learns(me, w.id);
begin
  if runs then
    if not (t.scope = 'all' or app.works_on(me, w.id) or exists (select 1 from app.task_units(t.id, me))) then
      raise exception 'Not a task of theirs' using errcode = '42501';
    end if;
  else
    select s.state, s.team, s.work into standing, in_team, on_work from app.task_standing(w.id, t.id, me) s;
    if not found then
      raise exception 'Not a task of theirs' using errcode = '42501';
    end if;
    select * into k from public.task_work x where x.id = on_work;
  end if;
  return app.task_line(t, coalesce(standing, app.work_state(t, null)), k, in_team)
    || jsonb_strip_nulls(jsonb_build_object(
    'workshop', w.id, 'name', w.name, 'now', app.clock(now()), 'runs', nullif(runs, false),
    'session_n', (select count(*) from public.workshop_sessions x join public.workshop_sessions s on s.id = t.session
                   where x.workshop = s.workshop and (x.position, x.id) <= (s.position, s.id) having count(*) > 0),
    'body', nullif(t.body, '[]'::jsonb), 'files', app.session_attached(t.files),
    'may', nullif(coalesce(standing in ('open', 'overdue', 'reopened'), false), false),
    'work', case when k.handed_at is not null then app.work_words(k) end,
    'draft', case when standing in ('open', 'overdue', 'reopened') and k.id is not null then jsonb_strip_nulls(jsonb_build_object(
      'files', app.session_attached(k.draft_files), 'note', k.draft_note)) end,
    'limits', jsonb_strip_nulls(jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))));
end;
$$;
comment on function public.workshop_task_page(uuid) is 'P3.02: a task as the person asking has it, with their work or their team''s.';

-- The row their work is in, made when it isn't there yet, locked. Refuses when nothing can
-- be handed in.
create function app.my_work(viewer uuid, t public.workshop_tasks)
returns public.task_work
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  s record;
  k public.task_work;
begin
  select * into s from app.task_standing(t.workshop, t.id, my_work.viewer);
  if not found or not app.learns(my_work.viewer, t.workshop) then
    raise exception 'Not a task of theirs' using errcode = '42501';
  end if;
  if s.state not in ('open', 'overdue', 'reopened') then
    raise exception 'It can''t be handed in now' using errcode = '55000';
  end if;
  if s.work is null then
    if app.for_team(t) then
      insert into public.task_work (task, team) values (t.id, s.team) on conflict do nothing;
      select x.* into k from public.task_work x where x.task = t.id and x.team = s.team for update;
    else
      insert into public.task_work (task, person) values (t.id, my_work.viewer) on conflict do nothing;
      select x.* into k from public.task_work x where x.task = t.id and x.person = my_work.viewer for update;
    end if;
  else
    select x.* into k from public.task_work x where x.id = s.work for update;
  end if;
  -- Somebody of the team handed it in meanwhile.
  if app.work_state(t, k) not in ('open', 'overdue', 'reopened') then
    raise exception 'It can''t be handed in now' using errcode = '55000';
  end if;
  return k;
end;
$$;

-- Adds to the draft and takes off it in one go, so two of a team never lose each other's.
-- `remove`: files by their id, links by their address. `note` null: as it was.
create function public.change_work(task uuid, add jsonb default '[]', remove text[] default '{}', note text default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(change_work.task);
  k public.task_work := app.my_work(me, t);
  now_is jsonb;
begin
  if not app.valid_attached(coalesce(change_work.add, '[]')) or length(change_work.note) > 4000 or exists (
      select 1 from jsonb_array_elements(change_work.add) b
       where b ? 'file' and not exists (select 1 from public.workshop_task_files p join public.files f on f.id = p.file
                                         where p.task = t.id and p.file = (b ->> 'file')::uuid and f.owner = me)) then
    raise exception 'Not files sent for this task' using errcode = '22023';
  end if;
  select coalesce(jsonb_agg(a.v order by a.n), '[]'::jsonb) into now_is
    from (select o.v, o.n from jsonb_array_elements(k.draft_files) with ordinality o (v, n)
           where not coalesce(o.v ->> 'file', o.v ->> 'link') = any (coalesce(change_work.remove, '{}'))
          union all
          select a.v, 1000 + a.n from jsonb_array_elements(coalesce(change_work.add, '[]')) with ordinality a (v, n)
           where not exists (select 1 from jsonb_array_elements(k.draft_files) o
                              where coalesce(o ->> 'file', o ->> 'link') = coalesce(a.v ->> 'file', a.v ->> 'link'))) a;
  if jsonb_array_length(now_is) > 50 then
    raise exception 'Too many files' using errcode = '22023';
  end if;
  update public.task_work x
     set draft_files = now_is, draft_note = case when change_work.note is null then x.draft_note else nullif(btrim(change_work.note), '') end
   where x.id = k.id;
  return public.workshop_task_page(t.id);
end;
$$;
comment on function public.change_work(uuid, jsonb, text[], text) is 'P3.02: what I, or my team, put together for a task before handing it in.';

create function public.hand_in(task uuid)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(hand_in.task);
  k public.task_work := app.my_work(me, t);
begin
  if k.draft_files = '[]' and k.draft_note is null then
    raise exception 'Nothing to hand in' using errcode = '22023';
  end if;
  update public.task_work x
     set files = k.draft_files, note = k.draft_note, draft_files = '[]', draft_note = null,
         handed_at = now(), handed_by = me,
         late = app.is_over(t.closes_at) and app.work_state(t, k) <> 'reopened',
         people = case when k.person is not null then array[k.person] else (
           select array_agg(a.person) from public.workshop_places l join public.workshop_applications a on a.id = l.application
            where l.team = k.team and a.status = 'accepted') end,
         reopened_until = null, reopened_by = null, done_at = null, done_by = null, comment = null
   where x.id = k.id;
  return public.workshop_task_page(t.id);
end;
$$;
comment on function public.hand_in(uuid) is 'P3.02: hands my work in, or my team''s. Once (R147).';

-- P3.03: a team, for who is in it and who checks it.
create function public.team_page(team uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  m public.workshop_teams;
  w public.workshops;
begin
  select * into m from public.workshop_teams x where x.id = team_page.team;
  if not found then
    raise exception 'No such team' using errcode = 'P0002';
  end if;
  w := app.must_learn(m.workshop);
  if not (coalesce(app.checks_team(me, m.id), false) or exists (
      select 1 from public.workshop_places l join public.workshop_applications a on a.id = l.application
       where l.team = m.id and a.person = me and a.status = 'accepted')) then
    raise exception 'Not their team' using errcode = '42501';
  end if;
  return app.team_words(m.id) || jsonb_strip_nulls(jsonb_build_object(
    'workshop', w.id, 'body', nullif(m.job_body, '[]'::jsonb), 'files', app.session_attached(m.job_files))) || jsonb_build_object(
    'people', coalesce((
      select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name) order by p.full_name, p.id)
        from public.workshop_places l
        join public.workshop_applications a on a.id = l.application and a.status = 'accepted' and a.answered_at is not null
        join public.profiles p on p.id = a.person and p.closed_at is null
       where l.team = m.id and p.id is distinct from me), '[]'::jsonb),
    'tasks', app.task_lines(me, w.id, null, m.id));
end;
$$;
comment on function public.team_page(uuid) is 'P3.03: my team''s job, files, people and tasks.';

-- P3.06: the people of a team, or of a group, for who checks them.
create function public.my_people(team uuid default null, grp uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  m public.workshop_teams;
  g public.workshop_groups;
  w public.workshops;
begin
  if my_people.team is not null then
    select * into m from public.workshop_teams x where x.id = my_people.team;
    w := app.must_check(m.workshop);
    if not app.checks_team(me, m.id) then
      raise exception 'Not their team' using errcode = '42501';
    end if;
  else
    select * into g from public.workshop_groups x where x.id = my_people.grp;
    w := app.must_check(g.workshop);
    if not (app.edits_workshop(me, w.id) or app.instructs(me, w.id, g.id)) then
      raise exception 'Not their group' using errcode = '42501';
    end if;
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'workshop', w.id, 'name', w.name, 'now', app.clock(now()),
    'team', app.team_words(m.id), 'grp', case when g.id is not null then jsonb_build_object('id', g.id, 'name', g.name, 'room', g.room) end,
    'body', nullif(m.job_body, '[]'::jsonb), 'files', app.session_attached(m.job_files),
    'limits', jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))) || jsonb_build_object(
    'tasks', case when m.id is null then '[]'::jsonb else coalesce((
      select jsonb_agg(app.task_line(t, app.work_state(t, null), null, m.id) || app.unit_counts(t.id, me)
                       || jsonb_build_object('may_edit', app.manages_task(me, t.id)) order by t.position, t.id)
        from public.workshop_tasks t
       where t.workshop = w.id and t.scope = 'teams'
         and (t.every_team or exists (select 1 from public.workshop_task_for f where f.task = t.id and f.team = m.id))), '[]'::jsonb) end,
    'people', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name,
               'tasks', r.tasks, 'did', r.handed_in, 'missed', app.missed(w.id, p.id),
               'signed_at', app.clock(r.signed_at), 'signed_by', app.name_of(r.signed_by))) order by p.full_name, p.id)
        from public.workshop_places l
        join public.workshop_applications a on a.id = l.application and a.status = 'accepted' and a.answered_at is not null
        join public.profiles p on p.id = a.person and p.closed_at is null
        join app.learning_record(w.id, null, false) r on r.person = p.id
       where (m.id is not null and l.team = m.id) or (g.id is not null and l.grp = g.id)), '[]'::jsonb));
end;
$$;
comment on function public.my_people(uuid, uuid) is 'P3.06: my team, or my group: the job, its tasks, and how each person does.';

-- The numbers of the sessions someone was marked absent from, with no reason accepted.
create function app.missed(w uuid, person uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(s.n order by s.n)
    from (select x.id, row_number() over (order by x.position, x.id) as n from public.workshop_sessions x where x.workshop = missed.w) s
    join public.workshop_attendance t on t.session = s.id and t.person = missed.person and t.status = 'absent';
$$;

create function public.save_team_job(team uuid, title text, body jsonb default '[]', files jsonb default '[]')
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  m public.workshop_teams;
  named text := nullif(btrim(save_team_job.title), '');
begin
  select * into m from public.workshop_teams x where x.id = save_team_job.team for update;
  perform app.must_check(m.workshop);
  if not app.checks_team(me, m.id) then
    raise exception 'Not their team' using errcode = '42501';
  end if;
  if length(named) > 160 or (named is null and (coalesce(save_team_job.body, '[]') <> '[]' or coalesce(save_team_job.files, '[]') <> '[]')) then
    raise exception 'A job needs a title' using errcode = '22023';
  end if;
  update public.workshop_teams x
     set job_title = named, job_body = app.task_body(save_team_job.body), job_files = app.task_attached(m.workshop, save_team_job.files)
   where x.id = m.id;
  if m.job_title is null and named is not null then
    perform app.task_note(array(select a.person from public.workshop_places l join public.workshop_applications a on a.id = l.application
                                 where l.team = m.id and a.status = 'accepted' and a.answered_at is not null),
                          'job', m.workshop, null, jsonb_build_object('team', m.id, 'title', named));
  end if;
end;
$$;
comment on function public.save_team_job(uuid, text, jsonb, jsonb) is 'P3.06: what a team works on, by its mentor or an organiser.';

-- P3.04: the tasks of a workshop, everything their editor needs, and what to choose from.
create function public.workshop_tasks(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops := app.must_check(workshop_tasks.workshop);
  all_of_it boolean := app.edits_workshop(me, w.id) or app.instructs(me, w.id, null);
begin
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'now', app.clock(now()), 'may_all', nullif(all_of_it, false),
    'limits', jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))) || jsonb_build_object(
    'groups', coalesce((select jsonb_agg(jsonb_build_object('id', g.id, 'name', g.name) order by g.position)
        from public.workshop_groups g where g.workshop = w.id and (all_of_it or app.instructs(me, w.id, g.id))), '[]'::jsonb),
    'teams', coalesce((select jsonb_agg(app.team_words(t.id) order by g.position nulls first, t.position)
        from public.workshop_teams t left join public.workshop_groups g on g.id = t.grp
       where t.workshop = w.id and app.checks_team(me, t.id)), '[]'::jsonb),
    'sessions', coalesce((select jsonb_agg(app.session_line(s, null) order by s.position, s.id)
        from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'people', coalesce((select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name) order by p.full_name, p.id)
        from public.workshop_applications a join public.profiles p on p.id = a.person and p.closed_at is null
       where a.workshop = w.id and a.status = 'accepted' and a.answered_at is not null and app.checks_person(me, w.id, p.id)), '[]'::jsonb),
    'tasks', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', t.id, 'n', app.task_number(t), 'title', t.title, 'scope', t.scope,
               'to', (select jsonb_agg(coalesce(f.grp, f.team, f.person) order by f.id) from public.workshop_task_for f where f.task = t.id),
               -- Named here too: someone chosen may have left since.
               'names', (select jsonb_agg(app.name_of(f.person) order by f.id) from public.workshop_task_for f where f.task = t.id and f.person is not null),
               'every_team', nullif(t.every_team, false), 'one_each', nullif(t.one_each, false),
               'session', t.session, 'body', nullif(t.body, '[]'::jsonb), 'files', app.session_attached(t.files),
               'due', app.clock(t.closes_at), 'late', nullif(t.late, false), 'counts', t.counts,
               'state', app.work_state(t, null), 'closed_at', app.clock(t.closed_at), 'closed_by', app.name_of(t.closed_by),
               'by', app.name_of(t.made_by),
               'may_edit', nullif(app.manages_task(me, t.id), false))) || app.unit_counts(t.id, me) order by t.position, t.id)
        from public.workshop_tasks t
       where t.workshop = w.id
         and (all_of_it or app.manages_task(me, t.id) or exists (select 1 from app.task_units(t.id, me)))), '[]'::jsonb));
end;
$$;
comment on function public.workshop_tasks(uuid) is 'P3.04: the tasks of a workshop, for who makes them or checks them.';

-- { id?, title, body, files, scope, to, every_team, one_each, session, due, late, counts }.
create function public.save_workshop_task(workshop uuid, task jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  w public.workshops := app.must_check(save_workshop_task.workshop);
  known uuid := nullif(save_workshop_task.task ->> 'id', '')::uuid;
  kind text := coalesce(save_workshop_task.task ->> 'scope', 'all');
  every_one boolean := kind = 'teams' and coalesce((save_workshop_task.task ->> 'every_team')::boolean, false);
  on_session uuid := nullif(save_workshop_task.task ->> 'session', '')::uuid;
  ids uuid[] := array(select distinct x::uuid from jsonb_array_elements_text(case when jsonb_typeof(save_workshop_task.task -> 'to') = 'array' then save_workshop_task.task -> 'to' else '[]' end) x);
  ends timestamptz := app.from_clock(save_workshop_task.task ->> 'due');
  before uuid[] := '{}';
  made uuid;
begin
  if length(btrim(coalesce(save_workshop_task.task ->> 'title', ''))) not between 1 and 160 or kind not in ('all', 'groups', 'teams', 'people') then
    raise exception 'A task needs a title, and who it is for' using errcode = '22023';
  end if;
  if (kind <> 'all' and not every_one and cardinality(ids) not between 1 and 500)
     or (on_session is not null and not exists (select 1 from public.workshop_sessions s where s.id = on_session and s.workshop = w.id))
     or exists (select 1 from unnest(ids) i where kind <> 'all' and not every_one and not case kind
          when 'groups' then exists (select 1 from public.workshop_groups g where g.id = i and g.workshop = w.id)
          when 'teams' then exists (select 1 from public.workshop_teams t where t.id = i and t.workshop = w.id)
          else exists (select 1 from public.workshop_applications a where a.workshop = w.id and a.person = i and a.status = 'accepted')
               -- Chosen before, and not accepted any more: they stay in the list.
               or exists (select 1 from public.workshop_task_for f where f.task = known and f.person = i) end) then
    raise exception 'Not a session, group, team or person of this workshop' using errcode = '22023';
  end if;
  perform 1 from public.workshops x where x.id = w.id for update;
  if known is null then
    insert into public.workshop_tasks (workshop, position, title, made_by)
    select w.id, coalesce(max(t.position) + 1, 0), btrim(save_workshop_task.task ->> 'title'), me from public.workshop_tasks t where t.workshop = w.id
    returning id into made;
  else
    select t.id into made from public.workshop_tasks t where t.id = known and t.workshop = w.id;
    if not found then
      raise exception 'No such task' using errcode = 'P0002';
    end if;
    if not app.manages_task(me, made) then
      raise exception 'Not a task of theirs' using errcode = '42501';
    end if;
    before := array(select s.person from app.task_standing(w.id, made) s);
  end if;
  update public.workshop_tasks t
     set title = btrim(save_workshop_task.task ->> 'title'), body = app.task_body(save_workshop_task.task -> 'body'),
         files = app.task_attached(w.id, save_workshop_task.task -> 'files'),
         scope = kind, every_team = every_one, one_each = kind = 'teams' and coalesce((save_workshop_task.task ->> 'one_each')::boolean, false),
         session = on_session, closes_at = ends, late = coalesce((save_workshop_task.task ->> 'late')::boolean, false),
         counts = coalesce((save_workshop_task.task ->> 'counts')::boolean, true)
   where t.id = made;
  delete from public.workshop_task_for f where f.task = made;
  if kind <> 'all' and not every_one then
    insert into public.workshop_task_for (task, grp, team, person)
    select made, case when kind = 'groups' then i.id end, case when kind = 'teams' then i.id end, case when kind = 'people' then i.id end
      from unnest(ids) with ordinality i (id, n) order by i.n;
  end if;
  -- As it is now, it must still be theirs: a mentor doesn't write for another team.
  if not app.manages_task(me, made) then
    raise exception 'Not for people of theirs' using errcode = '42501';
  end if;
  perform app.task_note(array(select s.person from app.task_standing(w.id, made) s
                               where s.person <> all (before) and s.state in ('open', 'overdue')), 'new', w.id, made);
  return made;
end;
$$;
comment on function public.save_workshop_task(uuid, jsonb) is 'P3.04: makes a task or changes one; who it is new for gets a note.';

create function public.order_tasks(workshop uuid, tasks uuid[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops := app.must_check(order_tasks.workshop);
begin
  if not (app.edits_workshop(me, w.id) or app.instructs(me, w.id, null)) then
    raise exception 'The order is for who makes tasks for everyone' using errcode = '42501';
  end if;
  -- One made meanwhile goes last.
  update public.workshop_tasks t set position = o.n - 1
    from (select x.id, row_number() over (order by array_position(order_tasks.tasks, x.id) nulls last, x.position, x.id) as n
            from public.workshop_tasks x where x.workshop = w.id) o
   where o.id = t.id and t.position <> o.n - 1;
end;
$$;
comment on function public.order_tasks(uuid, uuid[]) is 'P3.04: the tasks in this order.';

create function public.close_task(task uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(close_task.task);
begin
  if not app.manages_task(me, t.id) then
    raise exception 'Not a task of theirs' using errcode = '42501';
  end if;
  update public.workshop_tasks x set closed_at = now(), closed_by = me where x.id = t.id and x.closed_at is null;
  update public.task_work k set reopened_until = null, reopened_by = null where k.task = t.id and k.reopened_until is not null;
end;
$$;
comment on function public.close_task(uuid) is 'P3.05: no more hand-ins, from now.';

-- P3.04, P3.05: until when, for everyone (`who` null) or for the people or teams chosen.
create function public.reopen_task(task uuid, until text, who uuid[] default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(reopen_task.task);
  ends timestamptz := app.from_clock(reopen_task.until);
  asked int := coalesce(cardinality(array(select distinct unnest(reopen_task.who))), 0);
  told uuid[] := '{}';
  n int := 0;
  u record;
begin
  if ends is null or app.is_over(ends) then
    raise exception 'Reopening needs a time to come' using errcode = '22023';
  end if;
  if reopen_task.who is null then
    if not app.manages_task(me, t.id) then
      raise exception 'Not a task of theirs' using errcode = '42501';
    end if;
    update public.workshop_tasks x set closed_at = null, closed_by = null, closes_at = ends where x.id = t.id;
    told := array(select s.person from app.task_standing(t.workshop, t.id) s where s.state = 'open');
  else
    for u in select * from app.task_units(t.id, me) x where x.who = any (reopen_task.who) loop
      n := n + 1;
      told := told || u.people;
      if u.work is null then
        insert into public.task_work (task, person, team, reopened_until, reopened_by)
        values (t.id, u.person, u.team, ends, me)
        on conflict do nothing;
      end if;
      update public.task_work k
         set reopened_until = ends, reopened_by = me,
             draft_files = case when k.handed_at is null or app.work_state(t, k) = 'reopened' then k.draft_files else k.files end,
             draft_note = case when k.handed_at is null or app.work_state(t, k) = 'reopened' then k.draft_note else k.note end
       where k.task = t.id and (k.id = u.work or (u.work is null and (k.person = u.person or k.team = u.team)));
    end loop;
    if n = 0 or n <> asked then
      raise exception 'Not people of theirs' using errcode = '42501';
    end if;
  end if;
  perform app.task_note(told, 'reopened', t.workshop, t.id, jsonb_build_object('until', app.clock(ends)));
end;
$$;
comment on function public.reopen_task(uuid, text, uuid[]) is 'P3.04, P3.05: hand-ins open again until a time, for everyone or for some.';

-- P3.05: who handed in, who didn't.
create function public.task_hand_ins(task uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(task_hand_ins.task);
  w public.workshops := app.must_check(t.workshop);
begin
  return app.task_line(t, app.work_state(t, null), null,
           (select f.team from public.workshop_task_for f where f.task = t.id and f.team is not null order by f.id limit 1))
    || jsonb_strip_nulls(jsonb_build_object(
      'workshop', w.id, 'name', w.name, 'now', app.clock(now()), 'late', null, 'takes_late', nullif(t.late, false),
      'closed_at', app.clock(t.closed_at), 'closed_by', app.name_of(t.closed_by),
      'may_edit', nullif(app.manages_task(me, t.id), false)))
    || app.unit_counts(t.id, me) || jsonb_build_object('list', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'who', u.who, 'name', case when u.team is null then coalesce(app.name_of(u.person),
                 (select string_agg(app.name_of(p), ', ' order by app.name_of(p)) from unnest(u.people) p)) end,
               'team', case when u.team is not null then app.team_words(u.team) end,
               'people', to_jsonb(u.people), 'state', u.state,
               'at', app.clock(k.handed_at), 'by', case when u.person is null then app.name_of(k.handed_by) end,
               'late', nullif(k.late, false), 'done_at', app.clock(k.done_at),
               'until', case when u.state = 'reopened' then app.clock(k.reopened_until) end))
             order by k.handed_at nulls last, app.name_of(u.person), (select m.position from public.workshop_teams m where m.id = u.team), u.who)
        from app.task_units(t.id, me) u left join public.task_work k on k.id = u.work), '[]'::jsonb));
end;
$$;
comment on function public.task_hand_ins(uuid) is 'P3.05: the hand-ins of a task, of the people the person asking checks.';

-- One of them, opened.
create function public.hand_in_page(task uuid, who uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(hand_in_page.task);
  w public.workshops := app.must_check(t.workshop);
  u record;
  k public.task_work;
begin
  select * into u from app.task_units(t.id, me) x where x.who = hand_in_page.who;
  if not found then
    raise exception 'No hand-in of people of theirs' using errcode = 'P0002';
  end if;
  select * into k from public.task_work x where x.id = u.work;
  return app.task_line(t, u.state, k, u.team) || jsonb_strip_nulls(jsonb_build_object(
    'workshop', w.id, 'name', w.name, 'who', u.who,
    'person', coalesce(app.name_of(u.person), case when u.team is null then
       (select string_agg(app.name_of(p), ', ' order by app.name_of(p)) from unnest(u.people) p) end),
    'people', to_jsonb(u.people), 'work', case when k.handed_at is not null then app.work_words(k) end));
end;
$$;
comment on function public.hand_in_page(uuid, uuid) is 'P3.05: one person''s hand-in, or one team''s.';

create function public.check_work(task uuid, who uuid, comment text default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.workshop_tasks := app.task_must(check_work.task);
  u record;
begin
  perform app.must_check(t.workshop);
  if length(check_work.comment) > 2000 then
    raise exception 'Too long a comment' using errcode = '22023';
  end if;
  select * into u from app.task_units(t.id, me) x where x.who = check_work.who;
  if not found then
    raise exception 'No hand-in of people of theirs' using errcode = 'P0002';
  end if;
  if u.state <> 'handed' then
    raise exception 'Nothing to check' using errcode = '55000';
  end if;
  update public.task_work k set done_at = now(), done_by = me, comment = nullif(btrim(check_work.comment), '')
   where k.id = u.work;
  perform app.task_note(u.people, 'done', t.workshop, t.id,
                        jsonb_build_object('comment', nullif(btrim(check_work.comment), '')));
end;
$$;
comment on function public.check_work(uuid, uuid, text) is 'P3.05: a hand-in is done, with a comment for who made it.';

-- P3.06: one person of a workshop: their tasks, and whether they are signed off.
create function public.person_work(workshop uuid, person uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops := app.must_check(person_work.workshop);
  r record;
begin
  if not app.checks_person(me, w.id, person_work.person) then
    raise exception 'Not a person of theirs' using errcode = '42501';
  end if;
  select * into r from app.learning_record(w.id, person_work.person, false);
  if not found then
    raise exception 'Nobody is there' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'workshop', w.id, 'name', w.name, 'id', r.person, 'person', app.name_of(r.person),
    'team', (select app.team_words(l.team) from public.workshop_places l join public.workshop_applications a on a.id = l.application
              where a.workshop = w.id and a.person = r.person and l.team is not null),
    'grp', (select g.name from public.workshop_places l join public.workshop_applications a on a.id = l.application
              join public.workshop_groups g on g.id = l.grp where a.workshop = w.id and a.person = r.person),
    'tasks_n', r.tasks, 'did', r.handed_in, 'missed', app.missed(w.id, r.person),
    'signed_at', app.clock(r.signed_at), 'signed_by', app.name_of(r.signed_by))) || jsonb_build_object(
    'tasks', coalesce((
      select jsonb_agg(app.task_line(t, s.state, k, s.team)
               -- What opens its hand-in: the team's when it is one for the team.
               || jsonb_build_object('who', coalesce(case when app.for_team(t) then coalesce(k.team, s.team, k.id) end, s.person)) order by t.position, t.id)
        from app.task_standing(w.id, null, r.person) s
        join public.workshop_tasks t on t.id = s.task
        left join public.task_work k on k.id = s.work), '[]'::jsonb));
end;
$$;
comment on function public.person_work(uuid, uuid) is 'P3.06: how one person does in a workshop, for who checks them.';

create function public.sign_off(workshop uuid, people uuid[], signed boolean default true)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  w public.workshops := app.must_check(sign_off.workshop);
begin
  if coalesce(cardinality(sign_off.people), 0) not between 1 and 500 or sign_off.signed is null then
    raise exception 'Nobody to sign off' using errcode = '22023';
  end if;
  if exists (select 1 from unnest(sign_off.people) p
              where not app.checks_person(me, w.id, p)
                 or not exists (select 1 from public.workshop_applications a where a.workshop = w.id and a.person = p and a.status = 'accepted')) then
    raise exception 'Not people of theirs' using errcode = '42501';
  end if;
  if sign_off.signed then
    insert into public.workshop_sign_offs (workshop, person, by) select distinct w.id, p, me from unnest(sign_off.people) p
    on conflict (workshop, person) do nothing;
  else
    delete from public.workshop_sign_offs o where o.workshop = w.id and o.person = any (sign_off.people);
  end if;
end;
$$;
comment on function public.sign_off(uuid, uuid[], boolean) is 'P3.06: signs people off for their certificates, or takes it back.';

-- The ways in: a workshop's page and its management ---------------------------------------

-- An email to the people one checks is theirs to send; the list of those already sent is
-- everyone's for who edits the workshop, one's own otherwise.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.workshop_page(text)', '''sessions'', coalesce((',
     '''learning'', case when app.learns(me, w.id) then coalesce((
        select jsonb_build_object(''n'', l ->> ''n'', ''title'', l ->> ''title'', ''due'', coalesce(l ->> ''until'', l ->> ''due''))
          from jsonb_array_elements(app.task_lines(me, w.id)) l
         where l ->> ''state'' in (''reopened'', ''open'') and coalesce(l ->> ''until'', l ->> ''due'') is not null
         order by coalesce(l ->> ''until'', l ->> ''due'') limit 1), ''{}''::jsonb)
      when app.helps_run(me, w.id) then ''{}''::jsonb end,
    ''sessions'', coalesce(('),
    ('public.workshop_manage(uuid)', '''groups'', (select count(*)',
     '''tasks'', case when app.checks_some(me, w.id) then jsonb_build_object(
      ''all'', (select count(*) from public.workshop_tasks t where t.workshop = w.id
                 and (app.edits_workshop(me, w.id) or app.manages_task(me, t.id) or exists (select 1 from app.task_units(t.id, me)))),
      ''to_check'', app.to_check(me, w.id)) end,
    ''my_teams'', (select jsonb_agg(app.team_words(t.id) || jsonb_build_object(''to_check'', app.to_check(me, w.id, t.id)) order by t.position)
                   from public.workshop_teams t where t.workshop = w.id and t.mentor = me),
    ''my_groups'', (select jsonb_agg(jsonb_build_object(''id'', g.id, ''name'', g.name, ''people'',
                         (select count(*) from public.workshop_places l where l.grp = g.id)) order by g.position)
                    from public.workshop_team_groups x join public.workshop_groups g on g.id = x.grp
                    join public.workshop_team m on m.workshop = x.workshop and m.person = x.person and m.role = ''instructor''
                   where x.workshop = w.id and x.person = me),
    ''groups'', (select count(*)'),
    ('app.must_email(uuid)', 'if w is not null then', 'if w is not null and exists (
       select 1 from public.workshops x where x.id = w and x.published_at is not null)
     and coalesce(app.checks_some((select auth.uid()), w), false) then
    return;
  elsif w is not null then'),
    ('public.people_emails_sent(uuid)', 'where x.workshop is not distinct from people_emails_sent.workshop',
     'where x.workshop is not distinct from people_emails_sent.workshop
               and (x.workshop is null or x.sender = (select auth.uid()) or app.edits_workshop((select auth.uid()), x.workshop))'),
    ('public.retry_people_email(uuid)', 'perform app.must_email(one.workshop);',
     'perform app.must_email(one.workshop);
  if one.workshop is not null and one.sender is distinct from (select auth.uid())
     and not app.edits_workshop((select auth.uid()), one.workshop) then
    raise exception ''Not an email of theirs'' using errcode = ''42501'';
  end if;'),
    ('public.email_file_may(uuid)', 'and app.edits_workshop(email_file_may.viewer, w.id)', 'and app.checks_some(email_file_may.viewer, w.id)')
  ) v (fn, old, new) loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% isn''t as expected: %', f.fn, f.old; end if;
    execute now_is;
  end loop;
end;
$do$;

-- Who of the list is really theirs to email: both places that read it.
do $do$
declare
  was text := pg_get_functiondef('public.email_people(uuid, uuid[], text, text, text, boolean, text, uuid)'::regprocedure);
  old text := 'a.person = p.id and a.status <> ''withdrawn''';
  now_is text := replace(was, old, old || ' and app.checks_person(me, a.workshop, p.id)');
begin
  if (length(was) - length(replace(was, old, ''))) / length(old) <> 2 then
    raise exception 'email_people isn''t as expected';
  end if;
  execute now_is;
end;
$do$;

do $do$
declare
  f regprocedure;
begin
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where n.nspname = 'app' and p.proname in ('learns', 'must_learn', 'must_check', 'task_must', 'task_lines', 'session_line', 'my_work', 'missed') loop
    execute format('revoke all on function %s from public, anon, authenticated', f);
  end loop;
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where n.nspname = 'public' and p.proname in ('learning_space', 'learning_session', 'workshop_task_page', 'change_work', 'hand_in',
              'team_page', 'my_people', 'save_team_job', 'workshop_tasks', 'save_workshop_task', 'order_tasks', 'close_task', 'reopen_task',
              'task_hand_ins', 'hand_in_page', 'check_work', 'person_work', 'sign_off') loop
    execute format('revoke all on function %s from public, anon', f);
    execute format('grant execute on function %s to authenticated', f);
  end loop;
end;
$do$;

-- The functions below are the server's: it says who is asking ------------------------------

-- Whether a task, a team's job or a hand-in has it.
create function app.workshop_task_file_kept(file uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.workshop_tasks t where t.workshop = w and t.files @> jsonb_build_array(jsonb_build_object('file', workshop_task_file_kept.file)))
      or exists (select 1 from public.workshop_teams t where t.workshop = w and t.job_files @> jsonb_build_array(jsonb_build_object('file', workshop_task_file_kept.file)))
      or exists (select 1 from public.task_work k join public.workshop_tasks t on t.id = k.task
                  where t.workshop = w and (k.files @> jsonb_build_array(jsonb_build_object('file', workshop_task_file_kept.file))
                                            or k.draft_files @> jsonb_build_array(jsonb_build_object('file', workshop_task_file_kept.file))));
$$;
revoke all on function app.workshop_task_file_kept(uuid, uuid) from public, anon, authenticated;

-- May this person send a file: for a task or a team's job (no task), or as their work.
create function app.sends_task_file(viewer uuid, w uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.workshops x where x.id = w and x.published_at is not null)
     and case when sends_task_file.task is null then app.checks_some(viewer, w)
              else app.learns(viewer, w) and exists (
                select 1 from app.task_standing(w, sends_task_file.task, sends_task_file.viewer) s
                 where s.state in ('open', 'overdue', 'reopened')) end;
$$;
revoke all on function app.sends_task_file(uuid, uuid, uuid) from public, anon, authenticated;

create function public.workshop_task_file_place(viewer uuid, workshop uuid, task uuid default null)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('name', w.name,
           'title', (select t.title from public.workshop_tasks t where t.id = workshop_task_file_place.task and t.workshop = w.id),
           'pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))
    from public.workshops w
   where w.id = workshop_task_file_place.workshop and app.sends_task_file(workshop_task_file_place.viewer, w.id, workshop_task_file_place.task);
$$;
comment on function public.workshop_task_file_place(uuid, uuid, uuid) is 'P3.02, P3.04: where a file goes and how big it may be; the server asks.';

create function public.workshop_task_file_add(viewer uuid, workshop uuid, task uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not coalesce(app.sends_task_file(viewer, workshop_task_file_add.workshop, workshop_task_file_add.task), false) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (workshop_task_file_add.file ->> 'drive_id', workshop_task_file_add.file ->> 'name', workshop_task_file_add.file ->> 'mime',
          (workshop_task_file_add.file ->> 'size')::bigint, 'workshop_task_file', viewer)
  returning id into made;
  insert into public.workshop_task_files (file, workshop, task) values (made, workshop_task_file_add.workshop, workshop_task_file_add.task);
  return made;
end;
$$;
comment on function public.workshop_task_file_add(uuid, uuid, uuid, jsonb) is 'P3.02, P3.04: records a file that was sent; the server asks.';

-- Where a file is on the Drive. One that nothing has yet is its sender's; a task's is for
-- who has the task, a job's for its team, and work for who made it and who checks it.
create function public.workshop_task_file_opens(viewer uuid, file uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'name', f.name))
    from public.workshop_task_files p
    join public.files f on f.id = p.file
    join public.workshops w on w.id = p.workshop
    cross join lateral (select jsonb_build_array(jsonb_build_object('file', p.file)) as v) one
   where p.file = workshop_task_file_opens.file and workshop_task_file_opens.viewer is not null
     and (f.owner = workshop_task_file_opens.viewer
       or coalesce(app.edits_workshop(workshop_task_file_opens.viewer, w.id), false)
       or (p.task is null and (
            exists (select 1 from public.workshop_tasks t where t.workshop = w.id and t.files @> one.v
                     and (app.manages_task(workshop_task_file_opens.viewer, t.id)
                          or exists (select 1 from app.task_units(t.id, workshop_task_file_opens.viewer))
                          or (app.learns(workshop_task_file_opens.viewer, w.id)
                              and exists (select 1 from app.task_standing(w.id, t.id, workshop_task_file_opens.viewer)))))
            or exists (select 1 from public.workshop_teams t where t.workshop = w.id and t.job_files @> one.v
                     and (app.checks_team(workshop_task_file_opens.viewer, t.id)
                          or exists (select 1 from public.workshop_places l join public.workshop_applications a on a.id = l.application
                                      where l.team = t.id and a.person = workshop_task_file_opens.viewer and app.learns(a.person, w.id))))))
       or (p.task is not null and exists (
            select 1 from public.task_work k
             where k.task = p.task and (k.files @> one.v or k.draft_files @> one.v)
               and (k.person = workshop_task_file_opens.viewer
                    or workshop_task_file_opens.viewer = any (k.people)
                    or (k.team is not null and exists (
                          select 1 from public.workshop_places l join public.workshop_applications a on a.id = l.application
                           where l.team = k.team and a.person = workshop_task_file_opens.viewer and app.learns(a.person, w.id)))
                    -- What is being put together isn't for the organisers yet.
                    or (k.files @> one.v and exists (
                          select 1 from app.task_units(p.task, workshop_task_file_opens.viewer) u where u.work = k.id))))));
$$;
comment on function public.workshop_task_file_opens(uuid, uuid) is 'P3.01 to P3.06: where a file is, for who may open it; the server asks.';

-- Files nothing has, for the trash: those of `files` they sent, and any of a week ago.
-- `gone`: the Drive has them in its trash, and the app forgets them. Null: nothing of theirs.
create function public.workshop_task_files_unused(viewer uuid, workshop uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  asked uuid[] := coalesce(workshop_task_files_unused.files, '{}');
begin
  if not (app.checks_some(viewer, workshop_task_files_unused.workshop) or app.learns(viewer, workshop_task_files_unused.workshop)) then
    return null;
  end if;
  if workshop_task_files_unused.gone then
    delete from public.files f using public.workshop_task_files p
     where p.file = f.id and p.workshop = workshop_task_files_unused.workshop and f.id = any (asked)
       and (f.owner = viewer or p.sent_at < now() - interval '7 days' or app.checks_some(viewer, p.workshop))
       and not app.workshop_task_file_kept(f.id, p.workshop);
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id))
      from (select f.id, f.drive_id from public.workshop_task_files p join public.files f on f.id = p.file
             where p.workshop = workshop_task_files_unused.workshop
               and ((f.id = any (asked) and (f.owner = viewer or app.checks_some(viewer, p.workshop))) or p.sent_at < now() - interval '7 days')
               and not app.workshop_task_file_kept(f.id, p.workshop)
             order by p.sent_at limit 50) u), '[]'::jsonb);
end;
$$;
comment on function public.workshop_task_files_unused(uuid, uuid, uuid[], boolean) is 'P3.02, P3.04: files that go to the Drive''s trash; the server asks.';

-- P3.04 Delete the task: its files first, then `gone`: the task, its hand-ins and marks.
-- Null: not theirs to delete.
create function public.workshop_task_delete(viewer uuid, task uuid, gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  t public.workshop_tasks;
  sent uuid[];
begin
  select * into t from public.workshop_tasks x where x.id = workshop_task_delete.task for update;
  if not found then
    return '[]'::jsonb;
  end if;
  if not coalesce(app.manages_task(viewer, t.id), false) then
    return null;
  end if;
  -- One that another task or a job has too stays.
  select coalesce(array_agg(p.file), '{}') into sent
    from public.workshop_task_files p
   where p.workshop = t.workshop
     and (p.task = t.id
          or (t.files @> jsonb_build_array(jsonb_build_object('file', p.file))
              and not exists (select 1 from public.workshop_tasks x where x.id <> t.id and x.workshop = t.workshop
                                and x.files @> jsonb_build_array(jsonb_build_object('file', p.file)))
              and not exists (select 1 from public.workshop_teams x where x.workshop = t.workshop
                                and x.job_files @> jsonb_build_array(jsonb_build_object('file', p.file)))));
  if not workshop_task_delete.gone then
    return coalesce((select jsonb_agg(jsonb_build_object('file', f.drive_id)) from public.files f where f.id = any (sent)), '[]'::jsonb);
  end if;
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer, 'role', 'service_role')::text, true);
  delete from public.workshop_tasks x where x.id = t.id;
  delete from public.files f where f.id = any (sent);
  return '[]'::jsonb;
end;
$$;
comment on function public.workshop_task_delete(uuid, uuid, boolean) is 'P3.04: deletes a task once its files are in the Drive''s trash; the server asks.';

do $do$
declare
  f regprocedure;
  was text := pg_get_functiondef('public.workshop_delete(uuid, uuid, boolean)'::regprocedure);
  old text := 'or f.id in (select p.file from public.session_files p where p.workshop = w.id)';
  now_is text := replace(was, old, old || E'\n      or f.id in (select p.file from public.workshop_task_files p where p.workshop = w.id)');
begin
  if now_is = was then raise exception 'workshop_delete isn''t as expected'; end if;
  execute now_is;
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where n.nspname = 'public' and p.proname in ('workshop_task_file_place', 'workshop_task_file_add', 'workshop_task_file_opens', 'workshop_task_files_unused', 'workshop_task_delete') loop
    execute format('revoke all on function %s from public, anon, authenticated', f);
    execute format('grant execute on function %s to service_role', f);
  end loop;
end;
$do$;
