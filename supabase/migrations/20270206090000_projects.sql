-- P6.06 to P6.08 Projects (R64 to R66): what the club builds, who is on it, and who asks to
-- join. The power `projects` makes them; the mentor of one answers its requests.

create table public.projects (
  id uuid primary key default app.uuid_v7(),
  name text not null check (length(btrim(name)) between 1 and 120),
  -- Formatted text (R69).
  objective jsonb not null default '[]'::jsonb,
  -- "Embedded C, mechanics": also what someone can offer to take.
  looking text check (length(looking) between 1 and 300),
  -- How many people it takes, the mentor apart; empty: no limit.
  places int check (places between 1 and 200),
  mentor uuid references public.profiles (id) on delete set null,
  -- Who sees it and who can ask to join (P0.43).
  audience jsonb not null default '{"see": {"mode": "members", "groups": []}, "apply": {"mode": "same", "groups": []}}'::jsonb,
  hidden_at timestamptz,
  show_team boolean not null default true,
  -- What somebody added: [{kind, label, value}].
  parts jsonb not null default '[]'::jsonb check (jsonb_typeof(parts) = 'array'),
  -- "wameedh-club/smart-greenhouse", once GitHub made it.
  repository text check (repository ~ '^[A-Za-z0-9._-]{1,100}/[A-Za-z0-9._-]{1,100}$'),
  created_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  removed_at timestamptz
);
create index projects_mentor on public.projects (mentor);
create index projects_created_by on public.projects (created_by);
create trigger projects_touch before update on public.projects for each row execute function app.touch_updated_at();
create trigger projects_audit after insert or update or delete on public.projects for each row execute function app.audit();
comment on table public.projects is 'P6.06: what the club builds and members join.';

