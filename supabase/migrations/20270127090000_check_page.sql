-- P4.08 and P4.07: what the check page of a certificate shows beside the name, the student ID,
-- the workshop and the month: for a whole workshop, then changed for one person.
-- Nothing of a workshop is shown until somebody with the certificates power says so.

create table public.workshop_check_pages (
  workshop uuid primary key references public.workshops (id) on delete cascade,
  covered boolean not null default false,
  repo boolean not null default false,
  -- The final project: a text for everyone, what they handed in, their repository.
  body text check (length(body) <= 1000),
  hand_ins boolean not null default false,
  repos boolean not null default false,
  files jsonb not null default '[]' check (app.valid_attached(files)),
  -- The other tasks whose hand-ins are shown.
  tasks uuid[] not null default '{}'
);
comment on table public.workshop_check_pages is 'P4.08: what the check pages of a workshop''s certificates show; no row is nothing.';

-- One certificate's own. A null follows the workshop; an empty one hides that part.
create table public.certificate_check_pages (
  certificate uuid primary key references public.certificates (id) on delete cascade,
  body text check (length(body) <= 1000),
  hand_ins uuid[],
  repo text check (repo = '' or (length(repo) <= 300 and repo ~ '^https://github\.com/[^/?#[:space:]"<>]+/[^/?#[:space:]"<>]+/?$')),
  files jsonb not null default '[]' check (app.valid_attached(files))
);
comment on table public.certificate_check_pages is 'P4.08: what one certificate''s check page shows instead.';

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''check_page_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create table public.check_page_files (
  file uuid primary key references public.files (id) on delete cascade,
  workshop uuid references public.workshops (id) on delete set null,
  sent_at timestamptz not null default now()
);
create index check_page_files_workshop on public.check_page_files (workshop);
comment on table public.check_page_files is 'P4.08: the files sent for check pages, a README for example.';

alter table public.workshop_check_pages enable row level security;
alter table public.certificate_check_pages enable row level security;
alter table public.check_page_files enable row level security;
revoke all on public.workshop_check_pages, public.certificate_check_pages, public.check_page_files
  from public, anon, authenticated, service_role;

-- The final project: the last task that counts.
create function app.project_task(w uuid)
returns uuid
language sql
stable
security definer
set search_path = ''
as $$
  select t.id from public.workshop_tasks t where t.workshop = project_task.w and t.counts order by t.position desc, t.id desc limit 1;
$$;

-- What someone handed in for a workshop, never what they are still putting together.
create function app.handed_in(w uuid, who uuid)
returns table (task uuid, n int, item jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  select s.task, f.n::int, f.v
    from app.task_standing(handed_in.w, null, handed_in.who) s
    join public.task_work k on k.id = s.work and k.handed_at is not null
    cross join lateral jsonb_array_elements(coalesce(app.session_attached(k.files), '[]'::jsonb)) with ordinality f (v, n)
   where handed_in.w is not null and handed_in.who is not null;
$$;

create function app.is_repo(link text)
returns boolean
language sql
immutable
set search_path = ''
as $$ select coalesce(link ~ '^https?://(www\.)?github\.com/[^/?#]+/[^/?#]+', false) $$;

-- The workshop's own repository: the first its sessions link to.
create function app.workshop_repo(w uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select f.v ->> 'link' from public.workshop_sessions s, jsonb_array_elements(s.files) with ordinality f (v, n)
   where s.workshop = workshop_repo.w and app.is_repo(f.v ->> 'link') order by s.position, f.n limit 1;
$$;

-- What it covered, in the words of its sessions.
create function app.workshop_covered(w uuid)
returns text[]
language sql
stable
security definer
set search_path = ''
as $$
  select array_agg(btrim(s.title) order by s.position, s.id) from public.workshop_sessions s
   where s.workshop = workshop_covered.w and btrim(coalesce(s.title, '')) <> '';
$$;

-- What a certificate's check page shows beside its facts. Parts with nothing in them are left out.
create function app.check_page(c public.certificates)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshop_check_pages;
  o public.certificate_check_pages;
  project uuid := app.project_task(c.workshop);
  words text;
  repo text;
  sent jsonb;
  shown jsonb;
begin
  select * into w from public.workshop_check_pages x where x.workshop = c.workshop;
  select * into o from public.certificate_check_pages x where x.certificate = c.id;
  -- An organiser's certificate is not for a project of theirs.
  if c.side <> 'attendee' then
    w.body := null; w.hand_ins := false; w.repos := false; w.files := '[]'; w.tasks := '{}';
  end if;
  words := nullif(btrim(coalesce(o.body, w.body, '')), '');
  repo := nullif(coalesce(o.repo, case when w.repos then (
    select h.item ->> 'link' from app.handed_in(c.workshop, c.person) h
     where h.task = project and app.is_repo(h.item ->> 'link') order by h.n limit 1) end), '');
  select jsonb_agg(h.item || '{"theirs": true}'::jsonb order by t.position, h.n) into sent
    from app.handed_in(c.workshop, c.person) h join public.workshop_tasks t on t.id = h.task
   where h.item ? 'file'
     and case when o.hand_ins is not null then h.item ->> 'file' = any (o.hand_ins::text[])
              else coalesce(w.hand_ins, false) and h.task = project end;
  sent := coalesce(sent, '[]'::jsonb) || coalesce(app.session_attached(o.files), '[]'::jsonb) || coalesce(app.session_attached(w.files), '[]'::jsonb);
  -- The other tasks, unless their files were picked one by one.
  if o.hand_ins is null and coalesce(w.tasks, '{}') <> '{}' then
    select jsonb_agg(x.v order by x.position) into shown from (
      select t.position, jsonb_strip_nulls(jsonb_build_object('n', app.task_number(t), 'title', t.title,
               'files', jsonb_agg(h.item || '{"theirs": true}'::jsonb order by h.n))) as v
        from app.handed_in(c.workshop, c.person) h join public.workshop_tasks t on t.id = h.task
       where h.task = any (w.tasks) and h.task is distinct from project
       group by t.id) x;
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'covered', case when w.covered then to_jsonb(app.workshop_covered(c.workshop)) end,
    'repo', case when w.repo then app.workshop_repo(c.workshop) end,
    'project', nullif(jsonb_strip_nulls(jsonb_build_object('text', words, 'repo', repo, 'files', nullif(sent, '[]'::jsonb))), '{}'::jsonb),
    'tasks', shown));
