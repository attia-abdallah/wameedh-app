-- P7.08 A paper's page: adding and changing one, what they answered, its scans, and the
-- writer's own parts. The scans sit in Official papers on the club Drive; one taken off a
-- paper, never saved with one, or whose paper is deleted goes to the Drive's trash too. They
-- can hold personal data: only who reads the archive opens them, or who added that paper.

alter table public.papers add column parts jsonb not null default '[]' check (jsonb_typeof(parts) = 'array');
comment on column public.papers.parts is 'P7.08: the writer''s own parts, a link, a date or a field: {kind, label, value}.';

-- Added to the list of purposes as it stands, whatever other migrations put there.
do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''paper_scan''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create table public.paper_scans (
  file uuid primary key references public.files (id) on delete cascade,
  -- None: sent, and its paper isn't saved yet.
  paper uuid references public.papers (id) on delete set null,
  -- A scan of the answer, not of the paper: the update it came with.
  step uuid references public.paper_updates (id) on delete set null,
  position int not null default 0,
  -- Taken off its paper: the server sends it to the trash, then forgets it.
  dropped boolean not null default false,
  sent_at timestamptz not null default now()
);
create index paper_scans_paper on public.paper_scans (paper, position);
create index paper_scans_step on public.paper_scans (step);
create index paper_scans_loose on public.paper_scans (sent_at) where paper is null;
comment on table public.paper_scans is 'P7.08: the scans of papers and of their answers, in order.';
alter table public.paper_scans enable row level security;
revoke all on public.paper_scans from public, anon, authenticated, service_role;

-- The papers this person changes: every one with view and edit, their own with edit alone.
create function app.changes_paper(person uuid, paper uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(changes_paper.person, 'archive', true, null), false) and exists (
    select 1 from public.papers p
     where p.id = changes_paper.paper
       and (p.added_by = changes_paper.person
            or coalesce(app.holds(changes_paper.person, 'archive', false, null), false)));
$$;
revoke all on function app.changes_paper(uuid, uuid) from public, anon, authenticated;

-- A paper's scans, or an answer's, as the app shows them.
create function app.scans_of(paper uuid, step uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(jsonb_build_object('id', f.id, 'name', f.name, 'mime', f.mime) order by s.position, s.sent_at, f.id)
    from public.paper_scans s join public.files f on f.id = s.file
   where s.paper = scans_of.paper and s.step is not distinct from scans_of.step and not s.dropped;
$$;
revoke all on function app.scans_of(uuid, uuid) from public, anon, authenticated;

create or replace function public.papers_book()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  reads boolean;
  edits boolean;
begin
  reads := me is not null and coalesce(app.holds(me, 'archive', false, null), false);
  edits := me is not null and coalesce(app.holds(me, 'archive', true, null), false);
  if not (reads or edits) then
    raise exception 'Official papers need the archive power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'edit', edits,
    -- Sees only what they added.
    'limited', not reads,
    'papers', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', p.id, 'title', p.title, 'followed', p.followed, 'recipient', p.recipient,
        'day', to_char(p.day, 'YYYY-MM-DD'), 'status', p.status,
        'by', (select r.full_name from public.profiles r where r.id = p.added_by),
        'title_name', t.name, 'title_builtin', t.builtin,
        'parts', nullif(p.parts, '[]'::jsonb),
        'scans', app.scans_of(p.id, null),
        'updates', (select jsonb_agg(jsonb_build_object(
                             'by', (select r.full_name from public.profiles r where r.id = u.author),
                             'on', to_char(u.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
                             'at', to_char(u.created_at at time zone 'Africa/Algiers', 'HH24:MI'),
                             'status', u.status, 'body', u.body,
                             'scans', app.scans_of(p.id, u.id)) order by u.created_at, u.id)
                      from public.paper_updates u where u.paper = p.id)))
        order by p.day desc, p.created_at desc, p.id desc)
        from public.papers p left join public.titles t on t.id = p.added_as
       where reads or p.added_by = me), '[]'::jsonb));
end;
$$;