create table public.project_people (
  project uuid not null references public.projects (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  part text check (length(part) between 1 and 120),
  joined_at timestamptz not null default now(),
  added_by uuid references public.profiles (id) on delete set null,
  primary key (project, person)
);
create index project_people_person on public.project_people (person);
create index project_people_added_by on public.project_people (added_by);
create trigger project_people_audit after insert or update or delete on public.project_people for each row execute function app.audit();
comment on table public.project_people is 'P6.07: the team of a project, its mentor apart.';

create table public.project_requests (
  id uuid primary key default app.uuid_v7(),
  project uuid not null references public.projects (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  part text check (length(part) between 1 and 120),
  why text check (length(why) between 1 and 2000),
  status text not null default 'waiting' check (status in ('waiting', 'accepted', 'refused', 'withdrawn')),
  -- What was said with "Not this time".
  word text check (length(word) between 1 and 1000),
  answered_by uuid references public.profiles (id) on delete set null,
  answered_at timestamptz,
  created_at timestamptz not null default now()
);
create unique index project_requests_waiting on public.project_requests (project, person) where status = 'waiting';
create index project_requests_person on public.project_requests (person);
create index project_requests_answered_by on public.project_requests (answered_by);
create trigger project_requests_audit after update on public.project_requests for each row execute function app.audit();
comment on table public.project_requests is 'P6.08: who asked to join, and what was answered.';

alter table public.projects enable row level security;
alter table public.project_people enable row level security;
alter table public.project_requests enable row level security;
revoke all on public.projects, public.project_people, public.project_requests from public, anon, authenticated, service_role;

-- Who may what ---------------------------------------------------------------------------

create function app.makes_projects(person uuid)
returns boolean language sql stable security definer set search_path = ''
as $$ select coalesce(app.holds(makes_projects.person, 'projects', true, null), false) $$;

-- Its team, its tasks and its requests: its mentor's, and whoever makes projects.
create function app.runs_project(person uuid, project uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select app.makes_projects(runs_project.person)
      or exists (select 1 from public.projects p where p.id = runs_project.project and p.removed_at is null and p.mentor = runs_project.person);
$$;

create function app.on_project(person uuid, project uuid)
returns boolean language sql stable security definer set search_path = ''
as $$ select exists (select 1 from public.project_people x where x.project = on_project.project and x.person = on_project.person) $$;

-- Their team and mentor see a hidden one too, and whoever has the power, to see or to edit.
create function app.sees_project(person uuid, p public.projects)
returns boolean language sql stable security definer set search_path = ''
as $$
  select p.removed_at is null and (
       (p.hidden_at is null and coalesce(app.audience_can(sees_project.person, p.audience, false), false))
    or (sees_project.person is not null and (coalesce(p.mentor = sees_project.person, false) or app.on_project(sees_project.person, p.id)
        or coalesce(app.holds(sees_project.person, 'projects', false, null), false) or app.makes_projects(sees_project.person))));
$$;

create function app.project_left(p public.projects)
returns int language sql stable security definer set search_path = ''
as $$ select greatest(p.places - (select count(*) from public.project_people x where x.project = p.id), 0)::int $$;

-- The one they are on: a member builds one project at a time.
create function app.project_of(person uuid)
returns uuid language sql stable security definer set search_path = ''
as $$
  select x.project from public.project_people x join public.projects p on p.id = x.project and p.removed_at is null
   where x.person = project_of.person order by x.joined_at desc limit 1;
$$;

create function app.project_words(blocks jsonb)
returns text language sql immutable set search_path = ''
as $$
  select nullif(left(btrim(regexp_replace(coalesce(string_agg(l.words, ' ' order by b.n, l.n), ''), '\s+', ' ', 'g')), 200), '')
    from jsonb_array_elements(blocks) with ordinality as b (v, n)
    cross join lateral (
      select i.n, (select string_agg(x.v ->> 't', '' order by x.n) from jsonb_array_elements(i.v) with ordinality as x (v, n)) as words
        from jsonb_array_elements(case when b.v ? 'c' then jsonb_build_array(b.v -> 'c') else coalesce(b.v -> 'items', '[]'::jsonb) end)
             with ordinality as i (v, n)) l;
$$;

revoke all on function app.makes_projects(uuid), app.runs_project(uuid, uuid), app.on_project(uuid, uuid),
  app.sees_project(uuid, public.projects), app.project_left(public.projects), app.project_of(uuid), app.project_words(jsonb)
  from public, anon, authenticated;

-- Notes: `what` is asked, accepted, refused, mentor or gone. One unread note of the same
-- thing a project, so that five requests aren't five notes.
create function app.project_tell(project uuid, people uuid[], what text, more jsonb default '{}'::jsonb)
returns void language plpgsql volatile security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  said jsonb;
begin
  select jsonb_strip_nulls(jsonb_build_object('project', p.id, 'name', p.name, 'what', project_tell.what,
           'by_name', (select x.full_name from public.profiles x where x.id = me))) || coalesce(more, '{}'::jsonb)
    into said from public.projects p where p.id = project_tell.project;
  delete from public.inbox_notes n
   where n.kind = 'project' and n.read_at is null and n.data ->> 'project' = project_tell.project::text
     and n.data ->> 'what' = project_tell.what and n.person = any (project_tell.people);
  insert into public.inbox_notes (person, kind, data)
  select p.id, 'project', said from public.profiles p
   where p.id = any (project_tell.people) and p.closed_at is null and p.id is distinct from me;
end;
$$;
revoke all on function app.project_tell(uuid, uuid[], text, jsonb) from public, anon, authenticated;

-- Reading --------------------------------------------------------------------------------

create function app.project_row(viewer uuid, p public.projects)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.name, 'about', app.project_words(p.objective),
    'mentor', app.task_who(p.mentor), 'looking', p.looking, 'places', p.places, 'left', app.project_left(p),
    'hidden_on', app.at_day(p.hidden_at), 'show_team', case when p.show_team then true end,
    'people', (select nullif(count(*), 0) from public.project_people x where x.project = p.id),
    'mine', case when p.mentor = viewer or app.on_project(viewer, p.id) then true end));
$$;
revoke all on function app.project_row(uuid, public.projects) from public, anon, authenticated;

-- For anyone: what is shown to them; with the power, the hidden ones and how many wait.
create function public.projects_home()
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean := me is not null and app.makes_projects(me);
begin
  return jsonb_strip_nulls(jsonb_build_object(
    'edits', case when edits then true end,
    'all', case when edits or coalesce(app.holds(me, 'projects', false, null), false) then true end,
    'mentors', case when exists (select 1 from public.projects p where p.mentor = me and p.removed_at is null) then true end,
    'waiting', (select nullif(count(*), 0) from public.project_requests r join public.projects p on p.id = r.project and p.removed_at is null
                 where r.status = 'waiting' and me is not null and app.runs_project(me, p.id))))
  || jsonb_build_object('projects', coalesce((
       select jsonb_agg(app.project_row(me, p) order by lower(p.name), p.id)
         from public.projects p where app.sees_project(me, p)), '[]'::jsonb));
end;
$$;
comment on function public.projects_home() is 'P6.06: the projects somebody sees, and theirs.';

create function public.project_page(project uuid)
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  p public.projects;
  edits boolean := me is not null and app.makes_projects(me);
  runs boolean;
  inside boolean;
  last public.project_requests;
begin
  select * into p from public.projects x where x.id = project_page.project;
  if p.id is null or not app.sees_project(me, p) then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  runs := me is not null and app.runs_project(me, p.id);
  inside := me is not null and app.on_project(me, p.id);
  select * into last from public.project_requests r where r.project = p.id and r.person = me order by r.created_at desc, r.id desc limit 1;
  return app.project_row(me, p) || jsonb_strip_nulls(jsonb_build_object(
    'edits', case when edits then true end, 'runs', case when runs then true end, 'inside', case when inside then true end,
    'objective', p.objective, 'parts', p.parts,
    'audience', case when edits then p.audience end,
    'repository', case when runs or inside then p.repository end,
    'can_ask', case when me is not null and not inside and p.mentor is distinct from me and p.hidden_at is null
                     and coalesce(app.audience_can(me, p.audience, true), false) then true end,
    'elsewhere', case when not inside then (select x.name from public.projects x where x.id = app.project_of(me)) end,
    'asked_on', case when not inside and last.status = 'waiting' then app.at_day(last.created_at) end,
    'refused', case when not inside and last.status = 'refused' then jsonb_strip_nulls(jsonb_build_object(
       'word', last.word, 'by', (select x.full_name from public.profiles x where x.id = last.answered_by))) end,
    'waiting', case when runs then (select nullif(count(*), 0) from public.project_requests r where r.project = p.id and r.status = 'waiting') end,
    'team', case when me is not null and (p.show_team or runs or inside) then (
       select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', q.id, 'name', q.full_name, 'part', x.part)) order by x.joined_at, q.id)
         from public.project_people x join public.profiles q on q.id = x.person where x.project = p.id) end));
end;
$$;
comment on function public.project_page(uuid) is 'P6.07: one project, its team and where I stand with it.';

-- The ones waiting, the first asked first, then what was answered these last 30 days.
create function public.project_requests(project uuid default null)
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (case when project_requests.project is null
       then app.makes_projects(me) or exists (select 1 from public.projects p where p.mentor = me and p.removed_at is null)
       else app.runs_project(me, project_requests.project) end) then
    raise exception 'Its requests are for its mentor' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', r.id, 'person', app.task_who(r.person), 'project', p.id, 'project_name', p.name,
             'part', r.part, 'why', r.why, 'status', r.status, 'word', r.word, 'on', app.at_day(coalesce(r.answered_at, r.created_at)),
             'by', case when r.answered_by = me then null else app.task_who(r.answered_by) ->> 'name' end,
             'by_me', case when r.answered_by = me then true end,
             'full', case when r.status = 'waiting' and app.project_left(p) = 0 then true end))
             order by (r.status <> 'waiting'), case when r.status = 'waiting' then r.created_at end, r.answered_at desc, r.id)
      from public.project_requests r join public.projects p on p.id = r.project and p.removed_at is null
     where (project_requests.project is null or p.id = project_requests.project)
       and app.runs_project(me, p.id)
       and (r.status = 'waiting' or r.status in ('accepted', 'refused') and r.answered_at > now() - interval '30 days')), '[]'::jsonb);