end;
$$;

-- The page that sets it. `certificate`: one person's part too.
-- Errors: 42501, P0002.
create function public.check_page_setup(workshop uuid default null, certificate uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  c public.certificates;
  w public.workshops;
  p public.workshop_check_pages;
  o public.certificate_check_pages;
  project uuid;
begin
  if check_page_setup.certificate is not null then
    select * into c from public.certificates x where x.id = check_page_setup.certificate;
    if not found then raise exception 'No such certificate' using errcode = 'P0002'; end if;
  end if;
  select * into w from public.workshops x
   where x.id = case when c.id is not null then c.workshop else check_page_setup.workshop end;
  if c.id is null and w.id is null then raise exception 'No such workshop' using errcode = 'P0002'; end if;
  if not coalesce(app.confirms(me, false, w.id), false) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  select * into p from public.workshop_check_pages x where x.workshop = w.id;
  select * into o from public.certificate_check_pages x where x.certificate = c.id;
  project := app.project_task(w.id);
  return jsonb_strip_nulls(jsonb_build_object(
    'may_edit', app.confirms(me, true, w.id),
    'workshop', case when w.id is not null then jsonb_build_object('id', w.id, 'name', w.name) end,
    'covered', to_jsonb(app.workshop_covered(w.id)), 'repo', app.workshop_repo(w.id),
    'whole', case when w.id is not null then jsonb_build_object('covered', coalesce(p.covered, false), 'repo', coalesce(p.repo, false),
      'text', coalesce(p.body, ''), 'hand_ins', coalesce(p.hand_ins, false), 'repos', coalesce(p.repos, false),
      'files', coalesce(app.session_attached(p.files), '[]'::jsonb), 'tasks', to_jsonb(coalesce(p.tasks, '{}'))) end,
    'tasks', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'n', app.task_number(t), 'title', t.title,
                       'project', nullif(t.id = project, false))) order by t.position, t.id)
                from public.workshop_tasks t where t.workshop = w.id),
    'one', case when c.id is not null then jsonb_strip_nulls(jsonb_build_object(
      'id', c.id, 'name', c.name, 'side', c.side, 'person', c.person, 'about', c.about, 'month', to_char(c.month, 'YYYY-MM'),
      'student_id', coalesce(c.student_id, app.student_id(c.person)),
      'text', o.body, 'repo', o.repo, 'picked', to_jsonb(o.hand_ins), 'files', coalesce(app.session_attached(o.files), '[]'::jsonb),
      'sent', (select jsonb_agg(h.item || jsonb_build_object('task', h.task) order by t.position, h.n)
                 from app.handed_in(c.workshop, c.person) h join public.workshop_tasks t on t.id = h.task))) end));
end;
$$;
comment on function public.check_page_setup(uuid, uuid) is 'P4.08: what the check page shows, for whoever sets it.';

