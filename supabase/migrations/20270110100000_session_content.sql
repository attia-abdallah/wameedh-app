-- P1.15 and P1.07: a session's text and its files (Figma, phase 3).
-- * Formatted text is a list of blocks, never HTML: paragraphs, bulleted and numbered lists,
--   code, tables, pictures and videos. `app.valid_blocks` refuses anything else, and links
--   that aren't http, https or mailto; whatever keeps long text checks it with this (tasks
--   and meetings next).
-- * A session has `body` (its text) and `files` (what is attached, in order: files on the
--   club's Drive, or links). What was sent for a workshop's sessions is in `session_files`;
--   one that no session shows any more goes to the Drive's trash.
-- * The part "Session content" is filled once a session has either.

-- Every stretch of text is pieces with their marks, as in a notification (app.valid_pieces).
create function app.valid_blocks(body jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select case when jsonb_typeof(body) is distinct from 'array' then false else
    jsonb_array_length(body) <= 500
    and octet_length(body::text) <= 400000
    and not exists (
      select 1 from jsonb_array_elements(body) b
       where case
         when jsonb_typeof(b) <> 'object' then true
         when b ->> 'k' = 'p' then
           exists (select 1 from jsonb_object_keys(b) k where k not in ('k', 'c'))
           or not coalesce(app.valid_pieces(b -> 'c'), false)
         when b ->> 'k' in ('ul', 'ol') then
           exists (select 1 from jsonb_object_keys(b) k where k not in ('k', 'items'))
           or jsonb_typeof(b -> 'items') is distinct from 'array'
           or jsonb_array_length(b -> 'items') not between 1 and 200
           or exists (select 1 from jsonb_array_elements(b -> 'items') i where not coalesce(app.valid_pieces(i), false))
         when b ->> 'k' = 'code' then
           exists (select 1 from jsonb_object_keys(b) k where k not in ('k', 't'))
           or jsonb_typeof(b -> 't') is distinct from 'string'
           or length(b ->> 't') not between 1 and 20000
         when b ->> 'k' = 'table' then
           exists (select 1 from jsonb_object_keys(b) k where k not in ('k', 'rows'))
           or jsonb_typeof(b -> 'rows') is distinct from 'array'
           or jsonb_array_length(b -> 'rows') not between 1 and 50
           or exists (select 1 from jsonb_array_elements(b -> 'rows') r
                       where case when jsonb_typeof(r) <> 'array' then true else
                         jsonb_array_length(r) not between 1 and 10
                         or jsonb_array_length(r) <> jsonb_array_length(b -> 'rows' -> 0)
                         or exists (select 1 from jsonb_array_elements(r) c where not coalesce(app.valid_pieces(c), false)) end)
         when b ->> 'k' in ('picture', 'video') then
           exists (select 1 from jsonb_object_keys(b) k where k not in ('k', 'file', 'name', 'gif'))
           or coalesce(b ->> 'file', '') !~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$'
           or (b ? 'name' and (jsonb_typeof(b -> 'name') <> 'string' or length(b ->> 'name') > 300))
           or (b ? 'gif' and jsonb_typeof(b -> 'gif') <> 'boolean')
         else true end)
  end;
$$;
comment on function app.valid_blocks(jsonb) is 'Formatted text: whether these are blocks the app knows, with safe links only.';
revoke all on function app.valid_blocks(jsonb) from public, anon, authenticated;

-- What is attached: [{ file, pages? } | { link, name? }].
create function app.valid_attached(files jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select case when jsonb_typeof(files) is distinct from 'array' then false else
    jsonb_array_length(files) <= 50
    and not exists (
      select 1 from jsonb_array_elements(files) f
       where case
         when jsonb_typeof(f) <> 'object' then true
         when f ? 'file' then
           exists (select 1 from jsonb_object_keys(f) k where k not in ('file', 'pages'))
           or coalesce(f ->> 'file', '') !~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$'
           or (f ? 'pages' and coalesce(f ->> 'pages', '') !~ '^[1-9][0-9]{0,4}$')
         else
           exists (select 1 from jsonb_object_keys(f) k where k not in ('link', 'name'))
           or coalesce(f ->> 'link', '') !~ '^https?://[^\s"<>]+$' or length(f ->> 'link') > 2000
           or (f ? 'name' and (jsonb_typeof(f -> 'name') <> 'string' or length(f ->> 'name') > 300)) end)
  end;
$$;
revoke all on function app.valid_attached(jsonb) from public, anon, authenticated;

alter table public.workshop_sessions
  add column body jsonb not null default '[]' check (app.valid_blocks(body)),
  add column files jsonb not null default '[]' check (app.valid_attached(files));
comment on column public.workshop_sessions.body is 'Its text, as blocks (app.valid_blocks).';
comment on column public.workshop_sessions.files is 'What is attached to it, in order: files of session_files, or links.';

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''session_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create table public.session_files (
  file uuid primary key references public.files (id) on delete cascade,
  workshop uuid not null references public.workshops (id) on delete cascade,
  sent_at timestamptz not null default now()
);
create index session_files_workshop on public.session_files (workshop);
comment on table public.session_files is 'P1.15: the files sent for a workshop''s sessions, attached to one or in its text.';
alter table public.session_files enable row level security;
revoke all on public.session_files from public, anon, authenticated, service_role;

-- Whether a session of its own workshop has it, in its text or attached.
create function app.session_shows(file uuid, workshop uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.workshop_sessions s
                  where s.workshop = session_shows.workshop
                    and (s.body @> jsonb_build_array(jsonb_build_object('file', session_shows.file))
                         or s.files @> jsonb_build_array(jsonb_build_object('file', session_shows.file))));
$$;
revoke all on function app.session_shows(uuid, uuid) from public, anon, authenticated;

-- Who may write a session's text and attach files: whoever edits the sessions, or was asked
-- for the content.
create function app.edits_content(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.edits_part(edits_content.person, 'content', edits_content.w), false)
      or coalesce(app.edits_part(edits_content.person, 'sessions', edits_content.w), false);
$$;
revoke all on function app.edits_content(uuid, uuid) from public, anon, authenticated;

-- A session's text or files as they are to be kept: `was` when the app says nothing about
-- them (an older app doesn't know them), and only files sent for this workshop.
create function app.session_content(w uuid, session jsonb, part text, was jsonb)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  now_is jsonb := session -> part;
begin
  if now_is is null or jsonb_typeof(now_is) = 'null' then
    return coalesce(was, '[]'::jsonb);
  end if;
  if not (case part when 'body' then app.valid_blocks(now_is) else app.valid_attached(now_is) end) then
    raise exception 'Not a text or files the app knows' using errcode = '22023';
  end if;
  if exists (select 1 from jsonb_array_elements(now_is) b
              where b ? 'file' and not exists (select 1 from public.session_files f
                                                where f.workshop = w and f.file = (b ->> 'file')::uuid)) then
    raise exception 'A file that was not sent for this workshop' using errcode = '22023';
  end if;
  return now_is;
end;
$$;
revoke all on function app.session_content(uuid, jsonb, text, jsonb) from public, anon, authenticated;

-- What is attached, with each file's name, kind and size, as the app lists it.
create function app.session_attached(files jsonb)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(case when a.v ? 'file' then
             a.v || jsonb_build_object('name', f.name, 'mime', f.mime, 'size', f.size) else a.v end order by a.n)
    from jsonb_array_elements(session_attached.files) with ordinality a (v, n)
    left join public.files f on f.id = (a.v ->> 'file')::uuid
   where not a.v ? 'file' or f.id is not null;
$$;
revoke all on function app.session_attached(jsonb) from public, anon, authenticated;

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.save_workshop_sessions(uuid, text, jsonb)',
     'prepare = nullif(btrim(s ->> ''prepare''), '''')',
     'prepare = nullif(btrim(s ->> ''prepare''), ''''),
        body = app.session_content(x.workshop, s, ''body'', x.body),
        files = app.session_content(x.workshop, s, ''files'', x.files)'),
    ('public.save_workshop_sessions(uuid, text, jsonb)',
     'starts, ends, room, prepare)', 'starts, ends, room, prepare, body, files)'),
    ('public.save_workshop_sessions(uuid, text, jsonb)',
     'nullif(btrim(s ->> ''prepare''), ''''))',
     'nullif(btrim(s ->> ''prepare''), ''''),
              app.session_content(save_workshop_sessions.workshop, s, ''body'', null),
              app.session_content(save_workshop_sessions.workshop, s, ''files'', null))'),
    ('public.workshop_editor(uuid)', '''prepare'', s.prepare)',
     '''prepare'', s.prepare,
        ''body'', case when s.body <> ''[]'' then s.body end, ''files'', app.session_attached(s.files))'),
    ('public.workshop_editor(uuid)', '''filled'', jsonb_build_object(',
     '''limits'', jsonb_build_object(''pictures'', app.upload_limit(''pictures''), ''videos'', app.upload_limit(''videos'')),
    ''filled'', jsonb_build_object(
      ''content'', not ''content'' = any (app.workshop_missing(w)),'),
    ('app.audit_session()', '(old.title, old.prepare) is not distinct from (new.title, new.prepare)',
     '(old.title, old.prepare, old.body, old.files) is not distinct from (new.title, new.prepare, new.body, new.files)'),
    ('app.workshop_missing(public.workshops)', '''content'',',
     'case when not exists (select 1 from public.workshop_sessions s
                           where s.workshop = w.id and (s.body <> ''[]'' or s.files <> ''[]'')) then ''content'' end,'),
    -- Deleting a workshop (P1.12) sends its sessions' files to the trash too.
    ('public.workshop_delete(uuid, uuid, boolean)', 'or f.id in (select p.file from public.question_pictures p where p.workshop = w.id)',
     'or f.id in (select p.file from public.question_pictures p where p.workshop = w.id)
      or f.id in (select p.file from public.session_files p where p.workshop = w.id)')
  ) v (fn, old, new) loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% isn''t as expected: %', f.fn, f.old; end if;
    execute now_is;
  end loop;
end;
$do$;

-- P1.15 for whoever was only asked for the session content: one session's text and files.
create function public.save_session_content(workshop uuid, session uuid, content jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_part(save_session_content.workshop, 'content');
  update public.workshop_sessions x
     set body = app.session_content(x.workshop, content, 'body', x.body),
         files = app.session_content(x.workshop, content, 'files', x.files)
   where x.id = save_session_content.session and x.workshop = save_session_content.workshop;
  if not found then
    raise exception 'No such session' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.save_session_content(uuid, uuid, jsonb) is 'P1.15: a session''s text and files, for the content''s ticket.';
revoke all on function public.save_session_content(uuid, uuid, jsonb) from public, anon;
grant execute on function public.save_session_content(uuid, uuid, jsonb) to authenticated;

-- The functions below are the server's: it says who is asking.

-- The workshop's name and the app's own limits, when this person may send it a file; else null.
create function public.session_file_place(viewer uuid, workshop uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('name', w.name,
           'pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos')))
    from public.workshops w
   where w.id = session_file_place.workshop and app.edits_content(session_file_place.viewer, w.id);
$$;
comment on function public.session_file_place(uuid, uuid) is 'P1.15: where a session''s file goes and how big it may be; the server asks.';
revoke all on function public.session_file_place(uuid, uuid) from public, anon, authenticated;
grant execute on function public.session_file_place(uuid, uuid) to service_role;

create function public.session_file_add(viewer uuid, workshop uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not app.edits_content(viewer, session_file_add.workshop) then
    return null;
  end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
  values (session_file_add.file ->> 'drive_id', session_file_add.file ->> 'thumb',
          session_file_add.file ->> 'name', session_file_add.file ->> 'mime',
          (session_file_add.file ->> 'size')::bigint, 'session_file', viewer)
  returning id into made;
  insert into public.session_files (file, workshop) values (made, session_file_add.workshop);
  return made;
end;
$$;
comment on function public.session_file_add(uuid, uuid, jsonb) is 'P1.15: records a file sent for a session; the server asks.';
revoke all on function public.session_file_add(uuid, uuid, jsonb) from public, anon, authenticated;
grant execute on function public.session_file_add(uuid, uuid, jsonb) to service_role;

-- Where a file is on the Drive, for whoever writes the content, and once a session has it for
-- the workshop's team and, when it is posted, for who was accepted and knows it.
create function public.session_file_opens(viewer uuid, file uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'mime', f.mime, 'name', f.name))
    from public.session_files p
    join public.files f on f.id = p.file
    join public.workshops w on w.id = p.workshop
   where p.file = session_file_opens.file and session_file_opens.viewer is not null
     and (app.edits_content(session_file_opens.viewer, w.id)
          or (app.session_shows(p.file, w.id)
              and (coalesce(app.helps_run(session_file_opens.viewer, w.id), false)
                   or (w.published_at is not null
                       and exists (select 1 from public.workshop_applications a
                                    where a.workshop = w.id and a.person = session_file_opens.viewer
                                      and a.status = 'accepted' and a.answered_at is not null)))));
$$;
comment on function public.session_file_opens(uuid, uuid) is 'P1.15, P1.07: where a session''s file is, for who may open it; the server asks.';
revoke all on function public.session_file_opens(uuid, uuid) from public, anon, authenticated;
grant execute on function public.session_file_opens(uuid, uuid) to service_role;

-- The files of a workshop no session has, for the trash: those of `files`, and any sent a
-- week ago. `gone`: the Drive has them in its trash, and the app forgets them. Null: not
-- theirs to change.
create function public.session_files_unused(viewer uuid, workshop uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  asked uuid[] := coalesce(session_files_unused.files, '{}');
  found_them jsonb;
begin
  if not app.edits_content(viewer, session_files_unused.workshop) then
    return null;
  end if;
  if session_files_unused.gone then
    delete from public.files f using public.session_files p
     where p.file = f.id and p.workshop = session_files_unused.workshop
       and f.id = any (asked) and not app.session_shows(f.id, p.workshop);
    return '[]'::jsonb;
  end if;
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', u.id, 'file', u.drive_id, 'thumb', u.thumb_drive_id))), '[]'::jsonb)
    into found_them
    from (select f.id, f.drive_id, f.thumb_drive_id
            from public.session_files p join public.files f on f.id = p.file
           where p.workshop = session_files_unused.workshop
             and (f.id = any (asked) or p.sent_at < now() - interval '7 days')
             and not app.session_shows(f.id, p.workshop)
           order by p.sent_at limit 50) u;
  return found_them;
end;
$$;
comment on function public.session_files_unused(uuid, uuid, uuid[], boolean) is 'P1.15: a workshop''s files that go to the Drive''s trash; the server asks.';
revoke all on function public.session_files_unused(uuid, uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.session_files_unused(uuid, uuid, uuid[], boolean) to service_role;