end;
$$;
comment on function public.project_requests(uuid) is 'P6.08: who asks to join the projects I answer for.';

-- Writing --------------------------------------------------------------------------------

create function app.needs_projects()
returns uuid language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.makes_projects(me) then
    raise exception 'The projects power is needed' using errcode = '42501';
  end if;
  return me;
end;
$$;
revoke all on function app.needs_projects() from public, anon, authenticated;

-- A new one's id is made on the device: asked twice, it is made once.
create function public.save_project(entry jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := app.needs_projects();
  it uuid := (entry ->> 'id')::uuid;
  was public.projects;
  the_name text := btrim(coalesce(entry ->> 'name', ''));
  the_looking text := nullif(btrim(coalesce(entry ->> 'looking', '')), '');
  the_places int := (entry ->> 'places')::int;
  the_mentor uuid := (entry ->> 'mentor')::uuid;
  the_audience jsonb := entry -> 'audience';
  the_parts jsonb := coalesce(entry -> 'parts', '[]'::jsonb);
  hides boolean := not coalesce((entry ->> 'shown')::boolean, true);
begin
  if it is null or length(the_name) not between 1 and 120 or length(the_looking) > 300 or the_places not between 1 and 200
     or coalesce(the_audience -> 'see' ->> 'mode', '') not in ('anyone', 'accounts', 'members', 'conditions')
     or coalesce(the_audience -> 'apply' ->> 'mode', '') not in ('same', 'members', 'conditions')
     or jsonb_typeof(the_parts) <> 'array' or jsonb_array_length(the_parts) > 40 or length(the_parts::text) > 20000
     or exists (select 1 from jsonb_array_elements(the_parts) x where jsonb_typeof(x) <> 'object'
                  or coalesce(x ->> 'kind', '') not in ('text', 'number', 'date', 'link', 'yesno', 'choice')) then
    raise exception 'A project needs a name' using errcode = '22023';
  end if;
  if the_mentor is not null and not exists (select 1 from public.profiles p where p.id = the_mentor and p.closed_at is null) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  select * into was from public.projects p where p.id = it for update;
  if was.removed_at is not null then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  insert into public.projects as p (id, name, objective, looking, places, mentor, audience, hidden_at, show_team, parts, created_by)
  values (it, the_name, app.task_body(entry -> 'objective'), the_looking, the_places, the_mentor, the_audience,
          case when hides then now() end, coalesce((entry ->> 'show_team')::boolean, true), the_parts, me)
  on conflict (id) do update set name = excluded.name, objective = excluded.objective, looking = excluded.looking, places = excluded.places,
    mentor = excluded.mentor, audience = excluded.audience, show_team = excluded.show_team, parts = excluded.parts,
    hidden_at = case when hides then coalesce(p.hidden_at, now()) end;
  perform app.project_mentor_now(it, was.mentor, the_mentor);
  return it;
end;
$$;
comment on function public.save_project(jsonb) is 'P6.06: makes a project, or changes one.';

-- Whoever mentors it isn't also one of its places, and asks nothing any more.
create function app.project_mentor_now(project uuid, was uuid, now_is uuid)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
begin
  if now_is is null or now_is is not distinct from was then
    return;
  end if;
  delete from public.project_people x where x.project = project_mentor_now.project and x.person = now_is;
  update public.project_requests r set status = 'withdrawn', answered_at = now()
   where r.project = project_mentor_now.project and r.person = now_is and r.status = 'waiting';
  perform app.project_tell(project_mentor_now.project, array[now_is], 'mentor');
end;
$$;
revoke all on function app.project_mentor_now(uuid, uuid, uuid) from public, anon, authenticated;

-- From its menu, one thing at a time: only what `entry` names changes.
create function public.set_project(project uuid, entry jsonb)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := app.needs_projects();
  was public.projects;
  the_mentor uuid := (entry ->> 'mentor')::uuid;
begin
  select * into was from public.projects p where p.id = project and p.removed_at is null for update;
  if was.id is null or the_mentor is not null and not exists (select 1 from public.profiles p where p.id = the_mentor and p.closed_at is null) then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  update public.projects p set
    hidden_at = case when not entry ? 'shown' then p.hidden_at when (entry ->> 'shown')::boolean then null else coalesce(p.hidden_at, now()) end,
    show_team = case when entry ? 'show_team' then (entry ->> 'show_team')::boolean else p.show_team end,
    mentor = case when entry ? 'mentor' then the_mentor else p.mentor end
   where p.id = was.id;
  if entry ? 'mentor' then
    perform app.project_mentor_now(was.id, was.mentor, the_mentor);
  end if;
end;
$$;
comment on function public.set_project(uuid, jsonb) is 'P6.06: shown, its team shown, or its mentor.';

create function public.delete_project(project uuid)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := app.needs_projects();
  was public.projects;
begin
  update public.projects p set removed_at = now() where p.id = project and p.removed_at is null returning * into was;
  if was.id is null then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  perform app.project_tell(was.id, array(select x.person from public.project_people x where x.project = was.id)
                                   || case when was.mentor is null then '{}'::uuid[] else array[was.mentor] end, 'gone');
  update public.project_requests r set status = 'withdrawn', answered_at = now() where r.project = was.id and r.status = 'waiting';
end;
$$;
comment on function public.delete_project(uuid) is 'P6.06: it leaves Projects, and its team is told.';

create function public.ask_project(project uuid, part text, why text)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  p public.projects;
  the_part text := nullif(btrim(coalesce(part, '')), '');
  the_why text := nullif(btrim(coalesce(why, '')), '');
begin
  if me is null then
    raise exception 'Asking needs an account' using errcode = '42501';
  end if;
  select * into p from public.projects x where x.id = project for share;
  if p.id is null or not app.sees_project(me, p) then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
  if exists (select 1 from public.project_requests r where r.project = p.id and r.person = me and r.status = 'waiting') then
    return;
  end if;
  if p.hidden_at is not null or p.mentor is not distinct from me or not coalesce(app.audience_can(me, p.audience, true), false)
     or not exists (select 1 from public.profiles x where x.id = me and x.closed_at is null) then
    raise exception 'Not open to them' using errcode = '42501';
  end if;
  if app.project_of(me) is not null or app.project_left(p) = 0 then
    raise exception 'No place, or on a project already' using errcode = '23505';
  end if;
  if length(the_part) > 120 or length(the_why) > 2000 then
    raise exception 'Too long' using errcode = '22023';
  end if;
  insert into public.project_requests (project, person, part, why) values (p.id, me, the_part, the_why);
  -- Its mentor; without one, whoever makes projects by title or by hand.
  perform app.project_tell(p.id, case when p.mentor is not null then array[p.mentor] else array(
      select x.id from public.profiles x where x.closed_at is null and not app.is_app_admin(x.id) and app.makes_projects(x.id)) end, 'asked',
    jsonb_build_object('n', (select count(*) from public.project_requests r where r.project = p.id and r.status = 'waiting')));
end;
$$;
comment on function public.ask_project(uuid, text, text) is 'P6.07: asks to join a project.';

create function public.withdraw_project_request(project uuid)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
begin
  update public.project_requests r set status = 'withdrawn', answered_at = now()
   where r.project = project and r.person = (select auth.uid()) and r.status = 'waiting';
  if not found then
    raise exception 'Nothing waits' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.withdraw_project_request(uuid) is 'P6.07: takes back my request.';

create function public.answer_project_request(request uuid, accept boolean, word text default null)
returns void language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  r public.project_requests;
  p public.projects;
  the_word text := nullif(btrim(coalesce(word, '')), '');
begin
  select * into r from public.project_requests x where x.id = request;
  if r.id is null or me is null or not app.runs_project(me, r.project) then
    raise exception 'No such request' using errcode = 'P0002';
  end if;
  -- Two answers at once can't both take the last place.
  select * into p from public.projects x where x.id = r.project and x.removed_at is null for update;
  select * into r from public.project_requests x where x.id = request for update;
  if p.id is null or r.status <> 'waiting' then
    raise exception 'It was answered or taken back' using errcode = '23505';
  end if;
  if length(the_word) > 1000 then
    raise exception 'Too long' using errcode = '22023';
  end if;
  if not accept then
    update public.project_requests x set status = 'refused', word = the_word, answered_by = me, answered_at = now() where x.id = r.id;
    perform app.project_tell(p.id, array[r.person], 'refused', case when the_word is null then '{}'::jsonb else jsonb_build_object('body', the_word) end);
    return;
  end if;
  perform 1 from public.profiles x where x.id = r.person for update;
  if app.project_left(p) = 0 or app.project_of(r.person) is not null then
    raise exception 'No place, or on a project already' using errcode = '23505';
  end if;
  insert into public.project_people (project, person, part, added_by) values (p.id, r.person, r.part, me);
  update public.project_requests x set status = 'accepted', answered_by = me, answered_at = now() where x.id = r.id;
  update public.project_requests x set status = 'withdrawn', answered_at = now() where x.person = r.person and x.status = 'waiting';
  perform app.project_tell(p.id, array[r.person], 'accepted');
end;
$$;
comment on function public.answer_project_request(uuid, boolean, text) is 'P6.08: Accept, or Not this time with a word.';

revoke all on function public.projects_home(), public.project_page(uuid), public.project_requests(uuid), public.save_project(jsonb),
  public.set_project(uuid, jsonb), public.delete_project(uuid), public.ask_project(uuid, text, text),
  public.withdraw_project_request(uuid), public.answer_project_request(uuid, boolean, text) from public, anon;
grant execute on function public.projects_home(), public.project_page(uuid) to anon, authenticated;
grant execute on function public.project_requests(uuid), public.save_project(jsonb), public.set_project(uuid, jsonb),
  public.delete_project(uuid), public.ask_project(uuid, text, text), public.withdraw_project_request(uuid),
  public.answer_project_request(uuid, boolean, text) to authenticated;

-- A project borrows as one (P9.04): its team and its mentor.
create or replace function app.loan_groups()
returns table (source text, id uuid, name text, about text, members jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  select 'team', t.id, coalesce(t.name, 'Team ' || t.nth), concat_ws(', ', w.name, g.name), m.members
    from (select x.id, x.workshop, x.grp, nullif(btrim(x.name), '') as name,
                 row_number() over (partition by x.workshop, x.grp order by x.position, x.id) as nth
            from public.workshop_teams x) t
    join public.workshops w on w.id = t.workshop
    left join public.workshop_groups g on g.id = t.grp
    cross join lateral (
      select jsonb_agg(jsonb_build_object('person', p.id, 'name', p.full_name) order by p.full_name, p.id) as members
        from public.workshop_places l
        join public.workshop_applications a on a.id = l.application and a.status = 'accepted'
        join public.profiles p on p.id = a.person
       where l.team = t.id) m
   where m.members is not null
  union all
  select 'project', j.id, j.name, null, m.members
    from public.projects j
    cross join lateral (
      select jsonb_agg(jsonb_build_object('person', p.id, 'name', p.full_name) order by p.full_name, p.id) as members
        from public.profiles p
       where p.closed_at is null and (p.id = j.mentor or app.on_project(p.id, j.id))) m
   where j.removed_at is null and m.members is not null;
$$;
comment on function app.loan_groups() is 'Who borrows as one (P9.04): the teams of the workshops, and the projects.';

-- The audit log: made, changed, hidden, deleted; who joined and left.
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('''place'', case l.subject', '''place'', case l.subject when ''projects'' then coalesce(l.new, l.old) ->> ''name''
          when ''project_people'' then (select j.name from public.projects j where j.id = (coalesce(l.new, l.old) ->> ''project'')::uuid)'),
    ('when l.subject = ''star_rules'' then ''star_rules_changed''',
     'when l.subject = ''star_rules'' then ''star_rules_changed''
        when l.subject = ''projects'' and l.action = ''insert'' then ''project_made''
        when l.subject = ''projects'' and l.action = ''update'' then case
          when l.old ->> ''removed_at'' is null and l.new ->> ''removed_at'' is not null then ''project_deleted''
          when l.old ->> ''hidden_at'' is null and l.new ->> ''hidden_at'' is not null then ''project_hidden''
          when l.old ->> ''hidden_at'' is not null and l.new ->> ''hidden_at'' is null then ''project_shown''
          when l.old - ''updated_at'' <> l.new - ''updated_at'' then ''project_changed'' end
        when l.subject = ''project_people'' and l.action = ''insert'' then ''project_joined''
        when l.subject = ''project_people'' and l.action = ''delete'' then ''project_left''')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