-- The files of a page: those it already had, and new ones sent for check pages of this workshop.
create function app.check_page_attached(w uuid, files jsonb, was jsonb)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if files is null or jsonb_typeof(files) = 'null' then return '[]'::jsonb; end if;
  if not app.valid_attached(files) or exists (
       select 1 from jsonb_array_elements(files) f
        where f ? 'file' and not coalesce(was, '[]'::jsonb) @> jsonb_build_array(jsonb_build_object('file', f ->> 'file'))
          and not exists (select 1 from public.check_page_files x
                           where x.file = (f ->> 'file')::uuid and x.workshop is not distinct from check_page_attached.w)) then
    raise exception 'Not files the app knows' using errcode = '22023';
  end if;
  return files;
end;
$$;

-- Errors: 42501, P0002, 22023.
create function public.save_check_page(workshop uuid, page jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  chosen uuid[];
begin
  if not coalesce(app.confirms(me, true, save_check_page.workshop), false) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  perform 1 from public.workshops x where x.id = save_check_page.workshop for update;
  if not found then raise exception 'No such workshop' using errcode = 'P0002'; end if;
  select coalesce(array_agg(t.id), '{}') into chosen from public.workshop_tasks t
   where t.workshop = save_check_page.workshop and coalesce(page -> 'tasks', '[]'::jsonb) ? t.id::text;
  insert into public.workshop_check_pages as p (workshop, covered, repo, body, hand_ins, repos, files, tasks)
  values (save_check_page.workshop, coalesce((page ->> 'covered')::boolean, false), coalesce((page ->> 'repo')::boolean, false),
          nullif(btrim(page ->> 'text'), ''), coalesce((page ->> 'hand_ins')::boolean, false), coalesce((page ->> 'repos')::boolean, false),
          app.check_page_attached(save_check_page.workshop, page -> 'files',
            (select x.files from public.workshop_check_pages x where x.workshop = save_check_page.workshop)), chosen)
  on conflict (workshop) do update set covered = excluded.covered, repo = excluded.repo, body = excluded.body,
    hand_ins = excluded.hand_ins, repos = excluded.repos, files = excluded.files, tasks = excluded.tasks;
exception
  when check_violation or invalid_text_representation then raise exception 'Not a check page' using errcode = '22023';
end;
$$;
comment on function public.save_check_page(uuid, jsonb) is 'P4.08: what every check page of a workshop shows.';

create function public.save_certificate_check(certificate uuid, page jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  c public.certificates;
  chosen uuid[];
begin
  select * into c from public.certificates x where x.id = save_certificate_check.certificate for update;
  if not found then raise exception 'No such certificate' using errcode = 'P0002'; end if;
  if not coalesce(app.confirms(me, true, c.workshop), false) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  -- Only what they handed in themselves.
  if jsonb_typeof(page -> 'picked') = 'array' then
    select coalesce(array_agg((h.item ->> 'file')::uuid), '{}') into chosen
      from app.handed_in(c.workshop, c.person) h where h.item ? 'file' and (page -> 'picked') ? (h.item ->> 'file');
  end if;
  insert into public.certificate_check_pages (certificate, body, hand_ins, repo, files)
  values (c.id, btrim(page ->> 'text'), chosen, btrim(page ->> 'repo'),
          app.check_page_attached(c.workshop, page -> 'files',
            (select x.files from public.certificate_check_pages x where x.certificate = c.id)))
  on conflict (certificate) do update set body = excluded.body, hand_ins = excluded.hand_ins, repo = excluded.repo, files = excluded.files;
exception
  when check_violation or invalid_text_representation then raise exception 'Not a check page' using errcode = '22023';
end;
$$;
comment on function public.save_certificate_check(uuid, jsonb) is 'P4.08: what one certificate''s check page shows instead.';

create or replace function public.check_certificate(which text)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select case when c.state = 'withdrawn' then jsonb_build_object('code', c.code, 'withdrawn', true)
    else jsonb_strip_nulls(jsonb_build_object('code', c.code, 'id', c.id, 'name', c.given ->> 'name',
      'student_id', coalesce(c.student_id, app.student_id(c.person)),
      'about', c.given ->> 'about', 'month', c.given ->> 'month', 'line', c.given ->> 'line', 'role', c.role,
      -- On the club's own page the check page can draw it; another design is a file of the club's.
      'president', c.given ->> 'president', 'plain', c.given ->> 'design' is null and c.given ->> 'layout' is null,
      'page', nullif(app.check_page(c), '{}'::jsonb))) end
    from public.certificates c
   where c.state in ('confirmed', 'withdrawn')
     and (c.id::text = lower(btrim(which)) or c.code = upper(btrim(which)));
$$;

-- The server's. A file anyone may open: only while a check page shows it.
create function public.check_page_file_opens(which text, file uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'name', f.name)
    from public.certificates c join public.files f on f.id = check_page_file_opens.file
   where c.state = 'confirmed' and (c.id::text = lower(btrim(which)) or c.code = upper(btrim(which)))
     and jsonb_path_exists(app.check_page(c), '$.**.file ? (@ == $f)', jsonb_build_object('f', f.id::text));
$$;
comment on function public.check_page_file_opens(text, uuid) is 'P4.07: where a file of a check page is; the server asks.';

-- Whoever sets the page looks at what they pick from, before anyone else can.
create function public.check_page_file_sees(viewer uuid, file uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'name', f.name)
    from public.check_page_files p join public.files f on f.id = p.file
   where p.file = check_page_file_sees.file and viewer is not null and app.confirms(viewer, false, p.workshop);
$$;
comment on function public.check_page_file_sees(uuid, uuid) is 'P4.08: where a file sent for a check page is; the server asks.';

create function public.check_page_file_place(viewer uuid, workshop uuid default null)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
           'name', (select w.name from public.workshops w where w.id = check_page_file_place.workshop),
           'pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))
   where viewer is not null and app.confirms(viewer, true, check_page_file_place.workshop)
     and (check_page_file_place.workshop is null or exists (select 1 from public.workshops w where w.id = check_page_file_place.workshop));
$$;
comment on function public.check_page_file_place(uuid, uuid) is 'P4.08: where a file goes and how big it may be; the server asks.';

create function public.check_page_file_add(viewer uuid, workshop uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if public.check_page_file_place(viewer, check_page_file_add.workshop) is null then return null; end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (check_page_file_add.file ->> 'drive_id', check_page_file_add.file ->> 'name', check_page_file_add.file ->> 'mime',
          (check_page_file_add.file ->> 'size')::bigint, 'check_page_file', viewer)
  returning id into made;
  insert into public.check_page_files (file, workshop) values (made, check_page_file_add.workshop);
  return made;
end;
$$;
comment on function public.check_page_file_add(uuid, uuid, jsonb) is 'P4.08: records a file that was sent; the server asks.';

-- Files no page has, for the trash: those of `files`, and any of a week ago. As workshop_task_files_unused.
create function public.check_page_files_unused(viewer uuid, workshop uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  unused uuid[];
begin
  if not coalesce(viewer is not null and app.confirms(viewer, true, check_page_files_unused.workshop), false) then return null; end if;
  select coalesce(array_agg(u.file), '{}') into unused from (
    select p.file from public.check_page_files p
      cross join lateral (select jsonb_build_array(jsonb_build_object('file', p.file)) as v) one
     where p.workshop is not distinct from check_page_files_unused.workshop
       and (p.file = any (coalesce(check_page_files_unused.files, '{}')) or (not gone and p.sent_at < now() - interval '7 days'))
       and not exists (select 1 from public.workshop_check_pages x where x.files @> one.v)
       and not exists (select 1 from public.certificate_check_pages x where x.files @> one.v)
     order by p.sent_at limit 50) u;
  if gone then
    delete from public.files f where f.id = any (unused);
    return '[]'::jsonb;
  end if;
  return coalesce((select jsonb_agg(jsonb_build_object('id', f.id, 'file', f.drive_id)) from public.files f where f.id = any (unused)), '[]'::jsonb);
end;
$$;
comment on function public.check_page_files_unused(uuid, uuid, uuid[], boolean) is 'P4.08: files that go to the Drive''s trash; the server asks.';

do $do$
declare
  f regprocedure;
  was text := pg_get_functiondef('public.workshop_delete(uuid, uuid, boolean)'::regprocedure);
  old text := 'or f.id in (select p.file from public.session_files p where p.workshop = w.id)';
  now_is text := replace(was, old, old || E'\n      or f.id in (select p.file from public.check_page_files p where p.workshop = w.id)');
begin
  if now_is = was then raise exception 'workshop_delete isn''t as expected'; end if;
  execute now_is;
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where (n.nspname = 'app' and p.proname in ('project_task', 'handed_in', 'is_repo', 'workshop_repo', 'workshop_covered', 'check_page', 'check_page_attached'))
               or (n.nspname = 'public' and p.proname in ('check_page_setup', 'save_check_page', 'save_certificate_check', 'check_page_file_opens',
                     'check_page_file_sees', 'check_page_file_place', 'check_page_file_add', 'check_page_files_unused')) loop
    execute format('revoke all on function %s from public, anon, authenticated, service_role', f);
    if f::text ~ 'check_page_files?_' then
      execute format('grant execute on function %s to service_role', f);
    end if;
  end loop;
end;
$do$;
grant execute on function public.check_page_setup(uuid, uuid), public.save_check_page(uuid, jsonb), public.save_certificate_check(uuid, jsonb) to authenticated;