-- Adds a paper, or changes one: `{id?, title, followed, recipient, day, parts, scans}`, the
-- scans being the ids of the files it has, in order. Changed from kept to followed, it waits.
-- Errors: 42501 (without the power), P0002 (gone, or not theirs), 22023 (without a title).
create function public.save_paper(paper jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  x jsonb := save_paper.paper;
  p_id uuid := app.typed(x ->> 'id')::uuid;
  p_title text := app.typed(x ->> 'title');
  p_to text := app.typed(x ->> 'recipient');
  p_followed boolean := coalesce((x ->> 'followed')::boolean, true);
  p_day date := coalesce(app.typed(x ->> 'day')::date, (now() at time zone 'Africa/Algiers')::date);
  own_parts jsonb;
  asked uuid[] := array(select jsonb_array_elements_text(coalesce(x -> 'scans', '[]'::jsonb))::uuid);
begin
  if me is null or not coalesce(app.holds(me, 'archive', true, null), false) then
    raise exception 'Changing official papers needs the archive power' using errcode = '42501';
  end if;
  if p_id is not null and not app.changes_paper(me, p_id) then
    raise exception 'No such paper' using errcode = 'P0002';
  end if;
  if p_title is null or length(p_title) > 200 then
    raise exception 'Give the paper a title' using errcode = '22023';
  end if;
  if length(p_to) > 200 then
    raise exception 'Who it went to is too long' using errcode = '22023';
  end if;
  select coalesce(jsonb_agg(jsonb_build_object('kind', p.v ->> 'kind', 'label', coalesce(app.typed(p.v ->> 'label'), ''),
             'value', app.typed(p.v ->> 'value')) order by p.n), '[]'::jsonb)
    into own_parts
    from jsonb_array_elements(coalesce(x -> 'parts', '[]'::jsonb)) with ordinality p (v, n)
   where app.typed(p.v ->> 'value') is not null and p.v ->> 'kind' in ('text', 'link', 'date');

  if p_id is null then
    insert into public.papers (title, followed, recipient, day, status, parts, added_by, added_as)
    values (p_title, p_followed, case when p_followed then p_to end, p_day, case when p_followed then 'waiting' end, own_parts, me,
            (select h.title from public.title_holders h join public.titles t on t.id = h.title
              where h.person = me and h.event is null order by t.sort, t.name limit 1))
    returning id into p_id;
  else
    update public.papers p set
      title = p_title, followed = p_followed, recipient = case when p_followed then p_to end, day = p_day,
      status = case when p_followed then coalesce(p.status, 'waiting') end, parts = own_parts
     where p.id = p_id;
  end if;

  update public.paper_scans s set paper = null, dropped = true
   where s.paper = p_id and s.step is null and not s.file = any (asked);
  update public.paper_scans s set paper = p_id, position = array_position(asked, s.file)
    from public.files f
   where f.id = s.file and s.file = any (asked) and not s.dropped and s.step is null
     and (s.paper = p_id or (s.paper is null and f.owner = me));
  return p_id;
end;
$$;
comment on function public.save_paper(jsonb) is 'P7.08: adds an official paper or changes one, with its scans.';
revoke all on function public.save_paper(jsonb) from public, anon, service_role;
grant execute on function public.save_paper(jsonb) to authenticated;

-- What they answered: the status, their words, and the answer's scans. With nothing new,
-- nothing is written.
-- Errors: 42501, P0002 (gone, not theirs, or only kept), 22023 (no such status).
create function public.update_paper(paper uuid, status text, body text default null, scans uuid[] default '{}')
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  words text := app.typed(update_paper.body);
  asked uuid[];
  was text;
  made uuid;
begin
  if me is null or not coalesce(app.holds(me, 'archive', true, null), false) then
    raise exception 'Changing official papers needs the archive power' using errcode = '42501';
  end if;
  if update_paper.status is null or update_paper.status not in ('waiting', 'accepted', 'refused') then
    raise exception 'Waiting, accepted or refused' using errcode = '22023';
  end if;
  if length(words) > 4000 then
    raise exception 'What they said is too long' using errcode = '22023';
  end if;
  select p.status into was from public.papers p
   where p.id = update_paper.paper and p.followed and app.changes_paper(me, p.id) for update;
  if not found then
    raise exception 'No such paper' using errcode = 'P0002';
  end if;
  asked := array(select s.file from public.paper_scans s join public.files f on f.id = s.file
                  where s.file = any (update_paper.scans) and s.paper is null and not s.dropped and f.owner = me);
  if was = update_paper.status and words is null and cardinality(asked) = 0 then
    return;
  end if;
  insert into public.paper_updates (paper, author, status, body)
  values (update_paper.paper, me, update_paper.status, words) returning id into made;
  update public.papers p set status = update_paper.status where p.id = update_paper.paper;
  update public.paper_scans s set paper = update_paper.paper, step = made, position = array_position(update_paper.scans, s.file)
   where s.file = any (asked);
end;
$$;
comment on function public.update_paper(uuid, text, text, uuid[]) is 'P7.08: writes what was answered to an official paper.';
revoke all on function public.update_paper(uuid, text, text, uuid[]) from public, anon, service_role;
grant execute on function public.update_paper(uuid, text, text, uuid[]) to authenticated;

-- The functions below are the server's: it says who is asking.

create function public.paper_scan_may(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$ select coalesce(app.holds(paper_scan_may.viewer, 'archive', true, null), false); $$;
comment on function public.paper_scan_may(uuid) is 'P7.08: whether this person may send a scan for a paper; the server asks.';
revoke all on function public.paper_scan_may(uuid) from public, anon, authenticated;
grant execute on function public.paper_scan_may(uuid) to service_role;

-- A scan the Drive has: its id here, or null when this person may not add one.
create function public.paper_scan_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not public.paper_scan_may(viewer) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (paper_scan_add.file ->> 'drive_id', paper_scan_add.file ->> 'name', paper_scan_add.file ->> 'mime',
          (paper_scan_add.file ->> 'size')::bigint, 'paper_scan', viewer)
  returning id into made;
  insert into public.paper_scans (file) values (made);
  return made;
end;
$$;
comment on function public.paper_scan_add(uuid, jsonb) is 'P7.08: records a scan sent for a paper; the server asks.';
revoke all on function public.paper_scan_add(uuid, jsonb) from public, anon, authenticated;
grant execute on function public.paper_scan_add(uuid, jsonb) to service_role;

-- Whether this person may open it: they read the archive, they added its paper and still have
-- the power to, or they just sent it.
create function public.paper_scan_opens(viewer uuid, file uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.paper_scans s join public.files f on f.id = s.file
      left join public.papers p on p.id = s.paper
     where s.file = paper_scan_opens.file and not s.dropped
       and case when s.paper is null then f.owner = paper_scan_opens.viewer
                else (p.added_by = paper_scan_opens.viewer
                      and coalesce(app.holds(paper_scan_opens.viewer, 'archive', true, null), false))
                     or coalesce(app.holds(paper_scan_opens.viewer, 'archive', false, null), false) end);
$$;
comment on function public.paper_scan_opens(uuid, uuid) is 'P7.08: whether this person may open a paper''s scan; the server asks.';
revoke all on function public.paper_scan_opens(uuid, uuid) from public, anon, authenticated;
grant execute on function public.paper_scan_opens(uuid, uuid) to service_role;

-- The scans no paper has any more, for the trash: those taken off one, those of `files` this
-- person sent and didn't save, and what was sent a week ago and never saved. `gone`: the
-- Drive has them in its trash, and the app forgets them; a paper's scan never is.
create function public.paper_scans_unused(viewer uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  asked uuid[] := coalesce(paper_scans_unused.files, '{}');
  out jsonb;
begin
  if paper_scans_unused.gone then
    delete from public.files f using public.paper_scans s
     where s.file = f.id and f.id = any (asked) and s.paper is null
       and (s.dropped or f.owner = paper_scans_unused.viewer or s.sent_at < now() - interval '7 days');
    return '[]'::jsonb;
  end if;
  select coalesce(jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id)), '[]'::jsonb) into out
    from (select f.id, f.drive_id
            from public.paper_scans s join public.files f on f.id = s.file
           where s.paper is null
             and (s.dropped or (f.id = any (asked) and f.owner = paper_scans_unused.viewer)
                  or s.sent_at < now() - interval '7 days')
           order by s.sent_at limit 50) u;
  return out;
end;
$$;
comment on function public.paper_scans_unused(uuid, uuid[], boolean) is 'P7.08: papers'' scans that go to the Drive''s trash; the server asks.';
revoke all on function public.paper_scans_unused(uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.paper_scans_unused(uuid, uuid[], boolean) to service_role;

-- Deleting a paper: its scans first (`trashed` null: which they are, the answers' too), then,
-- with the ones the Drive took, the paper with what happened to it. Null: gone, or not theirs
-- to change.
create function public.paper_delete(viewer uuid, paper uuid, trashed uuid[] default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
begin
  if not app.changes_paper(viewer, paper_delete.paper) then
    return null;
  end if;
  if trashed is null then
    return coalesce((select jsonb_agg(jsonb_build_object('id', f.id, 'file', f.drive_id))
                       from public.paper_scans s join public.files f on f.id = s.file
                      where s.paper = paper_delete.paper), '[]'::jsonb);
  end if;
  -- The log says who did it.
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer)::text, true);
  delete from public.files f using public.paper_scans s
   where s.file = f.id and s.paper = paper_delete.paper and f.id = any (trashed);
  -- One added in between goes with the next that is sent to the trash.
  update public.paper_scans s set paper = null, step = null, dropped = true where s.paper = paper_delete.paper;
  delete from public.papers p where p.id = paper_delete.paper;
  return '[]'::jsonb;
end;
$$;
comment on function public.paper_delete(uuid, uuid, uuid[]) is 'P7.08: deletes a paper with what happened to it, once its scans are in the Drive''s trash; the server asks.';
revoke all on function public.paper_delete(uuid, uuid, uuid[]) from public, anon, authenticated;
grant execute on function public.paper_delete(uuid, uuid, uuid[]) to service_role;
